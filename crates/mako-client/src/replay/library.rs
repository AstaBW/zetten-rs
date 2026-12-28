//! A pasta dos replays: listar, limpar os antigos e salvar o que ficou de um jogo que caiu (`ReplayLibrary` do Java).

use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;

use super::file;
use super::info::Info;

pub const EXT: &str = "zrp";
pub const PART: &str = "part";

/// Um replay da pasta.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub info: Info,
    pub bytes: u64,
}

fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    read.flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|found| found == ext))
        .collect()
}

/// Do mais novo para o mais velho. O que não abre fica de fora.
pub fn list(dir: &Path) -> Vec<Entry> {
    let open = |path: PathBuf| match file::info(&path) {
        Ok(info) => Some(Entry {
            bytes: std::fs::metadata(&path).map_or(0, |meta| meta.len()),
            info,
            path,
        }),
        Err(error) => {
            log::warn!("replay ilegível: {}: {error}", path.display());
            None
        }
    };
    let mut out: Vec<Entry> = files(dir, EXT).into_iter().filter_map(open).collect();
    out.sort_by_key(|entry| std::cmp::Reverse(entry.info.at));
    out
}

/// Apaga os mais velhos que passam de `max`; os guardados pelo jogador não contam e não saem.
pub fn prune(dir: &Path, max: usize) {
    let old = list(dir).into_iter().filter(|entry| !entry.info.keep);
    for entry in old.skip(max) {
        if let Err(error) = std::fs::remove_file(&entry.path) {
            log::warn!("replay antigo {} ficou: {error}", entry.path.display());
        }
    }
}

/// Outro ZETTEN aberto ainda está gravando este?
fn in_use(path: &Path) -> bool {
    let mut open = std::fs::File::options();
    open.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut open, 0);
    open.open(path).is_err()
}

/// Ao abrir o jogo: gravações que ficaram pela metade viram replay ou somem.
pub fn recover(dir: &Path) {
    for path in files(dir, PART).into_iter().filter(|path| !in_use(path)) {
        let done = match file::recover(&path) {
            Ok(Some(info)) => std::fs::rename(&path, free(dir, info.at, EXT)),
            Ok(None) => std::fs::remove_file(&path),
            Err(error) => {
                log::warn!("gravação sem conserto: {}: {error}", path.display());
                std::fs::remove_file(&path)
            }
        };
        if let Err(error) = done {
            log::warn!("gravação pela metade {}: {error}", path.display());
        }
    }
}

/// Um nome livre com a data: "2026-12-23_21-07-45.zrp".
pub fn free(dir: &Path, at: i64, ext: &str) -> PathBuf {
    let when = Timestamp::from_millisecond(at).unwrap_or_default();
    let base = when
        .to_zoned(TimeZone::system())
        .strftime("%Y-%m-%d_%H-%M-%S")
        .to_string();
    let mut path = dir.join(format!("{base}.{ext}"));
    let mut next = 2;
    while path.exists() {
        path = dir.join(format!("{base}_{next}.{ext}"));
        next += 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::super::file::{Record, Writer};
    use super::*;

    fn save(dir: &Path, at: i64, keep: bool) {
        let info = Info {
            at,
            keep,
            ..Info::default()
        };
        let mut writer = Writer::create(free(dir, at, EXT), info).unwrap();
        writer.write(&Record::Frame(None)).unwrap();
        writer.finish().unwrap();
    }

    #[test]
    fn zetten_replay_cleaning_keeps_the_newest_and_the_pinned() {
        let dir = tempfile::tempdir().unwrap();
        for (at, keep) in [
            (1_000_000, true),
            (2_000_000, false),
            (3_000_000, false),
            (3_000_000, false),
            (4_000_000, false),
        ] {
            save(dir.path(), at, keep);
        }
        std::fs::write(dir.path().join("lixo.zrp"), b"nada").unwrap();
        let times = || {
            list(dir.path())
                .iter()
                .map(|e| e.info.at)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            times(),
            [4_000_000, 3_000_000, 3_000_000, 2_000_000, 1_000_000]
        );
        prune(dir.path(), 2);
        assert_eq!(times(), [4_000_000, 3_000_000, 1_000_000]);
        assert!(dir.path().join("lixo.zrp").exists());
    }

    #[test]
    fn zetten_replay_half_recordings_are_mended_or_removed() {
        let dir = tempfile::tempdir().unwrap();
        for (name, keep) in [("a.part", true), ("b.part", false)] {
            let mut writer = Writer::create(dir.path().join(name), Info::default()).unwrap();
            writer.write(&Record::Frame(None)).unwrap();
            if keep {
                writer.write(&Record::Keep).unwrap();
            }
            #[cfg(windows)]
            {
                recover(dir.path());
                assert!(dir.path().join(name).exists(), "ainda está gravando");
            }
        }
        recover(dir.path());
        assert!(files(dir.path(), PART).is_empty());
        assert_eq!(list(dir.path()).len(), 1);
    }
}
