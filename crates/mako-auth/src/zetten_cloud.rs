//! O cliente do ZETTEN Cloud, passado do Java (`CloudApi`, `PlayerCertificate` e `CosmeticsSync`).
//!
//! Prova que a conta é da pessoa e troca com o serviço o que cada jogador usa. As chamadas esperam a rede: rodam
//! sempre fora do quadro do jogo.

use std::io::Read;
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

struct Pass {
    text: Secret,
    expires: i64,
    player: Player,
}

pub struct ZettenCloud {
    auth: Auth,
    base: String,
    pass: Option<Pass>,
    certificate: Option<(String, PlayerCertificates)>,
}

impl ZettenCloud {
    pub fn new(endpoints: Endpoints, base: &str) -> Result<Self, AuthError> {
        Ok(Self {
            auth: Auth::new(endpoints)?,
            base: base.trim_end_matches('/').to_owned(),
            pass: None,
            certificate: None,
        })
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn call(&self, path: &str, body: &Value) -> Result<Map<String, Value>, CloudError> {
        let lost = |_| CloudError::new("network");
        let reply = self
            .auth
            .http()
            .post(format!("{}{path}", self.base))
            .header(USER_AGENT, AGENT)
            .header(CONTENT_TYPE, "application/json")
            .timeout(WAIT)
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
    pub fn pass(&mut self, player: &Player) -> Result<Secret, CloudError> {
        let fresh = |pass: &&Pass| {
            pass.player == *player && now_ms() < pass.expires.saturating_sub(PASS_MARGIN_MS)
        };
        if let Some(pass) = self.pass.as_ref().filter(fresh) {
            return Ok(pass.text.clone());
        }
        self.pass = None;
        let reply = match (&player.session, &player.zetten) {
            (Some(session), _) => self.prove(player, session)?,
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
        self.pass = Some(Pass {
            text: text.clone(),
            expires,
            player: player.clone(),
        });
        Ok(text)
    }

    /// A conta original se prova com a chave que a Mojang dá ao jogador; a sessão nunca vai ao serviço.
    fn prove(
        &mut self,
        player: &Player,
        session: &Secret,
    ) -> Result<Map<String, Value>, CloudError> {
        let now = now_ms();
        let fresh = |(uuid, keys): &(String, PlayerCertificates)| {
            *uuid == player.uuid
                && !keys.needs_refresh_at(now)
                && !keys.is_expired_at(now + PASS_MARGIN_MS)
        };
        if !self.certificate.as_ref().is_some_and(fresh) {
            let keys = self.auth.fetch_certificates(session);
            let keys = keys.map_err(|_| CloudError::new("certificate"))?;
            self.certificate = Some((player.uuid.clone(), keys));
        }
        let challenge = self.call("/challenge", &json!({}))?;
        let server = challenge.get("serverId").and_then(Value::as_str);
        let (Some(server), Some((_, keys))) = (server, &self.certificate) else {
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

    /// "Estou usando isto" e "quem destes jogadores também usa o ZETTEN".
    pub fn sync(
        &mut self,
        player: &Player,
        worn: &[(&str, &str)],
        ids: &[String],
        names: &[String],
    ) -> Result<Map<String, Value>, CloudError> {
        for again in [false, true] {
            let pass = self.pass(player)?;
            let mut body = Map::new();
            body.insert("pass".into(), pass.expose().into());
            for (slot, item) in worn {
                body.insert((*slot).into(), (*item).into());
            }
            body.insert("ids".into(), ids.iter().take(MAX_ASKED).cloned().collect());
            body.insert(
                "names".into(),
                names.iter().take(MAX_ASKED).cloned().collect(),
            );
            match self.call("/sync", &Value::Object(body)) {
                Err(error) if error.0 == "pass" && !again => self.pass = None,
                done => return done,
            }
        }
        Err(CloudError::new("pass"))
    }

    /// Entra na conta ZETTEN com a senha que a pessoa digitou no jogo; ela não fica guardada.
    pub fn sign_in(&mut self, nick: &str, password: &Secret) -> Result<Secret, CloudError> {
        let body = json!({ "nick": nick, "password": password.expose() });
        let reply = self.call("/acct/login", &body)?;
        let token = reply.get("token").and_then(Value::as_str);
        self.pass = None;
        token
            .filter(|token| valid_account_token(token))
            .map(|token| Secret::new(token.to_owned()))
            .ok_or_else(|| CloudError::new("network"))
    }

    pub fn sign_out(&mut self, token: &Secret) -> Result<(), CloudError> {
        self.pass = None;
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
        let mut cloud = cloud(&server);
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
    fn zetten_errors_keep_the_code_of_the_service() {
        let server = MockServer::start(|request| match request.path.as_str() {
            "/acct/login" => answer(403, json!({ "error": "login" })),
            _ => (502, b"<html>".to_vec()),
        });
        let mut cloud = cloud(&server);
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
