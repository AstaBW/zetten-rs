//! Os perfis guardados na nuvem da conta, como a aba "Nuvem" do ZETTEN em Java: os mesmos perfis, no mesmo formato.
//! O que o Java salvou abre aqui, e o que é salvo aqui abre no Java.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mako_auth::{CloudError, CloudProfile, Player, ZettenCloud};
use mako_mods::ModConfig;
use serde_json::{Map, Value, json};

use super::public_profiles::{Shared, local_name, option_lines, plain};
use crate::zetten_pt::pt;

/// O limite de um nome na nuvem.
const MAX_NAME: usize = 32;
/// As opções do Minecraft que têm o mesmo nome e o mesmo formato na 1.8.9.
const SAME_OPTIONS: [&str; 22] = [
    "renderDistance",
    "maxFps",
    "enableVsync",
    "gamma",
    "mouseSensitivity",
    "invertYMouse",
    "fancyGraphics",
    "ao",
    "bobView",
    "renderClouds",
    "particles",
    "mipmapLevels",
    "entityShadows",
    "allowBlockAlternatives",
    "chatVisibility",
    "chatColors",
    "chatLinks",
    "chatOpacity",
    "chatScale",
    "chatWidth",
    "chatHeightFocused",
    "chatHeightUnfocused",
];

enum News {
    List(Result<Vec<CloudProfile>, CloudError>),
    Saved(String, Result<(), CloudError>),
    Got(String, Result<String, CloudError>),
    Deleted(String, Result<(), CloudError>),
}

#[derive(Default)]
pub(super) struct Cloud {
    pub entries: Option<Vec<CloudProfile>>,
    /// O perfil que espera o segundo clique para ser apagado.
    pub confirm: Option<String>,
    account: Option<(ZettenCloud, Player)>,
    waiting: Option<Receiver<News>>,
    failed: bool,
}

/// O que a resposta da nuvem pede à tela.
pub(super) enum Answer {
    Listed,
    Said(String, bool),
    Use(String, Box<Shared>),
}

/// O nome do perfil na nuvem, como `ConfigManager.sanitizeName`: minúsculo e sem espaço.
pub(super) fn cloud_name(name: &str) -> String {
    let mut out = String::new();
    for c in pt(name).trim().chars().map(plain) {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_' {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let name: String = out.trim_matches('_').chars().take(MAX_NAME).collect();
    if name.is_empty() {
        return "perfil".into();
    }
    name
}

/// Os textos de erro do Java.
fn problem(code: &str) -> String {
    match code {
        "offline" => "Precisa de conta Microsoft (original) ou conta ZETTEN para usar a nuvem.",
        "network" => "Sem conexão com a nuvem. Tente de novo.",
        "not_found" => "Perfil não encontrado.",
        "cloud_full" => "Limite de 10 perfis na nuvem. Apague um.",
        "too_big" => "Perfil grande demais.",
        "bad_data" => "Não deu para ler esse perfil.",
        "other_version" => "Esse perfil é de outra versão do Minecraft.",
        "session_expired" => {
            "Sua sessão da Microsoft expirou. Reabra o jogo pelo launcher e tente de novo."
        }
        "not_verified" => "Não foi possível confirmar a conta. Tente de novo.",
        other => return format!("Erro na nuvem ({other}). Tente de novo."),
    }
    .into()
}

/// "12/12 20:15".
pub(super) fn saved_at(ms: i64) -> String {
    Timestamp::from_millisecond(ms).map_or_else(
        |_| String::new(),
        |at| {
            at.to_zoned(TimeZone::system())
                .strftime("%d/%m %H:%M")
                .to_string()
        },
    )
}

/// As opções daqui nas linhas do options.txt da 1.8.9, por cima das que já estavam no perfil.
fn minecraft_lines(options: &str, before: &str) -> String {
    let mut lines: Vec<(String, String)> = Vec::new();
    let mut put = |key: &str, value: String| {
        if let Some((_, old)) = lines.iter_mut().find(|(k, _)| k == key) {
            *old = value;
        } else {
            lines.push((key.into(), value));
        }
    };
    for (key, value) in before.lines().filter_map(|line| line.split_once(':')) {
        put(key, value.into());
    }
    for (key, value) in options.lines().filter_map(|line| line.split_once(':')) {
        let number = || value.trim().parse::<f32>().ok();
        match key {
            "fov" => {
                // A 1.8.9 guarda a visão de -1 a 1; aqui são graus.
                if let Some(fov) = number() {
                    put(key, ((fov - 70.0) / 40.0).to_string());
                }
            }
            // A 1.8.9 só tem quatro tamanhos.
            "guiScale" if number().is_none_or(|scale| scale > 3.0) => {}
            "guiScale" => put(key, value.into()),
            _ if SAME_OPTIONS.contains(&key)
                || key.starts_with("key_")
                || key.starts_with("modelPart_") =>
            {
                put(key, value.into());
            }
            _ => {}
        }
    }
    lines
        .into_iter()
        .map(|(key, value)| format!("{key}:{value}\n"))
        .collect()
}

/// O perfil inteiro, no formato de `ProfileBundle`. O que só existe no Java continua como estava em `before`.
fn bundle(config: &ModConfig, options: &str, before: Option<&Value>) -> Value {
    let mut out = match before {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    let text = |map: &Map<String, Value>| {
        map.get("minecraft")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let lines = minecraft_lines(options, &text(&out));
    let mods = mako_mods::to_java(config, out.get("zetten"));
    out.insert("format".into(), json!(1));
    out.insert("mc".into(), json!("1.8.9"));
    out.insert("zetten".into(), mods);
    out.insert("minecraft".into(), lines.into());
    // O que só existe aqui; o Java não lê e, ao salvar por cima, tira.
    out.insert("rust".into(), mako_mods::small_config(config));
    Value::Object(out)
}

fn read(name: &str, data: &str) -> Result<Shared, &'static str> {
    let bundle: Value = serde_json::from_str(data).map_err(|_| "bad_data")?;
    if bundle.get("mc").and_then(Value::as_str).unwrap_or("1.8.9") != "1.8.9" {
        return Err("other_version");
    }
    let own = bundle.get("rust").filter(|own| own.is_object());
    let own = own.and_then(|own| ModConfig::from_json(&own.to_string()).ok());
    let config = match own {
        Some(config) => config,
        None => {
            let mods = bundle.get("zetten").ok_or("bad_data")?;
            mako_mods::from_java(&mods.to_string()).ok_or("bad_data")?
        }
    };
    let options = bundle.get("minecraft").and_then(Value::as_str);
    Ok(Shared {
        name: local_name(name),
        config,
        options: option_lines(options.unwrap_or_default()),
    })
}

/// Salva por cima do que está lá, sem perder o que só o Java usa.
fn save(
    (cloud, player): &(ZettenCloud, Player),
    name: &str,
    config: &ModConfig,
    options: &str,
) -> Result<(), CloudError> {
    let before = match cloud.cloud_profile(player, name) {
        Ok(data) => serde_json::from_str::<Value>(&data).ok(),
        Err(error) if error.0 == "not_found" => None,
        Err(error) => return Err(error),
    };
    let data = bundle(config, options, before.as_ref()).to_string();
    cloud.save_profile(player, name, &data)
}

impl Cloud {
    pub fn busy(&self) -> bool {
        self.waiting.is_some()
    }

    /// A conta que está jogando; trocar de conta esquece a lista da outra.
    pub fn set_account(&mut self, cloud: Option<ZettenCloud>, player: Option<&Player>) {
        if self.account.as_ref().map(|(_, player)| player) == player {
            return;
        }
        self.account = cloud.zip(player.cloned());
        self.waiting = None;
        self.refresh();
    }

    fn ask(&mut self, job: impl FnOnce(&(ZettenCloud, Player)) -> News + Send + 'static) {
        // Os testes nunca vão à internet.
        if cfg!(test) {
            return;
        }
        let Some(account) = self.account.clone() else {
            // Sem conta a resposta já se sabe.
            let (out, news) = channel();
            let _ = out.send(News::List(Err(CloudError("offline".into()))));
            self.waiting = Some(news);
            return;
        };
        let (out, news) = channel();
        let started = std::thread::Builder::new()
            .name("zetten-nuvem".into())
            .spawn(move || {
                let _ = out.send(job(&account));
            });
        self.failed = started.is_err();
        self.waiting = started.is_ok().then_some(news);
    }

    /// Pede a lista, se ela ainda não veio.
    pub fn want_list(&mut self) {
        if self.entries.is_none() && !self.busy() && !self.failed {
            self.ask(|(cloud, player)| News::List(cloud.cloud_profiles(player)));
        }
    }

    /// Esquece a lista: ela é pedida de novo ao desenhar.
    pub fn refresh(&mut self) {
        self.entries = None;
        self.confirm = None;
        self.failed = false;
    }

    pub fn save(&mut self, name: &str, config: ModConfig, options: String) {
        let name = cloud_name(name);
        self.ask(move |account| {
            let done = save(account, &name, &config, &options);
            News::Saved(name, done)
        });
    }

    pub fn fetch(&mut self, name: String) {
        self.ask(move |(cloud, player)| {
            let data = cloud.cloud_profile(player, &name);
            News::Got(name, data)
        });
    }

    pub fn delete(&mut self, name: String) {
        self.ask(move |(cloud, player)| {
            let done = cloud.delete_profile(player, &name);
            News::Deleted(name, done)
        });
    }

    pub fn poll(&mut self) -> Option<Answer> {
        let news = match self.waiting.as_ref()?.try_recv() {
            Ok(news) => news,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => News::List(Err(CloudError("network".into()))),
        };
        self.waiting = None;
        let failed = |code: &str| Some(Answer::Said(problem(code), true));
        match news {
            News::List(Ok(list)) => {
                self.entries = Some(list);
                Some(Answer::Listed)
            }
            News::List(Err(error)) => {
                self.failed = true;
                failed(&error.0)
            }
            News::Saved(name, Ok(())) => {
                self.refresh();
                Some(Answer::Said(format!("\"{name}\" salvo na nuvem."), false))
            }
            News::Deleted(name, Ok(())) => {
                self.refresh();
                let text = format!("\"{name}\" apagado da nuvem.");
                Some(Answer::Said(text, false))
            }
            News::Got(name, Ok(data)) => match read(&name, &data) {
                Ok(shared) => Some(Answer::Use(name, Box::new(shared))),
                Err(code) => failed(code),
            },
            News::Saved(_, Err(error))
            | News::Deleted(_, Err(error))
            | News::Got(_, Err(error)) => failed(&error.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_cloud_names_follow_java() {
        assert_eq!(cloud_name("  Config do Zé!! "), "config_do_ze");
        assert_eq!(cloud_name("astabw"), "astabw");
        assert_eq!(cloud_name("!!"), "perfil");
        assert_eq!(cloud_name(&"a".repeat(50)).len(), MAX_NAME);
    }

    #[test]
    fn zetten_a_cloud_profile_goes_and_comes_back() {
        let mut config = ModConfig::default();
        config.set_enabled(mako_mods::FPS, false);
        config.set_enabled(mako_mods::ZOOM, true);
        let before = json!({
            "optifine": "ofFastRender:true\n",
            "minecraft": "fov:0.0\nofCoisa:1\nguiScale:2\n",
            "zetten": {"modules": {"so_do_java": {"enabled": true}}},
        });
        let options = "fov:90\nguiScale:5\nlang:pt_br\nkey_key.forward:17\nfullscreen:true\n";
        let data = bundle(&config, options, Some(&before));
        assert_eq!(data["optifine"], before["optifine"]);
        assert_eq!(
            data["zetten"]["modules"]["so_do_java"],
            json!({"enabled": true})
        );
        assert_eq!(
            data["minecraft"],
            "fov:0.5\nofCoisa:1\nguiScale:2\nkey_key.forward:17\n"
        );
        let shared = read("pvp", &data.to_string()).unwrap();
        assert_eq!(shared.config, config);
        assert!(shared.options.starts_with("fov:90\n"));
        // Sem a nossa parte, como o Java deixa ao salvar por cima.
        let mut java = data;
        java.as_object_mut().unwrap().remove("rust");
        let shared = read("pvp", &java.to_string()).unwrap();
        assert!(!shared.config.enabled(mako_mods::FPS) && shared.config.enabled(mako_mods::ZOOM));
        java["mc"] = json!("26.3");
        assert_eq!(read("pvp", &java.to_string()).err(), Some("other_version"));
    }

    /// Salva, lista, baixa e apaga numa nuvem ligada neste computador, só quando pedido.
    #[test]
    #[ignore = "precisa de uma nuvem local"]
    fn zetten_a_local_cloud_keeps_a_profile() {
        let read_env = |name| std::env::var(name).unwrap();
        let base = read_env("ZETTEN_NUVEM");
        assert!(base.starts_with("http://127.0.0.1:"));
        let cloud = ZettenCloud::new(mako_auth::Endpoints::default(), &base).unwrap();
        let player = Player {
            name: read_env("ZETTEN_ACCOUNT_NICK"),
            uuid: String::new(),
            session: None,
            zetten: Some(mako_auth::Secret::new(read_env("ZETTEN_ACCOUNT_TOKEN"))),
        };
        // O que o Java deixou lá, antes de salvar por cima.
        let old = cloud.cloud_profile(&player, "pvp").unwrap();
        assert!(read("pvp", &old).is_ok());
        let account = (cloud, player);
        let mut config = ModConfig::default();
        config.set_enabled(mako_mods::FPS, false);
        save(&account, "pvp", &config, "fov:110\n").unwrap();
        save(&account, "novo", &config, "fov:110\n").unwrap();
        let (cloud, player) = &account;
        let names: Vec<_> = cloud
            .cloud_profiles(player)
            .unwrap()
            .into_iter()
            .map(|entry| (entry.name, entry.updated > 0))
            .collect();
        assert!(names.contains(&("pvp".into(), true)) && names.contains(&("novo".into(), true)));
        let data = cloud.cloud_profile(player, "pvp").unwrap();
        println!("{} letras", data.len());
        assert!(data.contains("so_do_java"));
        assert_eq!(read("pvp", &data).unwrap().config, config);
        cloud.delete_profile(player, "novo").unwrap();
        assert_eq!(
            cloud.cloud_profile(player, "novo").err().unwrap().0,
            "not_found"
        );
    }
}
