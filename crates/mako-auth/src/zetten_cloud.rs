//! O cliente do ZETTEN Cloud, passado do Java (`CloudApi`, `PlayerCertificate` e `CosmeticsSync`).
//!
//! Prova que a conta é da pessoa e troca com o serviço o que cada jogador usa. As chamadas esperam a rede: rodam
//! sempre fora do quadro do jogo.

use std::io::Read;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use reqwest::header::{CONTENT_TYPE, USER_AGENT};
use serde_json::{Map, Value, json};
use thiserror::Error;

use crate::{Auth, AuthError, Endpoints, PlayerCertificates, Secret};

pub const ZETTEN_CLOUD: &str = "https://zetten-cloud.zetten-cloud.workers.dev";
pub(crate) const AGENT: &str = "ZETTEN-Client";
const MAX_REPLY: u64 = 1 << 20;
/// Quantos jogadores cabem numa pergunta.
pub const MAX_ASKED: usize = 200;
const WAIT: Duration = Duration::from_secs(10);
/// Para mandar e baixar imagens.
const LONG_WAIT: Duration = Duration::from_secs(40);
const MAX_SKIN: u64 = 128 * 1024;
const MOJANG: &str = "https://api.mojang.com/users/profiles/minecraft/";
const TEXTURES: &str = "https://textures.minecraft.net/texture/";
/// Um passe perto de vencer é trocado antes.
const PASS_MARGIN_MS: i64 = 60_000;

/// O código curto do erro: o que o serviço mandou, ou um daqui (`network`, `offline`).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct CloudError(pub String);

impl CloudError {
    fn new(code: &str) -> Self {
        Self(code.into())
    }

    /// Conta sem prova: ninguém vê os cosméticos dela, e ela não pergunta os dos outros.
    pub fn is_offline(&self) -> bool {
        self.0 == "offline"
    }
}

/// Quem está jogando.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    /// O UUID da conta, sem hífens.
    pub uuid: String,
    /// A sessão da conta original; `None` em conta pirata.
    pub session: Option<Secret>,
    /// A sessão da conta ZETTEN deste mesmo nick.
    pub zetten: Option<Secret>,
}

/// A sessão de uma conta ZETTEN: 64 letras em hexadecimal.
pub fn valid_account_token(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

fn now_ms() -> i64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| i64::try_from(now.as_millis()).unwrap_or(i64::MAX))
}

/// Um perfil da lista pública.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicProfile {
    pub code: String,
    pub title: String,
    pub author: String,
    pub uses: u64,
}

/// Um perfil guardado na conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudProfile {
    pub name: String,
    /// Quando foi salvo, em milissegundos.
    pub updated: i64,
}

/// Um perfil público baixado; `data` é o `ProfileBundle` do Java, ainda em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedProfile {
    pub title: String,
    pub mc: String,
    pub data: String,
}

/// Um texto que outra pessoa escreveu: curto e sem nada que não se veja.
fn written(entry: &Value, key: &str) -> String {
    let text = entry.get(key).and_then(Value::as_str).unwrap_or_default();
    let seen = text.chars().filter(|c| !c.is_control() && *c != '§');
    seen.take(48).collect()
}

/// O endereço da skin no perfil público da Mojang.
fn skin_url(profile: &[u8]) -> Option<String> {
    let profile: Value = serde_json::from_slice(profile).ok()?;
    let mut properties = profile.get("properties")?.as_array()?.iter();
    let textures = properties.find(|property| property["name"] == "textures")?;
    let textures = STANDARD.decode(textures.get("value")?.as_str()?).ok()?;
    let textures: Value = serde_json::from_slice(&textures).ok()?;
    Some(textures["textures"]["SKIN"]["url"].as_str()?.to_owned())
}

/// O código da skin num endereço da Mojang; outro endereço não serve.
fn skin_hash(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let hash = rest.strip_prefix("textures.minecraft.net/texture/")?;
    let fits = (20..=80).contains(&hash.len())
        && hash
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    fits.then_some(hash)
}

struct Pass {
    text: Secret,
    expires: i64,
    player: Player,
}

/// O passe e a chave da Mojang, que valem para todas as cópias do cliente.
#[derive(Default)]
struct Keys {
    pass: Option<Pass>,
    certificate: Option<(String, PlayerCertificates)>,
}

/// As cópias usam a mesma entrada: cada thread pode ter a sua sem entrar de novo.
#[derive(Clone)]
pub struct ZettenCloud {
    auth: Arc<Auth>,
    base: String,
    keys: Arc<Mutex<Keys>>,
}

impl ZettenCloud {
    pub fn new(endpoints: Endpoints, base: &str) -> Result<Self, AuthError> {
        Ok(Self {
            auth: Arc::new(Auth::new(endpoints)?),
            base: base.trim_end_matches('/').to_owned(),
            keys: Arc::default(),
        })
    }

    fn keys(&self) -> MutexGuard<'_, Keys> {
        self.keys.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn call(&self, path: &str, body: &Value) -> Result<Map<String, Value>, CloudError> {
        self.call_within(path, body, WAIT)
    }

    fn call_within(
        &self,
        path: &str,
        body: &Value,
        wait: Duration,
    ) -> Result<Map<String, Value>, CloudError> {
        let lost = |_| CloudError::new("network");
        let reply = self
            .auth
            .http()
            .post(format!("{}{path}", self.base))
            .header(USER_AGENT, AGENT)
            .header(CONTENT_TYPE, "application/json")
            .timeout(wait)
            .body(body.to_string())
            .send()
            .map_err(lost)?;
        let status = reply.status();
        let mut text = Vec::new();
        reply
            .take(MAX_REPLY + 1)
            .read_to_end(&mut text)
            .map_err(|_| CloudError::new("network"))?;
        let object = match serde_json::from_slice(&text) {
            Ok(Value::Object(object)) if text.len() as u64 <= MAX_REPLY => object,
            _ if status.is_client_error() || status.is_server_error() => {
                return Err(CloudError(format!("http_{}", status.as_u16())));
            }
            _ => return Err(CloudError::new("network")),
        };
        match object.get("error") {
            Some(error) => Err(CloudError(error.as_str().unwrap_or("network").into())),
            None if !status.is_success() => Err(CloudError(format!("http_{}", status.as_u16()))),
            None => Ok(object),
        }
    }

    /// O passe da conta, pedido de novo quando vence.
    pub fn pass(&self, player: &Player) -> Result<Secret, CloudError> {
        // Quem chega junto espera a mesma entrada.
        let keys = &mut *self.keys();
        let fresh = |pass: &&Pass| {
            pass.player == *player && now_ms() < pass.expires.saturating_sub(PASS_MARGIN_MS)
        };
        if let Some(pass) = keys.pass.as_ref().filter(fresh) {
            return Ok(pass.text.clone());
        }
        keys.pass = None;
        let reply = match (&player.session, &player.zetten) {
            (Some(session), _) => self.prove(&mut keys.certificate, player, session)?,
            (None, Some(token)) => {
                self.call("/auth/zetten", &json!({ "token": token.expose() }))?
            }
            (None, None) => return Err(CloudError::new("offline")),
        };
        let text = reply.get("pass").and_then(Value::as_str);
        let expires = reply.get("expires").and_then(Value::as_i64);
        let (Some(text), Some(expires)) = (text, expires) else {
            return Err(CloudError::new("network"));
        };
        // O passe vai num cabeçalho: nada além de letras visíveis.
        if !crate::valid_token(text) {
            return Err(CloudError::new("network"));
        }
        let text = Secret::new(text.to_owned());
        keys.pass = Some(Pass {
            text: text.clone(),
            expires,
            player: player.clone(),
        });
        Ok(text)
    }

    /// A conta original se prova com a chave que a Mojang dá ao jogador; a sessão nunca vai ao serviço.
    fn prove(
        &self,
        certificate: &mut Option<(String, PlayerCertificates)>,
        player: &Player,
        session: &Secret,
    ) -> Result<Map<String, Value>, CloudError> {
        let now = now_ms();
        let fresh = |(uuid, keys): &(String, PlayerCertificates)| {
            *uuid == player.uuid
                && !keys.needs_refresh_at(now)
                && !keys.is_expired_at(now + PASS_MARGIN_MS)
        };
        if !certificate.as_ref().is_some_and(fresh) {
            let keys = self.auth.fetch_certificates(session);
            let keys = keys.map_err(|_| CloudError::new("certificate"))?;
            *certificate = Some((player.uuid.clone(), keys));
        }
        let challenge = self.call("/challenge", &json!({}))?;
        let server = challenge.get("serverId").and_then(Value::as_str);
        let (Some(server), Some((_, keys))) = (server, &*certificate) else {
            return Err(CloudError::new("network"));
        };
        let text = format!("zetten-cloud:{server}:{}", player.uuid);
        let signature =
            mako_protocol::crypto::sign_sha256(keys.private_key_der.expose(), text.as_bytes())
                .map_err(|_| CloudError::new("certificate"))?;
        let body = json!({
            "name": player.name,
            "serverId": server,
            "uuid": player.uuid,
            "key": STANDARD.encode(&keys.public_key_der),
            "keyExpires": keys.expires_at_ms,
            "keySig": STANDARD.encode(&keys.signature_v2),
            "sig": STANDARD.encode(signature),
        });
        self.call("/auth", &body)
    }

    /// A lista dos perfis públicos da 1.8.9; não precisa de conta.
    pub fn public_profiles(&self, newest: bool) -> Result<Vec<PublicProfile>, CloudError> {
        let sort = if newest { "new" } else { "popular" };
        let reply = self.call("/public/list", &json!({ "mc": "1.8.9", "sort": sort }))?;
        let list = reply.get("profiles").and_then(Value::as_array);
        let list = list.ok_or_else(|| CloudError::new("network"))?;
        Ok(list
            .iter()
            .map(|entry| PublicProfile {
                code: written(entry, "code"),
                title: written(entry, "title"),
                author: written(entry, "author"),
                uses: entry.get("uses").and_then(Value::as_u64).unwrap_or(0),
            })
            .filter(|entry| !entry.code.is_empty())
            .collect())
    }

    /// Baixa um perfil público pelo código.
    pub fn public_profile(&self, code: &str) -> Result<SharedProfile, CloudError> {
        let reply = Value::Object(self.call("/public/get", &json!({ "code": code }))?);
        let data = reply.get("data").and_then(Value::as_str);
        Ok(SharedProfile {
            title: written(&reply, "title"),
            mc: written(&reply, "mc"),
            data: data.ok_or_else(|| CloudError::new("bad_data"))?.into(),
        })
    }

    /// Os perfis guardados na conta.
    pub fn cloud_profiles(&self, player: &Player) -> Result<Vec<CloudProfile>, CloudError> {
        let reply = self.authed(player, "/cloud/list", Map::new())?;
        let list = reply.get("profiles").and_then(Value::as_array);
        let list = list.ok_or_else(|| CloudError::new("network"))?;
        Ok(list
            .iter()
            .map(|entry| CloudProfile {
                name: written(entry, "name"),
                updated: entry.get("updated").and_then(Value::as_i64).unwrap_or(0),
            })
            .filter(|entry| !entry.name.is_empty())
            .collect())
    }

    fn named(name: &str) -> Map<String, Value> {
        Map::from_iter([("name".to_owned(), name.into())])
    }

    /// O conteúdo de um perfil guardado na conta.
    pub fn cloud_profile(&self, player: &Player, name: &str) -> Result<String, CloudError> {
        let reply = self.authed(player, "/cloud/get", Self::named(name))?;
        let data = reply.get("data").and_then(Value::as_str);
        Ok(data.ok_or_else(|| CloudError::new("bad_data"))?.into())
    }

    pub fn save_profile(&self, player: &Player, name: &str, data: &str) -> Result<(), CloudError> {
        let mut body = Self::named(name);
        body.insert("data".into(), data.into());
        self.authed(player, "/cloud/save", body).map(|_| ())
    }

    pub fn delete_profile(&self, player: &Player, name: &str) -> Result<(), CloudError> {
        let done = self.authed(player, "/cloud/delete", Self::named(name));
        done.map(|_| ())
    }

    /// "Estou usando isto" e "quem destes jogadores também usa o ZETTEN".
    pub fn sync(
        &self,
        player: &Player,
        worn: &[(&str, &str)],
        ids: &[String],
        names: &[String],
    ) -> Result<Map<String, Value>, CloudError> {
        let mut body = Map::new();
        for (slot, item) in worn {
            body.insert((*slot).into(), (*item).into());
        }
        body.insert("ids".into(), ids.iter().take(MAX_ASKED).cloned().collect());
        body.insert(
            "names".into(),
            names.iter().take(MAX_ASKED).cloned().collect(),
        );
        self.authed(player, "/sync", body)
    }

    /// Uma chamada com login; um passe recusado é pedido de novo uma vez.
    pub fn authed(
        &self,
        player: &Player,
        path: &str,
        mut body: Map<String, Value>,
    ) -> Result<Map<String, Value>, CloudError> {
        let heavy = matches!(path, "/chat/image" | "/chat/picture");
        let wait = if heavy { LONG_WAIT } else { WAIT };
        let mut again = false;
        loop {
            let pass = self.pass(player)?;
            body.insert("pass".into(), pass.expose().into());
            let body_now = Value::Object(std::mem::take(&mut body));
            match self.call_within(path, &body_now, wait) {
                Err(error) if error.0 == "pass" && !again => {
                    again = true;
                    let mut keys = self.keys();
                    // Outra thread pode já ter trocado o passe.
                    let same = |now: &Pass| now.text.expose() == pass.expose();
                    if keys.pass.as_ref().is_some_and(same) {
                        keys.pass = None;
                    }
                    if let Value::Object(old) = body_now {
                        body = old;
                    }
                }
                done => return done,
            }
        }
    }

    /// A skin de um jogador: a da conta original ou, numa conta ZETTEN, a da conta original de mesmo nick.
    pub fn skin(&self, uuid: Option<&str>, name: &str) -> Option<Vec<u8>> {
        let found;
        let uuid = match uuid {
            Some(uuid) => uuid,
            None => {
                let fits = (3..=16).contains(&name.len())
                    && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
                let reply = fits.then(|| self.download(&format!("{MOJANG}{name}"), 4096))??;
                let reply: Value = serde_json::from_slice(&reply).ok()?;
                found = reply.get("id")?.as_str()?.to_owned();
                &found
            }
        };
        // Direto do computador do jogador: a Mojang recusa a mesma pergunta feita pela nuvem.
        let profile = format!("{}{uuid}", self.auth.endpoints().session_profile);
        let url = skin_url(&self.download(&profile, 16 * 1024)?)?;
        let hash = skin_hash(&url)?;
        self.download(&format!("{TEXTURES}{hash}"), MAX_SKIN)
    }

    fn download(&self, url: &str, most: u64) -> Option<Vec<u8>> {
        let reply = self
            .auth
            .http()
            .get(url)
            .header(USER_AGENT, AGENT)
            .timeout(WAIT)
            .send()
            .ok()?;
        if reply.status().as_u16() != 200 {
            return None;
        }
        let mut bytes = Vec::new();
        reply.take(most + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() as u64 <= most).then_some(bytes)
    }

    /// Entra na conta ZETTEN com a senha que a pessoa digitou no jogo; ela não fica guardada.
    pub fn sign_in(&self, nick: &str, password: &Secret) -> Result<Secret, CloudError> {
        let body = json!({ "nick": nick, "password": password.expose() });
        let reply = self.call("/acct/login", &body)?;
        let token = reply.get("token").and_then(Value::as_str);
        self.keys().pass = None;
        token
            .filter(|token| valid_account_token(token))
            .map(|token| Secret::new(token.to_owned()))
            .ok_or_else(|| CloudError::new("network"))
    }

    pub fn sign_out(&self, token: &Secret) -> Result<(), CloudError> {
        self.keys().pass = None;
        self.call("/acct/logout", &json!({ "token": token.expose() }))
            .map(|_| ())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::mock::{MockServer, json as answer};

    fn token() -> String {
        "0123456789abcdef".repeat(4)
    }

    fn pirate() -> Player {
        Player {
            name: "Teste".into(),
            uuid: "0".repeat(32),
            session: None,
            zetten: Some(Secret::new(token())),
        }
    }

    fn cloud(server: &MockServer) -> ZettenCloud {
        ZettenCloud::new(Endpoints::local(&server.base), &server.base).unwrap()
    }

    #[test]
    fn zetten_sync_signs_in_once_and_sends_what_is_worn() {
        let server = MockServer::start(|request| match request.path.as_str() {
            "/auth/zetten" => answer(
                200,
                json!({ "pass": "passe", "expires": now_ms() + 3_600_000 }),
            ),
            "/sync" => answer(200, json!({ "users": {}, "named": {} })),
            _ => answer(404, json!({ "error": "path" })),
        });
        let cloud = cloud(&server);
        let worn = [("cape", "cape_natsuki"), ("wings", "")];
        for _ in 0..2 {
            let ids = ["a".repeat(32)];
            cloud
                .sync(&pirate(), &worn, &ids, &["Outro".into()])
                .unwrap();
        }
        assert_eq!(
            server.paths(),
            ["POST /auth/zetten", "POST /sync", "POST /sync"]
        );
        let requests = server.requests.lock().unwrap();
        assert_eq!(requests[0].json()["token"], token());
        let body = requests[1].json();
        assert_eq!(body["pass"], "passe");
        assert_eq!(body["cape"], "cape_natsuki");
        assert_eq!(body["wings"], "");
        assert_eq!(body["names"], json!(["Outro"]));
        assert_eq!(requests[1].header("user-agent"), Some(AGENT));
    }

    #[test]
    fn zetten_an_account_without_proof_asks_nothing() {
        let server = MockServer::start(|_| answer(500, json!({})));
        let player = Player {
            zetten: None,
            ..pirate()
        };
        let error = cloud(&server).sync(&player, &[], &[], &[]).unwrap_err();
        assert!(error.is_offline());
        assert!(server.paths().is_empty());
    }

    #[test]
    fn zetten_an_old_pass_is_renewed_once() {
        let asked = std::sync::atomic::AtomicUsize::new(0);
        let server = MockServer::start(move |request| {
            if request.path == "/auth/zetten" {
                return answer(200, json!({ "pass": "p", "expires": now_ms() + 3_600_000 }));
            }
            match asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => answer(401, json!({ "error": "pass" })),
                _ => answer(200, json!({ "users": {} })),
            }
        });
        assert!(cloud(&server).sync(&pirate(), &[], &[], &[]).is_ok());
        assert_eq!(server.paths().len(), 4);
    }

    #[test]
    fn zetten_copies_share_one_sign_in() {
        let server = MockServer::start(|request| match request.path.as_str() {
            "/auth/zetten" => answer(200, json!({ "pass": "p", "expires": now_ms() + 3_600_000 })),
            _ => answer(200, json!({ "friends": [] })),
        });
        let first = cloud(&server);
        let second = first.clone();
        first
            .authed(&pirate(), "/friends/list", Map::new())
            .unwrap();
        second
            .authed(&pirate(), "/friends/list", Map::new())
            .unwrap();
        assert_eq!(
            server.paths(),
            [
                "POST /auth/zetten",
                "POST /friends/list",
                "POST /friends/list"
            ]
        );
    }

    #[test]
    fn zetten_skins_only_come_from_mojang() {
        let hash = "ab12".repeat(16);
        let url = format!("http://textures.minecraft.net/texture/{hash}");
        assert_eq!(skin_hash(&url), Some(hash.as_str()));
        for bad in [
            format!("https://textures.minecraft.net.evil.com/texture/{hash}"),
            format!("https://textures.minecraft.net/texture/{hash}/../x"),
            format!("ftp://textures.minecraft.net/texture/{hash}"),
            "https://textures.minecraft.net/texture/AB".to_owned(),
        ] {
            assert_eq!(skin_hash(&bad), None, "{bad}");
        }
    }

    #[test]
    fn zetten_the_skin_is_read_from_the_public_profile() {
        let url = format!(
            "http://textures.minecraft.net/texture/{}",
            "ab12".repeat(16)
        );
        let profile = |textures: Value| {
            let value = STANDARD.encode(json!({ "textures": textures }).to_string());
            json!({ "id": "x", "properties": [{ "name": "textures", "value": value }] }).to_string()
        };
        let skin = profile(json!({ "SKIN": { "url": url, "metadata": { "model": "slim" } } }));
        assert_eq!(skin_url(skin.as_bytes()), Some(url));
        // Sem skin escolhida, o jogo mostra o Steve.
        assert_eq!(skin_url(profile(json!({})).as_bytes()), None);
        assert_eq!(skin_url(b"{}"), None);
    }

    #[test]
    fn zetten_errors_keep_the_code_of_the_service() {
        let server = MockServer::start(|request| match request.path.as_str() {
            "/acct/login" => answer(403, json!({ "error": "login" })),
            _ => (502, b"<html>".to_vec()),
        });
        let cloud = cloud(&server);
        let wrong = cloud.sign_in("Teste", &Secret::new("senha-de-teste".into()));
        assert_eq!(wrong.unwrap_err().0, "login");
        let down = cloud.sync(&pirate(), &[], &[], &[]).unwrap_err();
        assert_eq!(down.0, "http_502");
    }

    #[test]
    fn zetten_account_tokens_are_64_hex_letters() {
        assert!(valid_account_token(&token()));
        assert!(!valid_account_token(&token().to_uppercase()));
        assert!(!valid_account_token("curto"));
    }
}
