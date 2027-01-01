//! Os outros jogadores que usam o ZETTEN: o que cada um veste, o ícone e os emotes.
//!
//! As mesmas regras do Java (`CosmeticsSync`, `EmoteSync` e `ZettenAccount`): uma pergunta por minuto ao serviço, ou
//! logo que alguém novo aparece no TAB, e uma ligação ao vivo só enquanto há outro jogador do ZETTEN por perto. Conta sem
//! prova não pergunta nada: só a própria pessoa vê os cosméticos dela. A rede fica numa thread separada.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use mako_auth::{
    CloudError, Endpoints, GameSession, LiveSocket, MAX_ASKED, Player, Secret, ZettenCloud,
    valid_account_token,
};
use mako_client_cosmetics::zetten_locker::{self as locker, Loadout, Slot};
use mako_render::zetten::emote::{Cue, Emote, Moment};
use serde_json::{Map, Value, json};

const EVERY: Duration = Duration::from_secs(60);
const NEW_PLAYER: Duration = Duration::from_secs(10);
const AFTER_ERROR: Duration = Duration::from_secs(60);
const PING: Duration = Duration::from_secs(50);
const IDLE: Duration = Duration::from_secs(60);
const RETRY: Duration = Duration::from_secs(15);
const RETRY_MOST: Duration = Duration::from_secs(15 * 60);
/// Uma ligação que durou isto não foi uma falha.
const STEADY: Duration = Duration::from_secs(60);
const LOOK: Duration = Duration::from_secs(1);
const MAX_TARGETS: usize = 100;
const LATE: f32 = 0.25;
const SONG_LATE: f32 = 0.4;
const MAX_FILE: u64 = 4096;
const EMOTE: &str = "emote_";
/// O ícone que toda conta do ZETTEN tem.
const PLAIN_BADGE: &str = "badge";

/// Os lugares que vão na pergunta, com o nome que o serviço usa.
const WORN: [(Slot, &str); 7] = [
    (Slot::Cape, "cape"),
    (Slot::Wings, "wings"),
    (Slot::Badge, "badge"),
    (Slot::Head, "head"),
    (Slot::Headband, "headband"),
    (Slot::Pet, "pet"),
    (Slot::Aura, "aura"),
];

/// Um jogador do TAB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub uuid: u128,
    pub name: String,
}

/// O que o jogo sabe neste quadro.
pub struct Around<'a> {
    pub now: Instant,
    pub in_world: bool,
    /// O próprio nome e o UUID que o servidor deu.
    pub own: (&'a str, Option<u128>),
    pub session: Option<&'a GameSession>,
    /// Ver os cosméticos e os emotes dos outros.
    pub shows: (bool, bool),
}

/// O emote de outro jogador.
#[derive(Debug, Clone, Copy)]
struct Dance {
    emote: Emote,
    since: Instant,
    heard: f32,
    sung: bool,
}

/// Um som do emote de outro jogador.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heard {
    Cue(Cue),
    Song(Emote),
}

/// A conta ZETTEN de quem joga sem conta original.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Account {
    nick: String,
    token: Secret,
}

fn valid_nick(nick: &str) -> bool {
    (3..=16).contains(&nick.len()) && nick.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl Account {
    fn new(nick: &str, token: &str) -> Option<Self> {
        (valid_nick(nick) && valid_account_token(token)).then(|| Self {
            nick: nick.to_owned(),
            token: Secret::new(token.to_owned()),
        })
    }

    fn read(json: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(json).ok()?;
        Self::new(value.get("nick")?.as_str()?, value.get("token")?.as_str()?)
    }
}

/// O que a tela de cosméticos mostra da conta.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountView {
    pub nick: String,
    /// Joga sem conta original: dá para entrar na conta ZETTEN.
    pub can_sign_in: bool,
    pub signed_in: bool,
    pub busy: bool,
    pub error: Option<String>,
}

enum Job {
    Sync {
        player: Player,
        worn: Vec<(&'static str, String)>,
        ids: Vec<String>,
        names: Vec<String>,
    },
    Live(Player),
    SignIn(String, Secret),
    SignOut(Secret),
}

enum News {
    Synced(Result<Map<String, Value>, CloudError>),
    Live(Result<LiveSocket, CloudError>),
    SignedIn(String, Result<Secret, CloudError>),
}

fn work(cloud: ZettenCloud, jobs: &Receiver<Job>, news: &Sender<News>) {
    while let Ok(job) = jobs.recv() {
        let done = match job {
            Job::Sync {
                player,
                worn,
                ids,
                names,
            } => {
                let worn: Vec<_> = worn.iter().map(|(slot, id)| (*slot, id.as_str())).collect();
                News::Synced(cloud.sync(&player, &worn, &ids, &names))
            }
            Job::Live(player) => {
                let base = cloud.base().to_owned();
                let pass = cloud.pass(&player);
                News::Live(pass.and_then(|pass| LiveSocket::open(&base, "/emotes/live", &pass)))
            }
            Job::SignIn(nick, password) => {
                let done = cloud.sign_in(&nick, &password);
                News::SignedIn(nick, done)
            }
            Job::SignOut(token) => {
                // Sem rede ela vence sozinha.
                let _ = cloud.sign_out(&token);
                continue;
            }
        };
        if news.send(done).is_err() {
            return;
        }
    }
}

struct Worker {
    jobs: Sender<Job>,
    news: Receiver<News>,
}

impl Worker {
    fn start(cloud: ZettenCloud) -> Option<Self> {
        let (jobs, orders) = channel();
        let (out, news) = channel();
        std::thread::Builder::new()
            .name("zetten-online".into())
            .spawn(move || work(cloud, &orders, &out))
            .map_err(|error| log::warn!("cosméticos dos outros desligados: {error}"))
            .ok()?;
        Some(Self { jobs, news })
    }
}

#[derive(Default)]
pub struct Online {
    cloud: Option<ZettenCloud>,
    worker: Option<Worker>,
    file: Option<PathBuf>,
    account: Option<Account>,
    view: AccountView,
    /// Os jogadores do TAB e quem deles usa o ZETTEN.
    tab: Vec<Seen>,
    others: HashMap<u128, Arc<Loadout>>,
    asked: HashSet<u128>,
    /// Para quem foi a pergunta que ainda não voltou.
    asking: Option<Vec<Seen>>,
    last_sync: Option<Instant>,
    wait_until: Option<Instant>,
    sent: Option<Arc<Loadout>>,
    /// O que a conta tem, dito pelo serviço; `None` até a primeira resposta.
    owned: Option<HashSet<String>>,
    player: Option<Player>,
    warned: bool,
    looked: Option<Instant>,
    dances: HashMap<u128, Dance>,
    live: Option<LiveSocket>,
    connecting: bool,
    opened: Option<Instant>,
    needed: Option<Instant>,
    pinged: Option<Instant>,
    retry_at: Option<Instant>,
    failures: u32,
    /// Até quando dura o emote que os outros estão vendo.
    dancing_until: Option<Instant>,
}

fn compact(uuid: u128) -> String {
    format!("{uuid:032x}")
}

fn due(at: Option<Instant>, wait: Duration, now: Instant) -> bool {
    at.is_none_or(|at| now.saturating_duration_since(at) >= wait)
}

impl Online {
    /// `base` é o endereço do serviço; a sessão da conta ZETTEN fica em `file`.
    pub fn start(base: &str, file: Option<PathBuf>) -> Self {
        let given = |name: &str| std::env::var(name).unwrap_or_default();
        // O launcher entrega a sessão ao abrir o jogo.
        let account = Account::new(
            &given("ZETTEN_ACCOUNT_NICK"),
            &given("ZETTEN_ACCOUNT_TOKEN"),
        );
        let saved = || {
            let file = file.as_deref()?;
            if std::fs::metadata(file).ok()?.len() > MAX_FILE {
                return None;
            }
            Account::read(&std::fs::read_to_string(file).ok()?)
        };
        let cloud = ZettenCloud::new(Endpoints::default(), base)
            .map_err(|error| log::warn!("o serviço do ZETTEN ficou desligado: {error}"))
            .ok();
        Self {
            worker: cloud.clone().and_then(Worker::start),
            cloud,
            account: account.or_else(saved),
            file,
            ..Self::default()
        }
    }

    // ---- a conta

    fn save(&self) {
        let Some(file) = &self.file else { return };
        let done = match &self.account {
            None => match std::fs::remove_file(file) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
            Some(account) => {
                let text =
                    json!({ "nick": account.nick, "token": account.token.expose() }).to_string();
                let part = file.with_extension("json.part");
                std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, file))
            }
        };
        if let Err(error) = done {
            log::warn!("a sessão da conta ZETTEN não foi guardada: {error}");
        }
    }

    /// O cliente do serviço, para as outras partes usarem a mesma entrada.
    pub fn cloud(&self) -> Option<ZettenCloud> {
        self.cloud.clone()
    }

    /// Quem está jogando, como foi visto da última vez.
    pub fn player(&self) -> Option<&Player> {
        self.player.as_ref()
    }

    pub fn account(&self) -> &AccountView {
        &self.view
    }

    /// Entra com o nick do jogo e a senha que a pessoa digitou.
    pub fn sign_in(&mut self, password: Secret) {
        if self.view.busy || !self.view.can_sign_in {
            return;
        }
        if password.is_empty() {
            self.view.error = Some("empty".into());
            return;
        }
        let Some(worker) = &self.worker else { return };
        self.view.error = None;
        let job = Job::SignIn(self.view.nick.clone(), password);
        self.view.busy = worker.jobs.send(job).is_ok();
    }

    pub fn sign_out(&mut self) {
        if let (Some(account), Some(worker)) = (self.account.take(), &self.worker) {
            let _ = worker.jobs.send(Job::SignOut(account.token));
        }
        self.view.error = None;
        self.save();
        self.forget();
    }

    /// Esquece o que se sabe dos outros (trocou de conta ou desligou).
    fn forget(&mut self) {
        self.others.clear();
        self.asked.clear();
        self.dances.clear();
        self.live = None;
        self.dancing_until = None;
        self.last_sync = None;
        self.wait_until = None;
        self.owned = None;
    }

    fn learn_owned(&mut self, reply: &Map<String, Value>) {
        let Some(items) = reply.get("owned").and_then(Value::as_array) else {
            return;
        };
        let mut owned: HashSet<_> = items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect();
        if reply.get("admin").and_then(Value::as_bool) == Some(true) {
            owned.extend(locker::ITEMS.iter().map(|item| item.id.to_owned()));
        }
        self.owned = Some(owned);
    }

    /// O que vai para os outros. O serviço apaga um ícone que a conta não tem, e o jogador ficaria sem nenhum: aí vale
    /// o ícone normal, que é o que o Java mostra na própria tela.
    fn for_others(&self, mut worn: Arc<Loadout>) -> Arc<Loadout> {
        let badge = worn.id(Slot::Badge);
        let missing = !badge.is_empty()
            && self
                .owned
                .as_ref()
                .is_some_and(|owned| !owned.contains(badge));
        if missing && let Some(plain) = locker::find(PLAIN_BADGE) {
            Arc::make_mut(&mut worn).equip(plain);
        }
        worn
    }

    fn who(&self, around: &Around<'_>) -> Player {
        let (name, _) = around.own;
        match around.session {
            Some(session) => Player {
                name: session.name.clone(),
                uuid: session.uuid.replace('-', "").to_ascii_lowercase(),
                session: Some(session.access_token.clone()),
                zetten: None,
            },
            None => Player {
                name: name.to_owned(),
                uuid: String::new(),
                session: None,
                // Só vale para o mesmo nick: é por ele que os outros acham os cosméticos.
                zetten: self
                    .account
                    .as_ref()
                    .filter(|account| account.nick.eq_ignore_ascii_case(name))
                    .map(|account| account.token.clone()),
            },
        }
    }

    // ---- o que se sabe dos outros

    /// O que este jogador veste, se ele usa o ZETTEN.
    pub fn worn_by(&self, uuid: u128) -> Option<&Arc<Loadout>> {
        self.others.get(&uuid)
    }

    pub fn others(&self) -> impl Iterator<Item = (u128, &Arc<Loadout>)> {
        self.others.iter().map(|(uuid, worn)| (*uuid, worn))
    }

    pub fn moment(&self, uuid: u128, now: Instant) -> Option<Moment> {
        let dance = self.dances.get(&uuid)?;
        let seconds = now.saturating_duration_since(dance.since).as_secs_f32();
        (seconds <= dance.emote.seconds()).then_some(Moment {
            emote: dance.emote,
            seconds,
        })
    }

    /// Os sons que os outros fizeram desde o quadro passado; quem acabou de dançar sai da lista.
    pub fn hear(&mut self, now: Instant) -> Vec<(u128, Heard)> {
        let mut out = Vec::new();
        self.dances.retain(|uuid, dance| {
            let at = now.saturating_duration_since(dance.since).as_secs_f32();
            if at > dance.emote.seconds() {
                return false;
            }
            let from = dance.heard.max(at - LATE);
            let cues = dance.emote.cues(from, at).into_iter();
            out.extend(cues.map(|cue| (*uuid, Heard::Cue(cue))));
            dance.heard = at;
            if !std::mem::replace(&mut dance.sung, true) && at <= SONG_LATE {
                out.push((*uuid, Heard::Song(dance.emote)));
            }
            true
        });
        out
    }

    // ---- uma vez por quadro

    pub fn tick<'a>(&mut self, around: &Around<'_>, tab: impl Iterator<Item = (u128, &'a str)>) {
        if self.worker.is_none() {
            return;
        }
        let now = around.now;
        self.news(around);
        self.listen(around);
        if !due(self.looked, LOOK, now) {
            return;
        }
        self.looked = Some(now);
        let player = self.who(around);
        if self.player.as_ref() != Some(&player) {
            if self.player.is_some() {
                self.forget();
            }
            self.player = Some(player.clone());
            self.view.error = None;
        }
        // Só aparece no corpo e na tela o que a conta tem.
        locker::own(self.owned.iter().flatten().map(String::as_str));
        self.view.nick.clone_from(&player.name);
        self.view.can_sign_in = player.session.is_none() && valid_nick(&player.name);
        self.view.signed_in = player.zetten.is_some();
        self.tab.clear();
        if around.in_world {
            let (own_name, own) = around.own;
            let others = tab
                .filter(|(uuid, name)| Some(*uuid) != own && !name.eq_ignore_ascii_case(own_name));
            self.tab
                .extend(others.take(MAX_ASKED).map(|(uuid, name)| Seen {
                    uuid,
                    name: name.to_owned(),
                }));
        }
        let (cosmetics, emotes) = around.shows;
        if !cosmetics {
            self.others.clear();
        }
        if !cosmetics || !emotes {
            self.dances.clear();
        }
        if player.session.is_none() && player.zetten.is_none() {
            return;
        }
        self.sync(around, &player);
        self.keep_live(now, &player);
    }

    fn sync(&mut self, around: &Around<'_>, player: &Player) {
        let now = around.now;
        let shows = around.shows.0;
        let worn = self.for_others(locker::chosen());
        let new_player = shows
            && due(self.last_sync, NEW_PLAYER, now)
            && self.tab.iter().any(|seen| !self.asked.contains(&seen.uuid));
        let changed = self.sent.as_ref() != Some(&worn);
        if !(changed || new_player || due(self.last_sync, EVERY, now))
            || self.asking.is_some()
            || self.wait_until.is_some_and(|until| now < until)
        {
            return;
        }
        let Some(worker) = &self.worker else { return };
        let asked = if shows { self.tab.clone() } else { Vec::new() };
        let mut wears: Vec<_> = WORN
            .iter()
            .map(|(slot, name)| (*name, worn.id(*slot).to_owned()))
            .collect();
        wears.push(("pet2", worn.second_pet().to_owned()));
        let job = Job::Sync {
            player: player.clone(),
            worn: wears,
            ids: asked.iter().map(|seen| compact(seen.uuid)).collect(),
            names: asked.iter().map(|seen| seen.name.clone()).collect(),
        };
        if worker.jobs.send(job).is_ok() {
            self.asked = asked.iter().map(|seen| seen.uuid).collect();
            self.asking = Some(asked);
            self.last_sync = Some(now);
            self.sent = Some(worn);
        }
    }

    fn news(&mut self, around: &Around<'_>) {
        while let Some(news) = self.worker.as_ref().and_then(|w| w.news.try_recv().ok()) {
            match news {
                News::Synced(Ok(reply)) => {
                    self.warned = false;
                    let asked = self.asking.take().unwrap_or_default();
                    self.learn_owned(&reply);
                    if around.shows.0 {
                        self.learn(&asked, &reply);
                    }
                }
                News::Synced(Err(error)) => {
                    self.asking = None;
                    self.refused(&error, around.now);
                }
                News::Live(done) => {
                    self.connecting = false;
                    match done {
                        Ok(live) if self.player.is_some() => {
                            self.live = Some(live);
                            self.opened = Some(around.now);
                            self.pinged = Some(around.now);
                        }
                        Ok(_) => {}
                        Err(error) => {
                            if self.failures == 0 {
                                log::warn!("emotes dos outros sem ligação: {error}");
                            }
                            self.later(around.now);
                        }
                    }
                }
                News::SignedIn(nick, done) => {
                    self.view.busy = false;
                    match done {
                        Ok(token) => {
                            self.account = Some(Account { nick, token });
                            self.save();
                            self.forget();
                        }
                        Err(error) => self.view.error = Some(error.0),
                    }
                }
            }
        }
    }

    fn refused(&mut self, error: &CloudError, now: Instant) {
        // O serviço disse que esta sessão não vale mais: é só entrar de novo.
        if error.0 == "session" && self.account.take().is_some() {
            self.save();
            self.forget();
        }
        self.wait_until = Some(now + AFTER_ERROR);
        self.sent = None;
        if !std::mem::replace(&mut self.warned, true) {
            log::warn!("cosméticos dos outros: {error}; tento de novo em 1 min");
        }
    }

    /// Guarda quem usa o ZETTEN: pelo UUID ou, em servidor pirata, pelo nick.
    fn learn(&mut self, asked: &[Seen], reply: &Map<String, Value>) {
        let part = |key: &str| reply.get(key).and_then(Value::as_object);
        let (users, named) = (part("users"), part("named"));
        for seen in asked {
            let by_id = users.and_then(|users| users.get(&compact(seen.uuid)));
            let by_name = || named.and_then(|named| named.get(&seen.name.to_ascii_lowercase()));
            let found = by_id.or_else(by_name).and_then(Value::as_object);
            match found.map(Loadout::of_player) {
                Some(worn) => {
                    if self.others.get(&seen.uuid).map(Arc::as_ref) != Some(&worn) {
                        self.others.insert(seen.uuid, Arc::new(worn));
                    }
                }
                None => {
                    self.others.remove(&seen.uuid);
                }
            }
        }
    }

    // ---- emotes ao vivo

    fn friends(&self) -> Vec<&Seen> {
        let known = |seen: &&Seen| self.others.contains_key(&seen.uuid);
        self.tab.iter().filter(known).take(MAX_TARGETS).collect()
    }

    fn later(&mut self, now: Instant) {
        let wait = (RETRY * (1 << self.failures.min(6))).min(RETRY_MOST);
        self.failures += 1;
        let mut dice = [0; 2];
        let _ = getrandom::fill(&mut dice);
        // Espalhado: ninguém volta todo mundo junto.
        let spread = Duration::from_millis(u64::from(u16::from_le_bytes(dice)) % 5000);
        self.retry_at = Some(now + wait + spread);
    }

    fn keep_live(&mut self, now: Instant, player: &Player) {
        if !self.friends().is_empty() {
            self.needed = Some(now);
        }
        let needed = !due(self.needed, IDLE, now);
        match &self.live {
            Some(_) if !needed => self.live = None,
            Some(live) => {
                if due(self.pinged, PING, now) {
                    live.send("ping".into());
                    self.pinged = Some(now);
                }
            }
            None => {
                if needed
                    && !self.connecting
                    && self.retry_at.is_none_or(|at| now >= at)
                    && let Some(worker) = &self.worker
                {
                    self.connecting = worker.jobs.send(Job::Live(player.clone())).is_ok();
                }
            }
        }
    }

    fn listen(&mut self, around: &Around<'_>) {
        loop {
            match self.live.as_ref().map(LiveSocket::next) {
                Some(Ok(Some(text))) => self.received(&text, around),
                Some(Err(_)) => {
                    self.live = None;
                    if due(self.opened, STEADY, around.now) {
                        self.failures = 0;
                    }
                    self.later(around.now);
                }
                Some(Ok(None)) | None => return,
            }
        }
    }

    /// Aviso de outro jogador: vale se ele está no TAB.
    fn received(&mut self, text: &str, around: &Around<'_>) {
        let Ok(Value::Object(message)) = serde_json::from_str(text) else {
            return;
        };
        let field = |key: &str| message.get(key).and_then(Value::as_str).unwrap_or_default();
        let account = u128::from_str_radix(field("u"), 16).ok();
        let name = field("n");
        let by_id = self.tab.iter().find(|seen| Some(seen.uuid) == account);
        let who = by_id.or_else(|| {
            let mut tab = self.tab.iter();
            tab.find(|seen| !name.is_empty() && seen.name.eq_ignore_ascii_case(name))
        });
        let Some(uuid) = who.map(|seen| seen.uuid) else {
            return;
        };
        match field("t") {
            "stop" => {
                self.dances.remove(&uuid);
            }
            "play" if around.shows.0 && around.shows.1 => {
                // Um emote de versão mais nova é ignorado.
                if let Some(emote) = Emote::of(&format!("{EMOTE}{}", field("e"))) {
                    self.dances.insert(
                        uuid,
                        Dance {
                            emote,
                            since: around.now,
                            heard: -1.0,
                            sung: false,
                        },
                    );
                }
            }
            _ => {}
        }
    }

    fn message(&self, kind: &str, emote: Option<Emote>) -> Option<String> {
        let to = self.friends();
        if to.is_empty() {
            return None;
        }
        let mut message = Map::new();
        message.insert("t".into(), kind.into());
        if let Some(emote) = emote {
            message.insert("e".into(), emote.id().trim_start_matches(EMOTE).into());
        }
        let ids: Vec<_> = to.iter().map(|seen| compact(seen.uuid)).collect();
        let names: Vec<_> = to.iter().map(|seen| seen.name.clone()).collect();
        message.insert("ids".into(), ids.into());
        message.insert("names".into(), names.into());
        Some(Value::Object(message).to_string())
    }

    /// Diz aos outros jogadores do ZETTEN o emote que está tocando, quando ele muda. Com outro nome no TAB (`/nick`)
    /// nada é dito: entregaria quem a pessoa é.
    pub fn announce(&mut self, playing: Option<Emote>, named_as_account: bool, now: Instant) {
        let Some(live) = &self.live else {
            self.dancing_until = None;
            return;
        };
        match playing {
            Some(emote) => {
                if let Some(text) = self
                    .message("play", Some(emote))
                    .filter(|_| named_as_account)
                    && live.send(text)
                {
                    self.dancing_until = Some(now + Duration::from_secs_f32(emote.seconds()));
                }
            }
            None => {
                // Se ele já ia acabar sozinho, os outros também já pararam de ver.
                let left = self.dancing_until.take();
                if left.is_some_and(|until| now + Duration::from_millis(300) < until)
                    && let Some(text) = self.message("stop", None)
                {
                    live.send(text);
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn around(now: Instant) -> Around<'static> {
        Around {
            now,
            in_world: true,
            own: ("Euzinho", Some(1)),
            session: None,
            shows: (true, true),
        }
    }

    fn seen(uuid: u128, name: &str) -> Seen {
        Seen {
            uuid,
            name: name.into(),
        }
    }

    fn reply(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    /// Dois jogadores do ZETTEN no TAB: um achado pelo UUID, o outro pelo nick (servidor pirata).
    fn knowing() -> Online {
        let mut online = Online {
            tab: vec![seen(2, "Original"), seen(3, "Pirata"), seen(4, "Outro")],
            ..Online::default()
        };
        let asked = online.tab.clone();
        let users = reply(json!({
            "users": { compact(2): { "cape": "cape_aoi", "badge": "badge_tiktok" } },
            "named": { "pirata": { "wings": "wings_angel" } },
        }));
        online.learn(&asked, &users);
        online
    }

    #[test]
    fn zetten_players_are_known_by_uuid_or_by_nick() {
        let mut online = knowing();
        let worn = |online: &Online, uuid, slot| {
            let worn = online.worn_by(uuid).map(|worn| worn.id(slot).to_owned());
            worn.unwrap_or_else(|| "?".into())
        };
        assert_eq!(worn(&online, 2, Slot::Cape), "cape_aoi");
        assert_eq!(worn(&online, 2, Slot::Badge), "badge_tiktok");
        assert_eq!(worn(&online, 3, Slot::Wings), "wings_angel");
        assert_eq!(worn(&online, 3, Slot::Badge), "badge");
        assert_eq!(worn(&online, 4, Slot::Badge), "?");
        // Saiu do ZETTEN: a próxima resposta não fala mais dele.
        let asked = [seen(2, "Original")];
        online.learn(&asked, &reply(json!({ "users": {}, "named": {} })));
        assert!(online.worn_by(2).is_none() && online.worn_by(3).is_some());
    }

    #[test]
    fn zetten_an_emote_of_someone_in_the_tab_plays_and_stops() {
        let mut online = knowing();
        let now = Instant::now();
        let at = around(now);
        let from = |u: u128, n: &str, t: &str, e: &str| {
            json!({ "t": t, "e": e, "u": compact(u), "n": n }).to_string()
        };
        online.received(&from(2, "Original", "play", "king"), &at);
        online.received(&from(99, "pirata", "play", "vento"), &at);
        online.received(&from(98, "Sumido", "play", "king"), &at);
        online.received(&from(4, "Outro", "play", "do_futuro"), &at);
        online.received("lixo", &at);
        let later = now + Duration::from_secs(1);
        assert_eq!(online.moment(2, later).unwrap().emote, Emote::King);
        assert_eq!(online.moment(3, later).unwrap().emote, Emote::Vento);
        assert!(online.moment(4, later).is_none());
        assert_eq!(online.dances.len(), 2);
        // Um som atrasado demais não toca mais.
        let heard = online.hear(now + Duration::from_millis(300));
        assert!(heard.contains(&(3, Heard::Cue(Cue::Sound("random.pop", 0.7)))));
        assert!(heard.contains(&(3, Heard::Song(Emote::Vento))));
        assert!(online.hear(now + Duration::from_millis(310)).is_empty());
        online.received(&from(2, "", "stop", ""), &at);
        assert!(online.moment(2, later).is_none());
        // Acabou sozinho.
        online.hear(now + Duration::from_secs(60));
        assert!(online.dances.is_empty());
    }

    #[test]
    fn zetten_the_own_emote_goes_only_to_zetten_players() {
        let online = knowing();
        let text = online.message("play", Some(Emote::King)).unwrap();
        let sent: Value = serde_json::from_str(&text).unwrap();
        assert_eq!((&sent["t"], &sent["e"]), (&json!("play"), &json!("king")));
        assert_eq!(sent["ids"], json!([compact(2), compact(3)]));
        assert_eq!(sent["names"], json!(["Original", "Pirata"]));
        assert!(
            Online::default()
                .message("play", Some(Emote::King))
                .is_none()
        );
    }

    #[test]
    fn zetten_an_icon_the_account_lacks_becomes_the_plain_one() {
        let wearing = |ids: &[&str]| {
            let mut worn = Loadout::default();
            for item in ids.iter().filter_map(|id| locker::find(id)) {
                worn.equip(item);
            }
            Arc::new(worn)
        };
        let mut online = Online::default();
        let crown = wearing(&["cape_neymar", "badge_owner"]);
        assert_eq!(online.for_others(crown.clone()), crown);
        online.learn_owned(&reply(json!({ "owned": ["badge", "badge_tiktok"] })));
        let shown = online.for_others(crown.clone());
        assert_eq!(shown.id(Slot::Badge), "badge");
        assert_eq!(shown.id(Slot::Cape), "cape_neymar");
        let tiktok = wearing(&["badge_tiktok"]);
        assert_eq!(online.for_others(tiktok.clone()), tiktok);
        // Quem tirou o ícone continua sem ele.
        let none = wearing(&["cape_neymar"]);
        assert_eq!(online.for_others(none.clone()), none);
        online.learn_owned(&reply(json!({ "owned": ["badge"], "admin": true })));
        assert_eq!(online.for_others(crown.clone()), crown);
        // Outra conta: o que a primeira tinha não vale mais.
        online.forget();
        assert!(online.owned.is_none());
    }

    #[test]
    fn zetten_the_wait_between_tries_grows() {
        let mut online = Online::default();
        let now = Instant::now();
        let mut wait = || {
            online.later(now);
            (online.retry_at.unwrap() - now).as_secs()
        };
        assert!((15..=20).contains(&wait()));
        assert!((30..=35).contains(&wait()));
        for _ in 0..8 {
            wait();
        }
        assert!((900..=905).contains(&wait()));
    }

    #[test]
    fn zetten_the_account_is_kept_in_its_file_and_only_for_its_nick() {
        let folder = std::env::temp_dir().join(format!("zetten-conta-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("account.json");
        let token = "0123456789abcdef".repeat(4);
        let mut online = Online {
            file: Some(file.clone()),
            account: Account::new("euzinho", &token),
            ..Online::default()
        };
        online.save();
        let saved = Account::read(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(saved, online.account.clone().unwrap());
        let now = Instant::now();
        assert!(online.who(&around(now)).zetten.is_some());
        let other = Around {
            own: ("Outro", None),
            ..around(now)
        };
        assert!(online.who(&other).zetten.is_none());
        // O serviço não aceita mais a sessão: ela sai do arquivo.
        online.refused(&CloudError("session".into()), now);
        assert!(online.account.is_none() && !file.exists());
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(Account::new("a b", &token).is_none());
        assert!(Account::new("abc", "curta").is_none());
    }

    /// Dois jogadores de verdade contra o serviço rodando neste computador (`ZETTEN_NUVEM`), com contas de teste.
    #[test]
    #[ignore = "precisa do serviço ligado neste computador"]
    fn zetten_two_players_meet_on_the_local_service() {
        let given = |name: &str| std::env::var(name).unwrap();
        let base = given("ZETTEN_NUVEM");
        assert!(base.starts_with("http://127.0.0.1:"));
        let nicks = [given("ZETTEN_TESTE_A"), given("ZETTEN_TESTE_B")];
        // A coroa do dono não é de nenhuma das duas contas: os outros têm que ver o ícone normal.
        locker::wear(&["wings_black", "badge_owner"]);
        let mut players = nicks.each_ref().map(|_| Online::start(&base, None));
        let step = |players: &mut [Online; 2], done: &dyn Fn(&[Online; 2]) -> bool| {
            for _ in 0..1500 {
                for (at, online) in players.iter_mut().enumerate() {
                    let own = at as u128 + 1;
                    let around = Around {
                        own: (&nicks[at], Some(own)),
                        ..around(Instant::now())
                    };
                    let tab = nicks.iter().enumerate();
                    online.tick(
                        &around,
                        tab.map(|(at, nick)| (at as u128 + 1, nick.as_str())),
                    );
                }
                if done(players) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            false
        };
        assert!(step(&mut players, &|p| p
            .iter()
            .all(|p| p.view.can_sign_in)));
        for online in &mut players {
            online.sign_in(Secret::new("errada".into()));
        }
        assert!(step(&mut players, &|p| p
            .iter()
            .all(|p| p.view.error.is_some())));
        assert_eq!(players[0].view.error.as_deref(), Some("wrong_login"));
        for online in &mut players {
            online.sign_in(Secret::new(given("ZETTEN_TESTE_SENHA")));
        }
        assert!(step(&mut players, &|p| p.iter().all(|p| p.view.signed_in)));
        // Quem pergunta primeiro ainda não acha o outro; a próxima pergunta seria só em um minuto.
        assert!(step(&mut players, &|p| p.iter().all(|p| p
            .asking
            .is_none()
            && p.sent
                .as_ref()
                .is_some_and(|sent| sent.id(Slot::Badge) == "badge"))));
        for online in &mut players {
            online.last_sync = None;
            online.wait_until = None;
        }
        // A primeira resposta pode ser de antes de o outro saber que não tem a coroa.
        let sees = |online: &Online, other: u128| {
            online
                .worn_by(other)
                .is_some_and(|worn| worn.id(Slot::Badge) == "badge")
        };
        assert!(step(&mut players, &|p| sees(&p[0], 2) && sees(&p[1], 1)));
        assert_eq!(
            players[0].worn_by(2).unwrap().id(Slot::Wings),
            "wings_black"
        );
        assert!(step(&mut players, &|p| p.iter().all(|p| p.live.is_some())));
        players[0].announce(Some(Emote::Groove), true, Instant::now());
        assert!(step(&mut players, &|p| p[1]
            .moment(1, Instant::now())
            .is_some()));
        players[0].announce(None, true, Instant::now());
        assert!(step(&mut players, &|p| p[1]
            .moment(1, Instant::now())
            .is_none()));
    }
}
