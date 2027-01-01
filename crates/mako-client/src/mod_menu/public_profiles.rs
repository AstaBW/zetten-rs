//! Os perfis públicos, como a aba "Públicos" do ZETTEN em Java: a mesma lista e os mesmos códigos.
//!
//! O perfil de outra pessoa entra como um perfil novo; nada do que o jogador já tinha é apagado.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use mako_auth::{CloudError, PublicProfile, SharedProfile};
use mako_mods::ModConfig;
use serde_json::Value;

use crate::mod_profiles::MAX_NAME_CHARS;

/// Opções do Minecraft que são do PC de cada um, não do perfil (`ProfileBundle.SKIP_MINECRAFT`).
const OWN_OPTIONS: [&str; 8] = [
    "lastServer",
    "resourcePacks",
    "incompatibleResourcePacks",
    "overrideWidth",
    "overrideHeight",
    "fullscreen",
    "snooperEnabled",
    "version",
];

enum News {
    List(Result<Vec<PublicProfile>, CloudError>),
    Profile(Result<SharedProfile, CloudError>),
}

#[derive(Default)]
pub(super) struct Public {
    pub entries: Option<Vec<PublicProfile>>,
    /// "Mais novos" em vez de "Mais usados".
    pub newest: bool,
    waiting: Option<Receiver<News>>,
    failed: bool,
}

/// O que a resposta da nuvem pede à tela.
pub(super) enum Answer {
    Listed,
    Failed(String),
    Use(Box<Shared>),
}

/// Um perfil baixado, já nas opções daqui.
pub(super) struct Shared {
    pub name: String,
    pub config: ModConfig,
    /// As linhas do options.txt que vieram junto.
    pub options: String,
}

fn cloud() -> Result<mako_auth::ZettenCloud, CloudError> {
    let base = std::env::var("ZETTEN_NUVEM").ok();
    let base = base.filter(|_| cfg!(feature = "dev"));
    mako_auth::ZettenCloud::new(
        mako_auth::Endpoints::default(),
        base.as_deref().unwrap_or(mako_auth::ZETTEN_CLOUD),
    )
    .map_err(|_| CloudError("network".into()))
}

/// Seis letras ou números; o resto (espaço, hífen) não conta.
pub(super) fn code_of(text: &str) -> Option<String> {
    let mut code = String::new();
    for c in text.chars().filter(char::is_ascii_alphanumeric) {
        if code.len() == 6 {
            return None;
        }
        code.push(c.to_ascii_uppercase());
    }
    (code.len() == 6).then_some(code)
}

/// Os textos de erro do Java.
fn problem(code: &str) -> String {
    match code {
        "network" => "Sem conexão com a nuvem. Tente de novo.".into(),
        "not_found" => "Perfil não encontrado.".into(),
        "bad_code" => "Código inválido: são 6 letras/números.".into(),
        "other_version" => "Esse perfil é de outra versão do Minecraft.".into(),
        "bad_data" => "Não deu para ler esse perfil.".into(),
        other => format!("Erro na nuvem ({other}). Tente de novo."),
    }
}

/// A letra sem acento.
pub(super) fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' => 'u',
        'ç' => 'c',
        'Á' | 'À' | 'Â' | 'Ã' => 'A',
        'É' | 'Ê' => 'E',
        'Í' => 'I',
        'Ó' | 'Ô' | 'Õ' => 'O',
        'Ú' => 'U',
        'Ç' => 'C',
        c => c,
    }
}

/// O nome que cabe nos perfis daqui: sem acento nem símbolo.
pub(super) fn local_name(title: &str) -> String {
    let kept: String = title
        .chars()
        .map(plain)
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .collect();
    let name: String = kept.trim().chars().take(MAX_NAME_CHARS).collect();
    match name.trim() {
        "" => "perfil".into(),
        name => name.into(),
    }
}

/// As linhas do options.txt da 1.8.9 que valem aqui.
pub(super) fn option_lines(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if OWN_OPTIONS.contains(&key) {
            continue;
        }
        // A 1.8.9 guarda a visão de -1 a 1; aqui são graus.
        let degrees = (key == "fov")
            .then(|| value.trim().parse::<f32>().ok())
            .flatten()
            .filter(|v| (-1.0..=1.0).contains(v))
            .map(|v| (70.0 + v * 40.0).round().to_string());
        out.push_str(key);
        out.push(':');
        out.push_str(degrees.as_deref().unwrap_or(value));
        out.push('\n');
    }
    out
}

fn read(shared: &SharedProfile) -> Result<Shared, &'static str> {
    if shared.mc != "1.8.9" {
        return Err("other_version");
    }
    let bundle: Value = serde_json::from_str(&shared.data).map_err(|_| "bad_data")?;
    let mods = bundle.get("zetten").ok_or("bad_data")?;
    let options = bundle.get("minecraft").and_then(Value::as_str);
    Ok(Shared {
        name: local_name(&shared.title),
        config: mako_mods::from_java(&mods.to_string()).ok_or("bad_data")?,
        options: option_lines(options.unwrap_or_default()),
    })
}

impl Public {
    pub fn busy(&self) -> bool {
        self.waiting.is_some()
    }

    fn ask(&mut self, job: impl FnOnce() -> News + Send + 'static) {
        // Os testes nunca vão à internet.
        if cfg!(test) {
            return;
        }
        let (out, news) = channel();
        let started = std::thread::Builder::new()
            .name("zetten-perfis".into())
            .spawn(move || {
                let _ = out.send(job());
            });
        self.failed = started.is_err();
        self.waiting = started.is_ok().then_some(news);
    }

    /// Pede a lista, se ela ainda não veio.
    pub fn want_list(&mut self) {
        if self.entries.is_some() || self.busy() || self.failed {
            return;
        }
        let newest = self.newest;
        self.ask(move || News::List(cloud().and_then(|cloud| cloud.public_profiles(newest))));
    }

    /// Esquece a lista: ela é pedida de novo ao desenhar.
    pub fn refresh(&mut self) {
        self.entries = None;
        self.failed = false;
    }

    pub fn fetch(&mut self, code: String) {
        self.failed = false;
        self.ask(move || News::Profile(cloud().and_then(|cloud| cloud.public_profile(&code))));
    }

    pub fn poll(&mut self) -> Option<Answer> {
        let news = match self.waiting.as_ref()?.try_recv() {
            Ok(news) => news,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => News::List(Err(CloudError("network".into()))),
        };
        self.waiting = None;
        let failed = |code: &str| Some(Answer::Failed(problem(code)));
        match news {
            News::List(Ok(list)) => {
                self.entries = Some(list);
                Some(Answer::Listed)
            }
            News::List(Err(error)) => {
                self.failed = true;
                failed(&error.0)
            }
            News::Profile(Err(error)) => failed(&error.0),
            News::Profile(Ok(shared)) => match read(&shared) {
                Ok(shared) => {
                    self.refresh();
                    Some(Answer::Use(Box::new(shared)))
                }
                Err(code) => failed(code),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_a_public_code_is_six_letters_or_digits() {
        assert_eq!(code_of(" zx7-k2p ").as_deref(), Some("ZX7K2P"));
        assert!(code_of("ZX7K2").is_none() && code_of("ZX7K2PP").is_none());
        assert!(code_of("ZETTEN-PROFILE-1:abc").is_none());
    }

    #[test]
    fn zetten_a_public_profile_from_java_becomes_one_of_ours() {
        let data = r#"{"format":1,"mc":"1.8.9","zetten":{"formatVersion":1,"modules":{
            "ping":{"enabled":true,"settings":{"nametag":true,"hide":true}}}},
            "minecraft":"fov:0.5\nlastServer:a.b\nfullscreen:true\nmouseSensitivity:0.3\n"}"#;
        let mut shared = SharedProfile {
            title: "Config do Zé §c!!".into(),
            mc: "1.8.9".into(),
            data: data.into(),
        };
        let ours = read(&shared).unwrap();
        assert_eq!(ours.name, "Config do Ze c");
        assert!(ours.config.enabled(mako_mods::PING));
        // As duas opções só existem no catálogo do ZETTEN.
        for option in ["nametag", "hide"] {
            assert_ne!(
                ours.config.flag(mako_mods::PING, option),
                mako_mods::MAKO_EXTRAS
            );
        }
        assert_eq!(ours.options, "fov:90\nmouseSensitivity:0.3\n");
        shared.mc = "26.3".into();
        assert_eq!(read(&shared).err(), Some("other_version"));
        shared.mc = "1.8.9".into();
        shared.data = "oi".into();
        assert_eq!(read(&shared).err(), Some("bad_data"));
    }
}
