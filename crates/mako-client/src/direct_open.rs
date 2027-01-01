//! O programa do jogo aberto direto no Windows, sem passar pelo ZETTEN Launcher.
//!
//! Shift+clique (ou o botão do meio) no ícone da barra de tarefas abre outra cópia do jogo, sem conta nenhuma.
//! No jogo instalado isso não abre um segundo jogo: com um já aberto não acontece nada, e sem nenhum abre o launcher.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const LAUNCHER: &str = "ZETTEN Launcher.exe";
const MARK: &str = "zetten-rs-aberto.lock";

#[derive(Debug, PartialEq, Eq)]
enum Way {
    /// Abre o jogo normalmente.
    Play,
    /// Já tem um jogo aberto: sai sem mostrar nada.
    Leave,
    Launcher(PathBuf),
}

/// O launcher do mesmo instalador: o jogo fica em `resources/rust`, duas pastas para dentro.
fn launcher_of(game: &Path) -> Option<PathBuf> {
    let found = game.parent()?.parent()?.parent()?.join(LAUNCHER);
    found.is_file().then_some(found)
}

fn mark(folder: &Path) -> Option<File> {
    let mut options = File::options();
    options.read(true).write(true).create(true).truncate(false);
    options.open(folder.join(MARK)).ok()
}

/// Todo jogo aberto segura a marca junto com os outros; quem consegue ela só para si está sozinho.
fn way(has_args: bool, game: &Path, folder: &Path) -> Way {
    if has_args {
        return Way::Play;
    }
    let Some(launcher) = launcher_of(game) else {
        return Way::Play;
    };
    match mark(folder).map(|mark| mark.try_lock()) {
        Some(Err(std::fs::TryLockError::WouldBlock)) => Way::Leave,
        _ => Way::Launcher(launcher),
    }
}

/// `true` quando o jogo não deve abrir.
pub fn handled() -> bool {
    static OPEN: OnceLock<Option<File>> = OnceLock::new();
    let folder = std::env::temp_dir();
    let game = std::env::current_exe().unwrap_or_default();
    match way(std::env::args_os().len() > 1, &game, &folder) {
        Way::Play => {
            OPEN.get_or_init(|| mark(&folder).filter(|mark| mark.try_lock_shared().is_ok()));
            false
        }
        Way::Leave => true,
        Way::Launcher(launcher) => Command::new(launcher)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zetten_a_second_copy_without_the_launcher_does_not_open() {
        let dir = tempfile::tempdir().unwrap();
        let inside = dir.path().join("resources").join("rust");
        std::fs::create_dir_all(&inside).unwrap();
        let game = inside.join("zetten-rs.exe");
        assert_eq!(way(false, &game, dir.path()), Way::Play, "sem launcher");
        let launcher = dir.path().join(LAUNCHER);
        std::fs::write(&launcher, b"x").unwrap();
        assert_eq!(way(true, &game, dir.path()), Way::Play, "pelo launcher");
        let open = Way::Launcher(launcher);
        assert_eq!(way(false, &game, dir.path()), open);
        let (first, second) = (mark(dir.path()).unwrap(), mark(dir.path()).unwrap());
        first.try_lock_shared().unwrap();
        second.try_lock_shared().unwrap();
        assert_eq!(way(false, &game, dir.path()), Way::Leave);
        drop(first);
        assert_eq!(way(false, &game, dir.path()), Way::Leave);
        drop(second);
        assert_eq!(way(false, &game, dir.path()), open);
    }
}
