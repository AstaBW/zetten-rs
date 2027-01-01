//! A lista de mods do ZETTEN, na ordem do Java (`ZettenModules`).
//!
//! Os nomes, textos e padrões são os do ZETTEN. A chave de cada opção é a que o motor lê, por isso
//! ela não muda aqui.

use super::{
    BORDERLESS, CAPE_PHYSICS, CENTERED_INVENTORY, CHAT_HOTKEYS, COLOR_SATURATION, CPS_FORMATS,
    EMOTES, FRAME_TIME, GUI_SCALE, HEIGHT_LIMIT, HELD_ITEM, HIT_DELAY, KILL_EFFECTS,
    MINIMAL_BOBBING, MUSH_BEDWARS, MUSH_OVERLAY, MUSIC, NO_HIT_DELAY, NO_SCROLL, REACH, REPLAY,
    SCREENSHOTS, SKIN_3D, SOUND_FILTER, STRETCHED, TIME_CHANGER, WEATHER_CHANGER,
};
use crate::KeyBind;
use crate::catalog::{Category, ModInfo, SettingDef, SettingKind};

const fn toggle(key: &'static str, label: &'static str, default: bool) -> SettingDef {
    let kind = SettingKind::Toggle { default };
    def(key, label, kind)
}

const fn color(key: &'static str, label: &'static str, default: u32, alpha: bool) -> SettingDef {
    def(key, label, SettingKind::Color { default, alpha })
}

const fn key(label: &'static str, default: KeyBind) -> SettingDef {
    def("key", label, SettingKind::Key { default })
}

/// Uma tecla que não é a principal do mod, e nasce vazia.
const fn free_key(key: &'static str, label: &'static str) -> SettingDef {
    let default = KeyBind::NONE;
    def(key, label, SettingKind::Key { default })
}

const fn key_for(key: &'static str, label: &'static str, code: i32) -> SettingDef {
    let default = KeyBind::single(code);
    def(key, label, SettingKind::Key { default })
}

const fn range(
    key: &'static str,
    label: &'static str,
    (min, max, step): (f32, f32, f32),
    default: f32,
) -> SettingDef {
    let kind = SettingKind::Range {
        min,
        max,
        step,
        default,
    };
    def(key, label, kind)
}

const fn choice(
    key: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    default: usize,
) -> SettingDef {
    def(key, label, SettingKind::Choice { options, default })
}

const fn def(key: &'static str, label: &'static str, kind: SettingKind) -> SettingDef {
    SettingDef {
        key,
        label,
        help: "",
        kind,
    }
}

const fn hud(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    place: (f32, f32),
    settings: &'static [SettingDef],
) -> ModInfo {
    ModInfo {
        id,
        name,
        description,
        category: Category::PvpHud,
        new: false,
        hud: Some(place),
        settings,
    }
}

const fn visual(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    settings: &'static [SettingDef],
) -> ModInfo {
    ModInfo {
        id,
        name,
        description,
        category: Category::Visual,
        new: false,
        hud: None,
        settings,
    }
}

const SCALES: &[&str] = &[
    "Do jogo",
    "Pequena",
    "Normal",
    "Grande",
    "Enorme",
    "Automática",
];
const FORMAT: &str = "Formato";
const BACKGROUND: SettingDef = toggle("background", "Fundo", true);
const NO_BACKGROUND: SettingDef = toggle("background", "Fundo", false);
const BACKGROUND_COLOR: SettingDef = color("background_color", "Cor do fundo", 0x0a0a_0a8c, true);
const TEXT_COLOR: SettingDef = color("text_color", "Cor do texto", 0xf2f2_f2ff, false);
const TEXT_SHADOW: SettingDef = toggle("text_shadow", "Sombra no texto", false);
/// Na ordem de `mako_render::sysfont::Face`, com a do jogo na frente.
const FONT: SettingDef = choice(
    "font",
    "Fonte",
    &[
        "Minecraft",
        "Arial",
        "Segoe UI",
        "Verdana",
        "Tahoma",
        "Trebuchet MS",
        "Consolas",
        "Courier New",
        "Georgia",
        "Times New Roman",
        "Comic Sans MS",
        "Impact",
    ],
    0,
);
const RESET_AFTER: SettingDef = range("reset_after", "Limpar após (s)", (1.0, 10.0, 0.5), 3.0);
const PERCENT: (f32, f32, f32) = (0.0, 100.0, 5.0);

pub const BUILTIN: &[ModInfo] = &[
    hud(
        crate::FPS,
        "FPS Counter",
        "Quadros por segundo em tempo real.",
        (0.005, 0.0),
        &[
            choice(
                "format",
                FORMAT,
                &["144 FPS", "FPS: 144", "[144 FPS]", "144"],
                0,
            ),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::CPS,
        "CPS Counter",
        "Cliques por segundo dos botões do mouse.",
        (0.005, 0.064),
        &[
            toggle("right", "Mostrar botão direito", true),
            choice("format", FORMAT, CPS_FORMATS, 0),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::PING,
        "Ping Counter",
        "Latência até o servidor.",
        (0.005, 0.128),
        &[
            choice("format", FORMAT, &["42 ms", "ms: 42", "[42 ms]", "42"], 0),
            toggle("nametag", "Ping na nametag (em cima do nick)", false),
            toggle("hide", "Tirar o ping da tela", false),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::KEYSTROKES,
        "Keystrokes",
        "Mostra WASD, mouse e espaço pressionados.",
        (0.005, 0.64),
        &[
            toggle("mouse", "Mostrar mouse", true),
            toggle("mouse_cps", "CPS nos botões", true),
            toggle("space", "Mostrar espaço", true),
            color("pressed_color", "Cor pressionada", 0xf2f2_f2e6, true),
            color("pressed_text", "Texto pressionado", 0x0a0a_0aff, false),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::ARMOR_STATUS,
        "Armor Status",
        "Armadura e item na mão com durabilidade.",
        (0.99, 0.68),
        &[
            choice(
                "durability",
                "Durabilidade",
                &["Valor", "Valor e máximo", "Porcentagem", "Barra", "Oculta"],
                2,
            ),
            toggle("held", "Mostrar item na mão", true),
            toggle("durability_color", "Colorir durabilidade", true),
            NO_BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::POTION_STATUS,
        "Potion Effects",
        "Efeitos ativos com nível e duração.",
        (0.995, 0.27),
        &[
            toggle("icons", "Mostrar ícone", true),
            NO_BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::DIRECTION,
        "Direction HUD",
        "A direção do seu olhar.",
        (0.5, 0.0),
        &[
            choice("format", FORMAT, &["Nome e eixo", "Bússola", "Graus"], 1),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::COORDINATES,
        "Coordinates HUD",
        "Posição X/Y/Z e direção.",
        (0.995, 0.0),
        &[
            toggle("facing", "Mostrar direção", true),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::SPEEDOMETER,
        "Speedometer",
        "Sua velocidade horizontal real.",
        (0.005, 0.32),
        &[
            choice("unit", "Unidade", &["Blocos/s", "km/h"], 0),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        REACH,
        "Reach Display",
        "Distância do seu último golpe.",
        (0.005, 0.192),
        &[
            RESET_AFTER,
            choice(
                "format",
                FORMAT,
                &["2.87 blocks", "blocks: 2.87", "[2.87 blocks]", "2.87"],
                0,
            ),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::COMBO,
        "Combo Counter",
        "Golpes seguidos sem levar dano.",
        (0.005, 0.256),
        &[
            range("timeout", "Tempo limite (s)", (1.0, 10.0, 0.5), 2.5),
            choice(
                "format",
                FORMAT,
                &["3 Combo", "Combo: 3", "[3 Combo]", "3"],
                0,
            ),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        HELD_ITEM,
        "Held Item Tooltips",
        "Nome, encantamentos e efeitos do item na mão, em cima da hotbar.",
        (0.5, 0.76),
        &[
            toggle("hide", "Esconder o texto do item", false),
            toggle("details", "Encantamentos e efeitos", true),
            range("max_lines", "Máximo de linhas", (1.0, 8.0, 1.0), 4.0),
            toggle("count", "Quantidade", true),
            toggle("durability", "Durabilidade", true),
            toggle("always", "Sempre na tela", false),
            range("seconds", "Tempo na tela (s)", (1.0, 10.0, 0.5), 2.5),
            NO_BACKGROUND,
            BACKGROUND_COLOR,
            toggle("text_shadow", "Sombra no texto", true),
            FONT,
        ],
    ),
    hud(
        MUSH_OVERLAY,
        "Mush Overlay",
        "Stats de quem está na sua partida no Mush, do modo que você está jogando (BedWars, Bed Fight, Sopa…): nível, clan, FKDR/KDR, vitórias e mais.",
        (0.0, 0.12),
        &[
            choice(
                "show",
                "Como abrir",
                &[
                    "Segurar a tecla",
                    "Apertar para abrir e fechar",
                    "Sempre visível",
                ],
                0,
            ),
            key("Tecla para abrir", KeyBind::single(crate::keys::KEY_TAB)),
            choice(
                "mode",
                "Modo de jogo",
                &[
                    "Automático (pelo placar)",
                    "BedWars",
                    "Bed Fight",
                    "Bed Rush",
                    "Soup Simulator",
                    "Sopa",
                    "Sumo",
                    "Boxing",
                    "Bridge",
                    "Fireball Fight",
                    "Pearl Fight",
                    "UHC",
                    "Combo",
                    "Gapple",
                    "No Debuff",
                    "Gladiator",
                    "Lava",
                ],
                0,
            ),
            choice(
                "sort",
                "Ordenar por",
                &[
                    "FKDR (BedWars) / KDR (duels)",
                    "Nível",
                    "Vitórias",
                    "Winstreak",
                ],
                0,
            ),
            toggle("heads", "Cabeça dos jogadores", true),
            toggle("team", "Time na partida (letra e cor)", true),
            toggle("danger", "Barra de perigo (pelo FKDR)", true),
            toggle("rivals", "Rivais: você contra ele (VS)", true),
            toggle("only_mush", "Só no Mush", true),
            toggle(
                "hide_tab",
                "Esconder o TAB do jogo (quando a tecla for o TAB)",
                true,
            ),
            range("max_rows", "Máximo de jogadores", (4.0, 24.0, 1.0), 16.0),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        MUSH_BEDWARS,
        "Mush BedWars",
        "No Mush: quando o diamante e a esmeralda sobem de nível, os minérios da forja e dos baús, as melhorias, a armadilha e uma seta em cima do seu time.",
        (0.005, 0.35),
        &[
            toggle("timers", "Tempo dos geradores", true),
            toggle("base", "Minérios na forja da base", true),
            toggle("chests", "Minérios nos baús que você abriu", true),
            toggle("upgrades", "Melhorias do time", true),
            toggle("trap", "Armadilha", true),
            toggle("arrows", "Seta em cima do seu time", true),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        HEIGHT_LIMIT,
        "Height Limit",
        "Sua altura Y e quantos blocos faltam até o limite do mapa.",
        (0.22, 0.24),
        &[
            toggle("show_y", "Mostrar o Y", true),
            toggle("warn", "Avisar perto do limite (cor)", true),
            range(
                "manual",
                "Limite na mão (0 = automático)",
                (0.0, 320.0, 1.0),
                0.0,
            ),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        FRAME_TIME,
        "Frame Time Monitor",
        "Tempo de cada quadro em gráfico: mostra a travadinha que o FPS esconde.",
        (0.22, 0.0),
        &[
            toggle("graph", "Mostrar gráfico", true),
            toggle("low", "Mostrar 1% low (piores momentos)", true),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        HIT_DELAY,
        "Hit Delay Display",
        "Tempo entre seus dois últimos golpes.",
        (0.005, 0.384),
        &[
            RESET_AFTER,
            choice(
                "format",
                FORMAT,
                &["312 ms", "ms: 312", "[312 ms]", "312"],
                0,
            ),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::CLOCK,
        "Clock",
        "A hora do seu PC na tela.",
        (0.78, 0.0),
        &[
            choice("format", FORMAT, &["24 horas", "12 horas"], 0),
            toggle("seconds", "Mostrar segundos", false),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::SERVER_ADDRESS,
        "Server Address",
        "O IP e a foto do servidor em que você está.",
        (0.78, 0.09),
        &[
            toggle("show_logo", "Mostrar ícone", true),
            toggle("hide_port", "Esconder a porta", true),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::PACK_DISPLAY,
        "Pack Display",
        "O nome da textura em uso.",
        (0.78, 0.18),
        &[
            range("rows", "Máximo de linhas", (1.0, 10.0, 1.0), 1.0),
            toggle("server_pack", "Mostrar o do servidor", false),
            BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    visual(
        crate::SCOREBOARD,
        "Scoreboard",
        "Placar do servidor arrastável, sem os números vermelhos, ou fora da tela.",
        &[
            toggle("hide_numbers", "Esconder números", true),
            toggle("hide", "Esconder o placar", false),
            toggle("shadow", "Sombra no texto", false),
            FONT,
            range("background", "Fundo (%)", (0.0, 200.0, 10.0), 100.0),
        ],
    ),
    visual(
        crate::BOSS_BAR,
        "BossBars",
        "Mova, mude o tamanho ou esconda a BossBar do servidor.",
        &[
            toggle("hide", "Esconder a BossBar do servidor", false),
            toggle("name", "Mostrar o nome", true),
            FONT,
        ],
    ),
    visual(
        crate::TITLES,
        "Títulos",
        "Diminua, mova ou esconda o texto grande que o servidor põe no meio da tela.",
        &[
            toggle("titles", "Mostrar os títulos", true),
            toggle("action_bar", "Mostrar o texto da hotbar", true),
            range("scale", "Tamanho (%)", (30.0, 150.0, 5.0), 100.0),
            range("opacity", "Opacidade (%)", (20.0, 100.0, 5.0), 100.0),
            range("offset", "Altura", (-40.0, 40.0, 1.0), 0.0),
            FONT,
        ],
    ),
    hud(
        MUSIC,
        "Música",
        "Mostra a música do Spotify na tela. Troque e pause pelas teclas ou pelos botões com o chat aberto.",
        (0.995, 0.93),
        &[
            toggle("show_cover", "Mostrar a capa", true),
            toggle("show_buttons", "Mostrar os botões", true),
            toggle("show_progress", "Mostrar o tempo", true),
            color("bar_color", "Cor da barra", 0x1ed0_8aff, false),
            toggle("hide_paused", "Esconder quando pausar", false),
            toggle(
                "other_players",
                "Outros tocadores (YouTube, Deezer...)",
                false,
            ),
            // As setas não fazem nada no Minecraft: servem de padrão sem brigar com outra tecla.
            key_for(
                "previous_key",
                "Tecla: voltar música",
                crate::keys::ARROW_LEFT,
            ),
            key_for("play_key", "Tecla: tocar ou pausar", crate::keys::ARROW_UP),
            key_for(
                "next_key",
                "Tecla: próxima música",
                crate::keys::ARROW_RIGHT,
            ),
            BACKGROUND,
            color("background_color", "Cor do fundo", 0x1214_18d9, true),
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::TOGGLE_SPRINT,
        "Toggle Sprint",
        "Corra sem segurar a tecla.",
        (0.005, 0.93),
        &[
            toggle("status", "Mostrar texto na HUD", true),
            NO_BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    hud(
        crate::TOGGLE_SNEAK,
        "Toggle Sneak",
        "Agachar sem segurar a tecla.",
        (0.005, 0.97),
        &[
            toggle("status", "Mostrar texto na HUD", true),
            NO_BACKGROUND,
            BACKGROUND_COLOR,
            TEXT_COLOR,
            TEXT_SHADOW,
            FONT,
        ],
    ),
    visual(
        crate::HURT_CAM,
        "No Hurt Cam",
        "Tira o tranco da câmera ao levar dano. A cor de dano continua.",
        &[],
    ),
    visual(
        crate::CUSTOM_CROSSHAIR,
        "Crosshair",
        "Mira personalizada, com tamanho, cor e contorno seus.",
        &[
            choice(
                "shape",
                "Estilo",
                &[
                    "Cruz",
                    "Cruz aberta",
                    "Ponto",
                    "Círculo",
                    "Círculo + ponto",
                    "Cruz + ponto",
                    "T",
                    "X",
                    "Quadrado",
                    "Seta",
                ],
                1,
            ),
            // As medidas do Java: a espessura e o quadradinho são em pixels da tela.
            range("size", "Tamanho", (1.0, 15.0, 1.0), 5.0),
            range("gap", "Espaço central", (0.0, 10.0, 1.0), 2.0),
            range("thickness", "Espessura", (1.0, 6.0, 1.0), 2.0),
            range("dot_size", "Tamanho do ponto", (1.0, 10.0, 1.0), 2.0),
            range("pixel", "Tamanho da mira desenhada", (1.0, 8.0, 1.0), 3.0),
            color("custom_color", "Cor", 0xffff_ffff, false),
            range("opacity", "Opacidade (%)", (10.0, 100.0, 5.0), 100.0),
            toggle("highlight", "Mudar de cor quando dá pra hitar", false),
            color(
                "highlight_color",
                "Cor quando dá pra hitar",
                0xff20_20ff,
                false,
            ),
            toggle("outline", "Contorno", true),
            color("outline_color", "Cor do contorno", 0x0000_00ff, false),
        ],
    ),
    visual(
        crate::ZOOM,
        "Zoom",
        "Aproxima a visão enquanto a tecla é segurada; a rodinha aumenta e diminui.",
        &[
            key("Tecla de zoom", KeyBind::single(crate::keys::KEY_C)),
            range("fov_percent", "Visão no zoom", (10.0, 75.0, 5.0), 25.0),
            toggle("scroll", "Rodinha ajusta o zoom", true),
            toggle("smooth", "Transição suave", true),
            toggle("hide_hand", "Esconder a mão", false),
        ],
    ),
    visual(
        crate::FOV_CHANGER,
        "FOV",
        "Campo de visão até 140°, além do limite de 110 do jogo.",
        &[
            range("fov", "Campo de visão", (30.0, 140.0, 1.0), 120.0),
            toggle("fixed", "Não mudar ao correr ou com velocidade", true),
        ],
    ),
    visual(
        crate::FREELOOK,
        "Perspective",
        "Câmera livre em 3ª pessoa sem virar o jogador.",
        &[
            key(
                "Tecla ou botão do mouse",
                KeyBind::single(crate::keys::LEFT_ALT),
            ),
            choice(
                "mode",
                "Modo",
                &["Segurar", "Alternar", "Só olhar para trás"],
                0,
            ),
            toggle("third_person", "Câmera em 3ª pessoa", true),
        ],
    ),
    visual(
        crate::FULLBRIGHT,
        "Fullbright",
        "Enxergue no escuro, inclusive em cavernas e lugares fechados.",
        &[
            range("level", "Intensidade (x)", (2.0, 15.0, 0.5), 10.0),
            toggle("no_corner_shadows", "Sem sombras nos cantos", true),
            key("Tecla de atalho", KeyBind::NONE),
        ],
    ),
    visual(
        TIME_CHANGER,
        "Time Changer",
        "Fixa a hora do dia só para você.",
        &[range(
            "time",
            "Hora (ticks)",
            (0.0, 24_000.0, 250.0),
            6000.0,
        )],
    ),
    visual(
        WEATHER_CHANGER,
        "Weather Changer",
        "Força o clima só para você.",
        &[choice(
            "weather",
            "Clima",
            &["Limpo", "Chuva", "Tempestade"],
            0,
        )],
    ),
    visual(
        crate::CUSTOM_SKY,
        "Custom Sky",
        "Mostra o céu que vem na sua textura, sem precisar do OptiFine.",
        &[
            choice(
                "sky",
                "Céu",
                &["Nebulosa", "Pôr do sol", "Limpo", "Da textura"],
                3,
            ),
            range("brightness", "Brilho (%)", (10.0, 150.0, 5.0), 100.0),
            range("speed", "Velocidade do giro (%)", (0.0, 300.0, 10.0), 100.0),
            toggle("sun", "Mostrar o sol", true),
            toggle("moon", "Mostrar a lua", true),
            toggle("stars", "Mostrar as estrelas", true),
        ],
    ),
    visual(
        crate::PARTICLE_CHANGER,
        "Particle Customizer",
        "Partículas extras ao acertar.",
        &[
            range("crit_multiplier", "Críticas (vezes)", (1.0, 5.0, 1.0), 2.0),
            range(
                "sharpness_multiplier",
                "Encantamento (vezes)",
                (1.0, 5.0, 1.0),
                2.0,
            ),
            toggle("always_show", "Sempre críticas", true),
            range("size", "Tamanho (%)", (50.0, 200.0, 10.0), 100.0),
        ],
    ),
    visual(
        crate::BLOCK_OUTLINE,
        "Block Overlay",
        "Bloco mirado com contorno e preenchimento de cor e opacidade próprias.",
        &[
            color("color", "Cor do contorno", 0xffff_ffcc, true),
            range("thickness", "Espessura", (1.0, 5.0, 0.5), 2.0),
            toggle("fill", "Preenchimento", false),
            color("fill_color", "Cor do preenchimento", 0xffff_ff40, true),
        ],
    ),
    visual(
        crate::HIT_COLOUR,
        "Hit Color",
        "Cor do flash de dano nas entidades.",
        &[
            color("color", "Cor", 0xb04c_ffff, false),
            range("strength", "Intensidade (%)", PERCENT, 40.0),
            choice(
                "target",
                "Onde pinta",
                &[
                    "Padrão do jogo",
                    "Personagem e armadura",
                    "Só o personagem",
                    "Só a armadura",
                ],
                0,
            ),
        ],
    ),
    visual(
        crate::NAMETAG,
        "Nametags",
        "Seu nome em terceira pessoa, a cor do fundo e a sombra dos nomes.",
        &[
            toggle("own", "Mostrar o meu nome (F5)", true),
            color("background", "Cor do fundo do nome", 0x0000_0040, true),
            toggle("shadow", "Sombra no texto", false),
            FONT,
        ],
    ),
    visual(
        crate::TNT_COUNTDOWN,
        "TNT Timer",
        "Mostra em cima de cada TNT acesa quanto falta para ela explodir.",
        &[],
    ),
    visual(
        crate::WAYPOINTS,
        "Waypoints",
        "Marca pontos no mundo e mostra feixe, nome e distância. Salvos por servidor e mundo.",
        &[
            key(
                "Tecla: lista de pontos",
                KeyBind::single(crate::keys::KEY_B),
            ),
            toggle("beacon", "Feixe de luz", true),
            toggle("distance", "Mostrar distância", true),
            range(
                "max_distance",
                "Distância máxima",
                (0.0, 10_000.0, 100.0),
                1000.0,
            ),
        ],
    ),
    visual(
        crate::HITBOX,
        "Hitbox",
        "Mostra a caixa de colisão dos jogadores e entidades na cor que você escolhe.",
        &[
            color("players", "Jogadores", 0xffff_ffff, false),
            toggle("players_only", "Só jogadores", true),
            color("mobs", "Mobs", 0xffff_ffff, false),
            color("other", "Itens e flechas", 0xffff_ffff, false),
        ],
    ),
    visual(
        crate::VIEW_MODEL,
        "Item Scale",
        "Aumenta, diminui ou move o item na mão.",
        &[
            range("size", "Tamanho (%)", (40.0, 160.0, 5.0), 100.0),
            range("x", "Esquerda e direita", (-60.0, 60.0, 2.0), 0.0),
            range("y", "Baixo e cima", (-60.0, 60.0, 2.0), 0.0),
            range("z", "Longe e perto", (-60.0, 60.0, 2.0), 0.0),
        ],
    ),
    visual(
        crate::ITEM_PHYSICS,
        "Item Physics",
        "O item jogado deita no chão em vez de ficar flutuando e rodando em pé.",
        &[],
    ),
    visual(
        crate::NICK_HIDER,
        "Nick Hider",
        "Seu nome aparece com outro nick só pra você. Aceita cores com &.",
        &[toggle("skin", "Esconder a skin também", false)],
    ),
    visual(
        crate::TAB_LIST,
        "TAB",
        "Lista de jogadores (TAB): foto, ping, tamanho e fundo.",
        &[
            toggle("slide", "Descer animado", false),
            toggle("heads", "Foto dos jogadores", true),
            toggle("ping_numbers", "Ping em números", false),
            toggle("header", "Mostrar o texto de cima", true),
            toggle("footer", "Mostrar o texto de baixo", true),
            range("scale", "Tamanho (%)", (50.0, 150.0, 5.0), 100.0),
            range("background", "Fundo (%)", (0.0, 200.0, 10.0), 100.0),
            FONT,
        ],
    ),
    visual(
        CENTERED_INVENTORY,
        "Centered Inventory",
        "O inventário fica no centro mesmo com efeitos de poção.",
        &[],
    ),
    visual(
        crate::LOW_FIRE,
        "Overlay",
        "Diminui o fogo na tela e esconde o que atrapalha a visão. Só na sua tela.",
        &[
            range("lower", "Abaixar o fogo (%)", PERCENT, 60.0),
            range(
                "opacity",
                "Opacidade do fogo (%)",
                (20.0, 100.0, 5.0),
                100.0,
            ),
            range("pumpkin", "Opacidade da abóbora (%)", PERCENT, 100.0),
            toggle("hide_water", "Sem o azul debaixo d'água", false),
            toggle("item_glint", "Brilho dos itens encantados", true),
            toggle("armor_glint", "Brilho da armadura encantada", true),
            toggle("custom_xp", "Mudar a cor do nível de XP", false),
            color("xp_color", "Cor do nível de XP", 0x7fd4_ffff, false),
            toggle("hide_shadows", "Esconder sombras no chão", false),
            toggle("hide_ground_arrows", "Esconder flechas no chão", false),
            toggle("hide_stuck_arrows", "Esconder flechas no corpo", false),
            toggle("hide_dead", "Quem morre some na hora", false),
            toggle("hide_foliage", "Esconder grama alta e flores", false),
            toggle("hide_skulls", "Esconder cabeças colocadas", false),
            toggle("hide_spawner_mobs", "Esconder o mob do spawner", false),
            toggle("hide_helmet", "Esconder capacete", false),
            toggle("hide_chestplate", "Esconder peitoral", false),
            toggle("hide_leggings", "Esconder calça", false),
            toggle("hide_boots", "Esconder bota", false),
            toggle("armor_only_me", "Esconder armadura só em mim", true),
        ],
    ),
    visual(
        crate::GLINT_COLOR,
        "Glint Color",
        "Cor, força e velocidade do brilho dos itens encantados.",
        &[
            color("color", "Cor", crate::glint::DEFAULT_COLOR, false),
            range(
                "strength",
                "Intensidade (%)",
                (20.0, 200.0, 10.0),
                crate::glint::DEFAULT_STRENGTH,
            ),
            range(
                "speed",
                "Velocidade (%)",
                (0.0, crate::glint::MAX_SPEED, 10.0),
                crate::glint::DEFAULT_SPEED,
            ),
        ],
    ),
    visual(
        crate::LOW_HEALTH,
        "Vignette",
        "Escurece as bordas da tela, na cor que quiser, e fica vermelho com pouca vida.",
        &[
            range("edge", "Intensidade", (0.0, 100.0, 5.0), 55.0),
            range("size", "Tamanho", PERCENT, 50.0),
            color("edge_color", "Cor", 0x0000_00ff, false),
            toggle("low_health", "Vermelho com pouca vida", true),
            range(
                "hearts",
                "Pouca vida abaixo de (corações)",
                (1.0, 10.0, 0.5),
                4.0,
            ),
            range(
                "strength",
                "Força do vermelho (%)",
                (10.0, 100.0, 5.0),
                55.0,
            ),
            toggle("pulse", "Pulsar", true),
        ],
    ),
    visual(
        crate::OLD_ANIMATIONS,
        "1.7 Animations",
        "Animações clássicas do 1.7: blockhit, bater usando item, defesa em 3ª pessoa e armadura vermelha.",
        &[
            toggle("block_hit", "Blockhit", true),
            toggle("use_swing", "Balançar ao comer, beber e no arco", true),
            toggle("block_mining", "Bater em blocos usando item", true),
            toggle(
                "place_while_hitting",
                "Colocar bloco enquanto bate ou quebra",
                true,
            ),
            toggle("armour_tint", "Armadura vermelha ao levar dano", true),
            toggle("third_person_item", "Defesa em 3ª pessoa", true),
            toggle("sneak", "Agachar suave", true),
        ],
    ),
    visual(
        crate::MOTION_BLUR,
        "Motion Blur",
        "Rastro suave ao mover a câmera. A HUD fica nítida.",
        &[range(
            "strength",
            "Intensidade",
            (
                crate::motion_blur::MIN_STRENGTH,
                crate::motion_blur::MAX_STRENGTH,
                1.0,
            ),
            crate::motion_blur::DEFAULT_STRENGTH,
        )],
    ),
    visual(
        crate::CHAT,
        "Chat Tweaks",
        "Horário, mensagens repetidas empilhadas, mais histórico e chat sem fundo.",
        &[
            toggle("timestamps", "Mostrar horário", true),
            toggle("stack", "Empilhar repetidas", true),
            toggle("smooth", "Mensagens deslizam", false),
            range("background", "Fundo (%)", (0.0, 200.0, 10.0), 100.0),
            range(
                "history",
                "Linhas guardadas",
                (100.0, 1000.0, 100.0),
                1000.0,
            ),
            FONT,
        ],
    ),
    visual(
        SOUND_FILTER,
        "Sound Filter",
        "Silencia chuva, trovões, explosões e outros sons.",
        &[
            toggle("rain", "Chuva", true),
            toggle("thunder", "Trovões", true),
            toggle("explosions", "Explosões", false),
            toggle("fireworks", "Fogos de artifício", false),
            toggle("portals", "Portais", true),
            toggle("villagers", "Aldeões", false),
        ],
    ),
    visual(
        KILL_EFFECTS,
        "Kill Effects",
        "Um efeito onde o seu alvo caiu quando você abate alguém. Só você vê.",
        &[
            choice(
                "effect",
                "Efeito",
                &["Raio", "Fogos", "Explosão", "Chamas", "Sangue", "Aleatório"],
                0,
            ),
            toggle("finals_only", "Só no abate final", false),
            toggle("sound", "Som", true),
            toggle("mobs", "Também em animais e monstros", false),
        ],
    ),
    visual(
        EMOTES,
        "Emotes",
        "Aperte a tecla para abrir a roda de emotes e escolha um. Os emotes da roda você equipa em Cosméticos. Andar, pular ou bater para o emote.",
        &[key("Tecla da roda", KeyBind::single(crate::keys::KEY_B))],
    ),
    visual(
        CAPE_PHYSICS,
        "Cape Physics",
        "A capa vira um pano de verdade: dobra, fica para trás quando você corre, abre quando cai e ondula com o vento. Funciona com qualquer capa.",
        &[
            range("sway", "Força do balanço (%)", (50.0, 160.0, 10.0), 100.0),
            range("wind", "Vento (%)", PERCENT, 35.0),
            toggle("others", "Nos outros jogadores também", true),
            range(
                "distance",
                "Distância máxima (blocos)",
                (8.0, 64.0, 4.0),
                32.0,
            ),
        ],
    ),
    visual(
        SKIN_3D,
        "Skin 3D",
        "Dá volume à segunda camada da skin: cabelo, casaco, mangas e calça ficam em relevo.",
        &[
            range("thickness", "Espessura", (0.5, 2.0, 0.1), 1.0),
            toggle("others", "Nos outros jogadores também", true),
        ],
    ),
    visual(
        COLOR_SATURATION,
        "Color Saturation",
        "Cores do jogo mais vivas ou mais apagadas.",
        &[range("amount", "Saturação (%)", (0.0, 200.0, 5.0), 130.0)],
    ),
    visual(
        STRETCHED,
        "Tela Esticada",
        "Estica o jogo na horizontal como o esticado do PC. Jogadores ficam mais largos.",
        &[choice(
            "ratio",
            "Proporção",
            &["4:3", "5:4", "3:2", "16:10"],
            0,
        )],
    ),
    visual(
        MINIMAL_BOBBING,
        "Minimal View Bobbing",
        "Ao andar e correr só a mão balança, a câmera fica parada.",
        &[
            choice(
                "mode",
                "O que balança",
                &["Só a mão", "Menos", "Personalizado"],
                0,
            ),
            range("camera", "Balanço da câmera (%)", PERCENT, 20.0),
            range("hand", "Balanço da mão (%)", PERCENT, 100.0),
        ],
    ),
    visual(
        GUI_SCALE,
        "GUI Scale",
        "Uma escala para o HUD e outra para os menus e o inventário.",
        &[
            choice("hud", "Escala do HUD", SCALES, 1),
            choice("menus", "Escala dos menus e inventário", SCALES, 0),
        ],
    ),
    visual(
        BORDERLESS,
        "Borderless Fullscreen",
        "O F11 deixa o jogo numa janela sem bordas do tamanho do monitor. Alt+Tab fica instantâneo.",
        &[],
    ),
    visual(
        NO_HIT_DELAY,
        "No Hit Delay Fix",
        "Tira a trava de meio segundo depois de um clique no ar, como no 1.7.",
        &[],
    ),
    visual(
        CHAT_HOTKEYS,
        "Teclas de mensagem",
        "Uma tecla manda a mensagem ou o comando que você escolher no chat.",
        &[
            free_key("key_1", "Tecla 1"),
            free_key("key_2", "Tecla 2"),
            free_key("key_3", "Tecla 3"),
            free_key("key_4", "Tecla 4"),
            free_key("key_5", "Tecla 5"),
            free_key("key_6", "Tecla 6"),
        ],
    ),
    visual(
        SCREENSHOTS,
        "Botões na print",
        "Ao tirar uma print (F2), o chat mostra botões para copiar, enviar e abrir.",
        &[],
    ),
    visual(
        REPLAY,
        "Replay",
        "Grava as suas partidas sozinho para você assistir depois, com câmera livre.",
        &[
            choice("record", "Gravar", &["Só partidas", "Tudo"], 0),
            range("max", "Quantos replays guardar", (5.0, 100.0, 5.0), 20.0),
            toggle("notify", "Avisar quando um replay for salvo", true),
            free_key("mark_key", "Tecla para marcar um momento"),
            key_for(
                "controls_key",
                "Tecla para esconder ou mostrar os controles",
                crate::keys::KEY_F,
            ),
        ],
    ),
    visual(
        NO_SCROLL,
        "No Scroll",
        "A rodinha do mouse não troca o item da hotbar no jogo.",
        &[],
    ),
];
