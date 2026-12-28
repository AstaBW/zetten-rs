//! O que o cliente já sabe quando o servidor manda você para outro mundo (`WorldMirror` do Java): a lista do TAB, os
//! times e o placar continuam valendo e não são mandados de novo. Sem isso, um replay que começa na partida não teria os
//! nomes, as skins e as cores dos times.

use mako_protocol::play::clientbound::{ChangeGameState, JoinGame, Respawn};
use mako_protocol::play::players::PlayerListItem;
use mako_protocol::play::server_ui::{DisplayScoreboard, ScoreboardObjective, Teams, UpdateScore};
use mako_protocol::{Packet, Result};
use mako_world::scoreboard::{ObjectiveMode, SLOT_COUNT, Scoreboard, TeamAction, TeamInfo};
use mako_world::{PlayerList, PlayerListUpdate};

use super::packets;

const HARDCORE: u8 = 8;
const REASON_GAMEMODE: u8 = 3;

#[derive(Debug, Default)]
pub struct WorldMirror {
    join: Option<JoinGame>,
    tab: PlayerList,
    board: Scoreboard,
    header_footer: Option<Vec<u8>>,
}

fn add<P: Packet>(out: &mut Vec<Vec<u8>>, packet: &P) {
    match packet.encode() {
        Ok(raw) => out.push(raw),
        Err(error) => log::warn!("Replay: o pacote {:#04x} não foi guardado: {error}", P::ID),
    }
}

/// Todos os jogadores da lista num pacote só.
pub fn add_tab(out: &mut Vec<Vec<u8>>, tab: &PlayerList) {
    if !tab.is_empty() {
        let update = PlayerListUpdate::Add(tab.iter().cloned().collect());
        add(out, &PlayerListItem { update });
    }
}

/// Os pacotes que montam este placar do zero, times incluídos.
pub fn add_board(out: &mut Vec<Vec<u8>>, board: &Scoreboard) {
    for (name, objective) in board.objectives() {
        let mode = ObjectiveMode::Create {
            display_name: objective.display_name.clone(),
            kind: objective.kind,
        };
        let name = name.to_owned();
        add(out, &ScoreboardObjective { name, mode });
    }
    for (objective, _) in board.objectives() {
        for (owner, value) in board.scores(objective) {
            let score = UpdateScore {
                owner: owner.to_owned(),
                objective: objective.to_owned(),
                value: Some(value),
            };
            add(out, &score);
        }
    }
    for slot in 0..SLOT_COUNT as i8 {
        if let Some((objective, _)) = board.objective_in_slot(slot) {
            let objective = objective.to_owned();
            add(out, &DisplayScoreboard { slot, objective });
        }
    }
    for (name, team) in board.teams() {
        let info = TeamInfo {
            display_name: team.display_name.clone(),
            prefix: team.prefix.clone(),
            suffix: team.suffix.clone(),
            flags: team.flags,
            name_tag_visibility: team.visibility.wire_name().to_owned(),
            color: team.color,
        };
        let players = team.members().map(str::to_owned).collect();
        let action = TeamAction::Create { info, players };
        let name = name.to_owned();
        add(out, &Teams { name, action });
    }
}

impl WorldMirror {
    /// Um pacote que chegou. Diz se com ele começa outro mundo.
    pub fn feed(&mut self, id: u8, raw: &[u8]) -> bool {
        self.read(id, raw).unwrap_or_else(|error| {
            log::warn!("Replay: pacote {id:#04x} que o jogo não entende: {error}");
            false
        })
    }

    fn read(&mut self, id: u8, raw: &[u8]) -> Result<bool> {
        match i32::from(id) {
            JoinGame::ID => {
                // Igual ao jogo: a lista do TAB continua (é da conexão), o placar é outro (é do mundo).
                self.join = Some(JoinGame::decode(raw)?);
                self.board.clear();
                return Ok(true);
            }
            Respawn::ID => {
                let packet = Respawn::decode(raw)?;
                let Some(join) = &mut self.join else {
                    return Ok(false);
                };
                // A mesma regra do jogo: só outra dimensão troca de mundo.
                let other = i32::from(join.dimension) != packet.dimension;
                join.dimension = packet.dimension as i8;
                join.gamemode = packet.gamemode & !HARDCORE | join.gamemode & HARDCORE;
                join.difficulty = packet.difficulty;
                join.level_type = packet.level_type;
                return Ok(other);
            }
            ChangeGameState::ID => {
                let packet = ChangeGameState::decode(raw)?;
                if let Some(join) = self
                    .join
                    .as_mut()
                    .filter(|_| packet.reason == REASON_GAMEMODE)
                {
                    let mode = (packet.value + 0.5) as u8;
                    join.gamemode = mode & !HARDCORE | join.gamemode & HARDCORE;
                }
            }
            PlayerListItem::ID => self.tab.apply(PlayerListItem::decode(raw)?.update),
            ScoreboardObjective::ID => {
                let packet = ScoreboardObjective::decode(raw)?;
                self.board.apply_objective(&packet.name, packet.mode);
            }
            UpdateScore::ID => {
                let packet = UpdateScore::decode(raw)?;
                match packet.value {
                    Some(value) => self
                        .board
                        .set_score(&packet.owner, &packet.objective, value),
                    None => self.board.remove_score(&packet.owner, &packet.objective),
                }
            }
            DisplayScoreboard::ID => {
                let packet = DisplayScoreboard::decode(raw)?;
                self.board.set_display(packet.slot, &packet.objective);
            }
            Teams::ID => {
                let packet = Teams::decode(raw)?;
                self.board.apply_team(&packet.name, packet.action);
            }
            _ if id == packets::HEADER_FOOTER => self.header_footer = Some(raw.to_vec()),
            _ => {}
        }
        Ok(false)
    }

    /// Os pacotes que remontam o que já se sabia ao entrar neste mundo: a entrada, o TAB, os times e o placar.
    pub fn snapshot(&self) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let Some(join) = &self.join else {
            return out;
        };
        add(&mut out, join);
        add_tab(&mut out, &self.tab);
        add_board(&mut out, &self.board);
        out.extend(self.header_footer.clone());
        out
    }
}

#[cfg(test)]
mod tests {
    use mako_world::PlayerInfo;
    use mako_world::scoreboard::ObjectiveKind;

    use super::*;

    fn join(gamemode: u8) -> JoinGame {
        JoinGame {
            entity_id: 9,
            gamemode,
            dimension: 0,
            difficulty: 1,
            max_players: 20,
            level_type: "default".into(),
            reduced_debug_info: false,
        }
    }

    fn feed<P: Packet>(mirror: &mut WorldMirror, packet: &P) -> bool {
        mirror.feed(P::ID as u8, &packet.encode().unwrap())
    }

    #[test]
    fn zetten_replay_mirror_rebuilds_the_tab_and_the_board() {
        let mut mirror = WorldMirror::default();
        assert!(mirror.snapshot().is_empty());
        assert!(feed(&mut mirror, &join(2 | HARDCORE)));
        let player = PlayerInfo {
            uuid: 5,
            name: "Fulano".into(),
            properties: Vec::new(),
            gamemode: 0,
            ping: 30,
            display_name: None,
            textures: None,
        };
        let update = PlayerListUpdate::Add(vec![player]);
        assert!(!feed(&mut mirror, &PlayerListItem { update }));
        let respawn = |dimension| Respawn {
            dimension,
            difficulty: 2,
            gamemode: 0,
            level_type: "flat".into(),
        };
        assert!(!feed(&mut mirror, &respawn(0)), "renasceu no mesmo mundo");
        assert!(feed(&mut mirror, &respawn(-1)));
        let mode = ObjectiveMode::Create {
            display_name: "§bBED WARS".into(),
            kind: ObjectiveKind::Hearts,
        };
        let name = "lado".to_owned();
        feed(&mut mirror, &ScoreboardObjective { name, mode });
        let score = UpdateScore {
            owner: "linha".into(),
            objective: "lado".into(),
            value: Some(4),
        };
        feed(&mut mirror, &score);
        let objective = "lado".to_owned();
        feed(&mut mirror, &DisplayScoreboard { slot: 1, objective });
        let info = TeamInfo {
            prefix: "§c".into(),
            name_tag_visibility: "never".into(),
            ..TeamInfo::default()
        };
        let action = TeamAction::Create {
            info,
            players: vec!["Fulano".into()],
        };
        let name = "vermelho".to_owned();
        feed(&mut mirror, &Teams { name, action });
        assert!(!mirror.feed(0x3E, &[0x3E, 200]), "pacote estragado");

        let mut again = WorldMirror::default();
        for raw in mirror.snapshot() {
            again.feed(raw[0], &raw);
        }
        let known = again.join.as_ref().unwrap();
        assert_eq!((known.dimension, known.gamemode), (-1, HARDCORE));
        assert_eq!(known.level_type, "flat");
        assert_eq!(again.tab.get(5).unwrap().ping, 30);
        assert_eq!(again.board.score("linha", "lado"), Some(4));
        assert_eq!(again.board.objective_in_slot(1).unwrap().0, "lado");
        let (_, team) = again.board.team_of("Fulano").unwrap();
        assert_eq!(team.prefix, "§c");
        assert_eq!(team.visibility.wire_name(), "never");
    }
}
