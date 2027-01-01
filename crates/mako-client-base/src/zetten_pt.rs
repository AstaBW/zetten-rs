//! Os textos das telas do jogo em português. O motor os escreve em inglês, direto no código.

use std::borrow::Cow;

/// Em ordem alfabética do inglês, para a busca binária.
const WORDS: &[(&str, &str)] = &[
    (
        "(Language translations may not be 100% accurate)",
        "(As traduções podem não estar 100% certas)",
    ),
    (
        "(Place resource pack files here)",
        "(Coloque os pacotes aqui)",
    ),
    ("*yawn*", "*bocejo*"),
    ("3D Anaglyph", "Anáglifo 3D"),
    (
        "A profile with this name already exists.",
        "Já existe um perfil com esse nome.",
    ),
    ("Accent color", "Cor de destaque"),
    ("Achievements", "Conquistas"),
    ("Add Account", "Adicionar conta"),
    ("Add Server", "Adicionar servidor"),
    ("Add account", "Adicionar conta"),
    ("Add server", "Adicionar servidor"),
    ("Alignment guides", "Linhas de alinhamento"),
    ("All", "Todas"),
    ("Allow Cheats", "Permitir trapaças"),
    ("Alternate Blocks", "Blocos variados"),
    ("Ambient/Environment", "Ambiente"),
    ("Animated textures", "Texturas animadas"),
    (
        "Are you sure you want to delete this world?",
        "Quer mesmo excluir este mundo?",
    ),
    (
        "Are you sure you want to remove this server?",
        "Quer mesmo remover este servidor?",
    ),
    ("Ask before links", "Avisar antes do link"),
    (
        "Asking ZETTEN Launcher for your accounts...",
        "Pedindo suas contas ao ZETTEN Launcher...",
    ),
    ("Attack/Destroy", "Atacar / quebrar"),
    ("Auto", "Automático"),
    ("Available Resource Packs", "Pacotes disponíveis"),
    ("Back", "Voltar"),
    ("Back to Game", "Voltar ao jogo"),
    ("Back to Server List", "Voltar para os servidores"),
    ("Back to server list", "Voltar para os servidores"),
    ("Balanced", "Equilibrado"),
    ("Blocks", "Blocos"),
    ("Blur behind menus", "Desfoque atrás dos menus"),
    (
        "Blur the game while a menu is open",
        "Desfoca o jogo com um menu aberto",
    ),
    (
        "Blurred picture, or the title panorama",
        "Panorama ou escuro",
    ),
    ("Bonus Chest", "Baú bônus"),
    ("Borderless", "Sem borda"),
    ("Bright", "Claro"),
    ("Brightness", "Brilho"),
    ("Broadcast Settings...", "Transmissão..."),
    ("CPU threads that build chunks", "Quem monta os chunks"),
    (
        "Can't connect to server.",
        "Não deu para conectar ao servidor.",
    ),
    ("Can't resolve hostname", "Endereço não encontrado"),
    ("Cancel", "Cancelar"),
    ("Cannot be opened", "Não pode ser aberto"),
    ("Cape", "Capa"),
    ("Chat", "Chat"),
    ("Chat Settings...", "Chat..."),
    ("Chat colors", "Cores do chat"),
    ("Chat height in game", "Durante o jogo"),
    ("Chat height while typing", "Enquanto você escreve"),
    ("Chat opacity", "Opacidade do chat"),
    ("Chat scale", "Tamanho do chat"),
    ("Chat width", "Largura do chat"),
    (
        "Checking your Minecraft license...",
        "Conferindo sua conta do Minecraft...",
    ),
    ("Chunk Builder Threads", "Núcleos para os chunks"),
    ("Chunk builder threads", "Núcleos para os chunks"),
    ("Chunks drawn around you", "Chunks em volta de você"),
    ("Clouds", "Nuvens"),
    (
        "Color of switches and highlights",
        "Cor das chaves e destaques",
    ),
    ("Colors", "Cores"),
    ("Commands Only", "Só comandos"),
    (
        "Commands like /gamemode, /xp",
        "Comandos como /gamemode e /xp",
    ),
    ("Confirm before a link opens", "Confirma antes de abrir"),
    ("Connecting to the server", "Conectando ao servidor"),
    ("Connection Lost", "Conexão perdida"),
    ("Controls", "Controles"),
    ("Controls...", "Controles..."),
    ("Copy Seed", "Copiar semente"),
    ("Create New World", "Criar novo mundo"),
    ("Creative", "Criativo"),
    ("Creative Mode", "Criativo"),
    ("Creative Mode Tools", "Modo criativo"),
    ("Custom", "Personalizado"),
    ("Customize", "Personalizar"),
    ("Dark spots under mobs and players", "Embaixo dos jogadores"),
    ("Decreased", "Menos"),
    ("Default", "Padrão"),
    ("Delete", "Excluir"),
    ("Difficulty", "Dificuldade"),
    ("Direct Connect", "Conexão direta"),
    ("Disabled", "Desligado"),
    ("Disconnect", "Desconectar"),
    ("Done", "Concluído"),
    ("Download Resource Packs", "Baixar pacotes de textura"),
    ("Drop Item", "Largar item"),
    ("Easy", "Fácil"),
    ("Edit", "Editar"),
    ("Edit Server Info", "Editar servidor"),
    ("Edit World", "Editar mundo"),
    ("Enabled", "Ligado"),
    (
        "Enter an address with Direct Connect or Add Server.",
        "Use Conexão direta ou Adicionar servidor.",
    ),
    ("Entity Distance", "Distância dos jogadores"),
    ("Entity Shadows", "Sombras"),
    ("Entity distance", "Distância dos jogadores"),
    ("Entity shadows", "Sombras"),
    ("Every HUD mod back to its place", "Tudo volta para o lugar"),
    ("Exact Chunks", "Chunks completos"),
    ("Exact distance", "Chunks completos"),
    ("Exclusive", "Exclusiva"),
    ("FOV", "Campo de visão"),
    (
        "Failed to connect to the server",
        "Não deu para conectar ao servidor",
    ),
    ("Fancy", "Bonito"),
    ("Fancy, fast or off", "Bonitas, rápidas ou nada"),
    ("Far Detail", "Detalhe distante"),
    ("Far Terrain", "Terreno distante"),
    ("Far detail", "Detalhe distante"),
    ("Far distance", "Terreno distante"),
    ("Far terrain", "Terreno distante"),
    ("Fast", "Rápido"),
    ("Fast or fancy leaves and grass", "Folhas e grama"),
    (
        "Finish sign-in in your browser...",
        "Termine o login no navegador...",
    ),
    ("Focused Height", "Altura aberto"),
    ("Force Unicode Font", "Fonte Unicode"),
    (
        "Frame limit when VSync is off",
        "Vale com o VSync desligado",
    ),
    ("Friendly Creatures", "Criaturas amigáveis"),
    (
        "Full-detail chunks with far terrain",
        "Chunks com todo detalhe",
    ),
    ("Fullscreen", "Tela cheia"),
    ("Fullscreen Mode", "Modo da tela cheia"),
    ("GUI Scale", "Tamanho da interface"),
    ("Game Menu", "Menu do jogo"),
    ("Game Mode", "Modo de jogo"),
    ("Game menu", "Menu do jogo"),
    ("Gameplay", "Jogo"),
    ("Generate Structures", "Gerar estruturas"),
    ("Graphics", "Gráficos"),
    ("HYPERSPEED!!!", "HIPERVELOCIDADE!!!"),
    ("Hard", "Difícil"),
    ("Hat", "Chapéu"),
    ("Height", "Altura"),
    ("Height while closed", "Altura fechado"),
    ("Height while open", "Altura aberto"),
    ("Hidden", "Escondido"),
    ("High", "Alto"),
    (
        "Highlight Players (Spectators)",
        "Destacar jogadores (espectador)",
    ),
    ("Hostile Creatures", "Criaturas hostis"),
    ("How far mobs and items are drawn", "Bichos e itens"),
    ("How many particles are drawn", "Quantas aparecem"),
    ("Hue", "Cor"),
    ("Inactivity FPS", "FPS com a janela atrás"),
    (
        "Invalid code: Classic Flat will be used",
        "Código inválido: será usado o plano clássico",
    ),
    ("Inventory", "Inventário"),
    ("Invert Mouse", "Inverter mouse"),
    ("Jacket", "Jaqueta"),
    ("Join Server", "Entrar"),
    ("Jukebox/Noteblocks", "Jukebox e notas"),
    ("Jump", "Pular"),
    ("LAN World", "Mundo na rede"),
    ("Language...", "Idioma..."),
    ("Large", "Grande"),
    ("Layer Material", "Material da camada"),
    (
        "Leave blank for a random seed",
        "Deixe vazio para uma semente aleatória",
    ),
    ("Left Pants Leg", "Perna esquerda"),
    ("Left Sleeve", "Manga esquerda"),
    (
        "Lines while you drag a HUD mod",
        "Linhas ao arrastar um mod",
    ),
    (
        "Links in chat can be clicked",
        "Links do chat abrem no clique",
    ),
    ("List Players", "Lista de jogadores"),
    ("Low", "Baixo"),
    ("Low Latency Mode", "Baixa latência"),
    ("Low latency mode", "Baixa latência"),
    (
        "Low-detail land past the chunks",
        "Terreno simples ao longe",
    ),
    ("Low-end", "FPS máximo"),
    ("Master Volume", "Volume geral"),
    ("Match the screen refresh rate", "Acompanha a tela"),
    ("Max FPS", "Mais FPS"),
    ("Max Framerate", "Limite de FPS"),
    ("Max framerate", "Limite de FPS"),
    ("Maximum", "Máximo"),
    ("Minimal", "Mínimo"),
    ("Minimum", "Mínimo"),
    ("Mipmap Levels", "Níveis de mipmap"),
    ("Mipmap levels", "Níveis de mipmap"),
    ("Miscellaneous", "Outros"),
    ("Moody", "Escuro"),
    ("More World Options...", "Mais opções do mundo..."),
    ("Movement", "Movimento"),
    ("Multiplayer", "Multijogador"),
    ("Music", "Música"),
    ("Music & Sound Options", "Música e sons"),
    ("Music & Sounds...", "Música e sons..."),
    ("Next", "Próxima"),
    (
        "No worlds yet. Create one to start playing.",
        "Nenhum mundo ainda. Crie um para jogar.",
    ),
    ("None", "Nenhuma"),
    ("Normal", "Normal"),
    ("OFF", "Desligado"),
    ("OK", "OK"),
    ("ON", "Ligado"),
    ("Off", "Desligado"),
    ("On", "Ligado"),
    ("Opacity", "Opacidade"),
    ("Open Chat", "Abrir chat"),
    ("Open Command", "Abrir comando"),
    ("Open resource pack folder", "Abrir pasta de pacotes"),
    (
        "Open this page on any device:",
        "Abra esta página em qualquer aparelho:",
    ),
    ("Open to LAN", "Abrir na rede"),
    ("Options", "Opções"),
    ("Options...", "Opções..."),
    ("Particles", "Partículas"),
    ("Pause/Unpause Stream", "Pausar transmissão"),
    ("Peaceful", "Pacífico"),
    ("Pick Block", "Pegar bloco"),
    ("Pinging...", "Medindo o ping..."),
    ("Play Multiplayer", "Multijogador"),
    ("Play Selected World", "Jogar neste mundo"),
    ("Players", "Jogadores"),
    (
        "Portals and more. Water, lava, fire always move",
        "Portais e outras",
    ),
    ("Preset", "Modelo"),
    ("Preset code", "Código do mundo"),
    ("Prev", "Anterior"),
    ("Previous", "Anterior"),
    ("Prompt", "Perguntar"),
    ("Prompt on Links", "Avisar nos links"),
    ("Push To Talk/Mute", "Falar / silenciar"),
    ("Quake Pro", "Quake Pro"),
    ("Quality", "Beleza"),
    (
        "RSHIFT is reserved for ZETTEN",
        "O SHIFT direito é do menu do ZETTEN",
    ),
    ("Re-Create", "Recriar"),
    ("Reconnect", "Reconectar"),
    ("Record Performance", "Gravar desempenho"),
    ("Reduced Debug Info", "F3 reduzido"),
    ("Reduced debug info", "F3 reduzido"),
    ("Refresh", "Atualizar"),
    ("Remove", "Remover"),
    ("Render Distance", "Distância"),
    ("Render Scale", "Escala da imagem"),
    ("Render distance", "Distância"),
    ("Reset", "Restaurar"),
    ("Reset HUD layout", "Restaurar o HUD"),
    ("Reset Keys", "Restaurar teclas"),
    ("Resource Packs...", "Pacotes de textura..."),
    ("Respawn", "Renascer"),
    ("Right Pants Leg", "Perna direita"),
    ("Right Sleeve", "Manga direita"),
    ("Saturation", "Força"),
    ("Save", "Salvar"),
    ("Save and Quit to Title", "Salvar e sair"),
    ("Scale", "Tamanho"),
    (
        "Scanning for games on your local network",
        "Procurando jogos na sua rede",
    ),
    ("Search", "Buscar"),
    (
        "Search for resources, crafting, gain",
        "Procure recursos, crie itens, ganhe",
    ),
    ("Seed", "Semente"),
    ("Seed for the World Generator", "Semente do mundo"),
    ("Select Resource Packs", "Escolher pacotes"),
    ("Select World", "Escolher mundo"),
    ("Selected Resource Packs", "Pacotes em uso"),
    ("Sensitivity", "Sensibilidade"),
    ("Server Address", "Endereço do servidor"),
    ("Server Name", "Nome do servidor"),
    ("Server Resource Packs", "Pacotes do servidor"),
    (
        "Shape detail of the far terrain",
        "Forma do terreno distante",
    ),
    ("Shorter F3 screen", "Menos coisas no F3"),
    ("Show Stream Commercials", "Mostrar comerciais"),
    ("Show clicks sooner", "O clique aparece antes"),
    ("Show colored chat text", "Texto colorido no chat"),
    ("Show own nametag", "Mostrar o seu nome"),
    ("Shown", "Mostrar"),
    ("Size of the chat text", "Tamanho da letra"),
    ("Skin Customization", "Partes da skin"),
    ("Skin Customization...", "Partes da skin..."),
    ("Slow the game when out of focus", "Descansa fora da janela"),
    ("Small", "Pequeno"),
    ("Smooth Lighting", "Luz suave"),
    ("Smooth lighting", "Luz suave"),
    ("Smoother far textures", "Texturas longe mais lisas"),
    (
        "Snap to the screen and other mods",
        "Gruda na tela e nos outros mods",
    ),
    ("Snap while dragging", "Encaixar ao arrastar"),
    ("Sneak", "Agachar"),
    ("Snooper Settings...", "Dados de uso..."),
    ("Soft light between blocks", "Luz macia entre os blocos"),
    ("Sprint", "Correr"),
    ("Start/Stop Stream", "Começar / parar transmissão"),
    (
        "Starting Microsoft sign-in...",
        "Abrindo o login da Microsoft...",
    ),
    ("Statistics", "Estatísticas"),
    ("Strafe Left", "Andar para a esquerda"),
    ("Strafe Right", "Andar para a direita"),
    ("Streaming", "Transmissão"),
    ("Super Secret Settings...", "Opções super secretas..."),
    ("Superflat", "Plano"),
    ("Superflat Customization", "Mundo plano"),
    ("Survival", "Sobrevivência"),
    ("Survival Mode", "Sobrevivência"),
    ("Switch Account", "Trocar de conta"),
    (
        "Switch to another account to remove this one.",
        "Troque de conta para remover esta.",
    ),
    ("Switch to another account?", "Trocar de conta?"),
    ("Take Screenshot", "Tirar print"),
    ("Text and background strength", "Força do texto e do fundo"),
    (
        "The clipboard holds no ZETTEN profile code.",
        "Não há um código de perfil copiado.",
    ),
    (
        "The default look of Minecraft",
        "O visual padrão do Minecraft",
    ),
    (
        "The last profile cannot be deleted.",
        "O último perfil não pode ser excluído.",
    ),
    ("Then enter this code:", "Depois digite este código:"),
    (
        "This disconnects you from the server.",
        "Isto tira você do servidor.",
    ),
    ("This profile does not exist.", "Esse perfil não existe."),
    (
        "This saves the world and leaves it.",
        "Isto salva o mundo e sai dele.",
    ),
    ("Title Screen", "Menu inicial"),
    ("Title screen", "Menu inicial"),
    ("Toggle Cinematic Camera", "Câmera suave"),
    ("Toggle Fullscreen", "Tela cheia (tecla)"),
    ("Toggle Perspective", "Mudar a câmera"),
    ("Touchscreen Mode", "Modo de toque"),
    ("Type a name first.", "Escreva um nome primeiro."),
    ("Unfocused Height", "Altura fechado"),
    ("Unlimited", "Ilimitado"),
    (
        "Unlimited resources, free flying and",
        "Recursos infinitos, voo livre e",
    ),
    ("Use Item/Place Block", "Usar item / pôr bloco"),
    (
        "Use Re-Create to start again from a new seed",
        "Use Recriar para começar com outra semente",
    ),
    ("Use VBOs", "Usar VBOs"),
    ("Use VSync", "VSync"),
    ("Use a code instead", "Usar um código"),
    ("Use at most 20 characters.", "Use no máximo 20 letras."),
    (
        "Use letters, digits, spaces, - and _ only.",
        "Use só letras, números, espaço, - e _.",
    ),
    ("VSync", "VSync"),
    ("Video Settings", "Vídeo"),
    ("Video Settings...", "Vídeo..."),
    ("View Bobbing", "Balanço da câmera"),
    ("Villages, dungeons etc", "Vilas, masmorras e mais"),
    ("Waiting for spawn", "Esperando o mundo"),
    ("Walk Backwards", "Andar para trás"),
    ("Walk Forwards", "Andar para a frente"),
    ("Wallpaper", "Fundo do menu inicial"),
    ("Weather", "Clima"),
    ("Web Links", "Links"),
    ("Web links", "Links"),
    ("Which messages are shown", "Quais mensagens aparecem"),
    ("Width", "Largura"),
    ("Width of the chat box", "Largura da caixa"),
    ("Will be saved in", "Será salvo em"),
    ("World Name", "Nome do mundo"),
    ("World Type", "Tipo de mundo"),
    (
        "You can have at most 16 profiles.",
        "O limite é de 16 perfis.",
    ),
    (
        "You will need to sign in again to use it.",
        "Vai ser preciso entrar de novo para usar.",
    ),
    (
        "Your name above you in third person",
        "Em cima de você na 3ª pessoa",
    ),
    (
        "ZETTEN Launcher opened the Microsoft page.",
        "O ZETTEN Launcher abriu a página da Microsoft.",
    ),
    ("copied", "copiada"),
    ("destroy blocks instantly", "blocos quebrados na hora"),
    ("levels, health and hunger", "níveis, vida e fome"),
    (
        "will be lost forever! (A long time!)",
        "será perdido para sempre!",
    ),
];

fn word(text: &str) -> Option<&'static str> {
    WORDS
        .binary_search_by(|(english, _)| (*english).cmp(text))
        .ok()
        .map(|i| WORDS[i].1)
}

/// O texto em português, se ele está na tabela.
pub fn known(text: &str) -> Option<&'static str> {
    word(text)
}

/// O texto em português. Um botão "Nome: valor" troca as duas partes; o que não está na tabela fica igual.
pub fn pt(text: &str) -> Cow<'_, str> {
    if !crate::zetten_ui::ON {
        return Cow::Borrowed(text);
    }
    if let Some(found) = word(text) {
        return Cow::Borrowed(found);
    }
    let Some((name, value)) = text.split_once(": ") else {
        return Cow::Borrowed(text);
    };
    let Some(name) = word(name) else {
        return Cow::Borrowed(text);
    };
    let value = word(value).map_or_else(|| value.replace(" blocks", " blocos"), str::to_string);
    Cow::Owned(format!("{name}: {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_words_are_sorted_for_the_search() {
        for pair in WORDS.windows(2) {
            assert!(pair[0].0 < pair[1].0, "{} e {}", pair[0].0, pair[1].0);
        }
    }

    #[test]
    fn zetten_words_translate_names_and_values() {
        if !crate::zetten_ui::ON {
            return;
        }
        assert_eq!(pt("Video Settings..."), "Vídeo...");
        assert_eq!(pt("Clouds: Fancy"), "Nuvens: Bonito");
        assert_eq!(pt("FOV: 90"), "Campo de visão: 90");
        assert_eq!(pt("Meu servidor: casa"), "Meu servidor: casa");
    }
}
