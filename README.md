# ZETTEN Client em Rust (beta)

Client de Minecraft 1.8.9 em Rust, feito em cima do [Mako Client](https://github.com/makoclient/makoclient)
(commit `313a5392524007bb99c7245ddef10945cfdd6e6d`, 24/12/2026). É uma versão modificada e não oficial: problemas daqui
não são do projeto Mako.

Este é o código do programa `zetten-rs.exe` que vem no launcher do ZETTEN (Windows). Para jogar, baixe o launcher em
[zettenclient.com.br](https://zettenclient.com.br).

## Licença

GPL-3.0-only ([LICENSE](LICENSE)), a mesma do Mako. Os avisos de outros projetos estão em
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

As imagens dos cosméticos, o fundo do menu e a música dos emotes do ZETTEN não estão aqui e não fazem parte do código aberto.
O jogo lê esses arquivos da pasta de configurações e funciona sem eles.

Sem vínculo com a Mojang ou a Microsoft. Nenhum arquivo do Minecraft está neste repositório.

## O que mudou em relação ao Mako

- Os menus, a tela inicial, a janela de mods e o editor da HUD são os do ZETTEN.
- Os mods do ZETTEN ficam em `crates/mako-mods/src/zetten/`. Os do Mako ficam desligados (recurso `catalogo-mako`).
- Cosméticos e emotes do ZETTEN: `crates/mako-render/src/zetten/` e `crates/mako-client-cosmetics/src/zetten_*.rs`.
- Música, Replay, contas do launcher e pacotes de textura com prévia e favoritos.
- Nada é mandado aos servidores do Mako: os endereços foram trocados por `desligado.invalid`.

Do projeto original saíram daqui o launcher, o site, os documentos e as ferramentas de medição, que o jogo não usa. Alguns
testes dependem dessas partes e só rodam no projeto original.

## Compilar

Precisa do Rust (a versão está em `rust-toolchain.toml`):

```
cargo build --locked --profile release-fast -p mako-client
```

O programa sai em `target/release-fast/zetten-client`. Ele precisa dos arquivos do Minecraft 1.8.9, que o launcher baixa;
`MAKO_MINECRAFT_DIR` diz onde eles estão e `--name <nick>` entra sem conta da Microsoft.
