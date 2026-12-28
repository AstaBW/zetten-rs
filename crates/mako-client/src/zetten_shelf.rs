//! Os pacotes de textura que existem: os da pasta do ZETTEN e os da `.minecraft`, como no Java (`SharedPacks` e
//! `PackScan`). A leitura corre fora do jogo, e um pacote já lido não é lido de novo.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use mako_assets::{Image, MinecraftDir, ResourcePack};

const READERS: usize = 4;
const MOST: usize = 1024;

/// Um pacote como a tela o mostra. O arquivo fica fechado: aberto, cada um guardaria a lista de tudo o que tem dentro.
#[derive(Debug, Clone, PartialEq)]
pub struct Shelved {
    pub name: String,
    pub description: String,
    /// Feito para o 1.8.9.
    pub fits: bool,
    pub icon: Option<Arc<Image>>,
    pub modified: SystemTime,
    /// Veio da `.minecraft`, e não da pasta do ZETTEN.
    pub shared: bool,
    pub path: PathBuf,
    size: u64,
}

/// A pasta da versão 1.8.9 no launcher, a mesma do jogo em Java.
pub fn instance() -> Option<PathBuf> {
    let home = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    let folder = PathBuf::from(home).join(".zetten/instances/1.8.9");
    folder.is_dir().then_some(folder)
}

fn own_folder() -> Option<PathBuf> {
    let folder = instance()?.join("resourcepacks");
    folder.is_dir().then_some(folder)
}

fn shared_folder() -> Option<PathBuf> {
    let folder = MinecraftDir::usual()?.resource_pack_dir();
    folder.is_dir().then_some(folder)
}

/// A pasta que o botão "Abrir pasta" abre.
pub fn folder() -> Option<PathBuf> {
    own_folder().or_else(shared_folder)
}

/// Os pacotes em uso, do que vale menos para o que vale mais. Nome repetido: vale o da pasta do ZETTEN.
pub fn open(names: &[String]) -> Vec<ResourcePack> {
    let folders: Vec<_> = own_folder().into_iter().chain(shared_folder()).collect();
    let safe = |name: &&String| {
        !name.is_empty() && *name != "." && *name != ".." && !name.contains(['/', '\\', '\0'])
    };
    names
        .iter()
        .rev()
        .filter(safe)
        .filter_map(|name| {
            let mut paths = folders.iter().map(|folder| folder.join(name));
            let path = paths.find(|path| path.exists())?;
            ResourcePack::open(&path)
                .inspect_err(|error| log::warn!("o pacote {name} não abriu: {error}"))
                .ok()
        })
        .collect()
}

type Shelf = Vec<Arc<Shelved>>;

/// A lista de pacotes. `refresh` começa uma leitura e `poll` a recebe.
#[derive(Debug, Default)]
pub struct Packs {
    known: Shelf,
    reading: Option<Receiver<Shelf>>,
    loaded: bool,
}

impl Packs {
    /// Confere as pastas de novo.
    pub fn refresh(&mut self) {
        if self.reading.is_some() {
            return;
        }
        let known = self.known.clone();
        let (send, list) = channel();
        let started = std::thread::Builder::new()
            .name("zetten-pacotes".into())
            .spawn(move || {
                let _ = send.send(scan(own_folder(), shared_folder(), &known));
            });
        match started {
            Ok(_) => self.reading = Some(list),
            Err(error) => log::warn!("a pasta de pacotes não foi lida: {error}"),
        }
    }

    /// Verdadeiro uma vez, quando uma leitura termina.
    pub fn poll(&mut self) -> bool {
        match self.reading.as_ref().map(Receiver::try_recv) {
            Some(Ok(list)) => {
                self.known = list;
                self.reading = None;
                self.loaded = true;
                true
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.reading = None;
                false
            }
            Some(Err(TryRecvError::Empty)) | None => false,
        }
    }

    /// Os pacotes; nada antes da primeira leitura.
    pub fn list(&self) -> Option<&[Arc<Shelved>]> {
        self.loaded.then_some(&self.known)
    }

    /// Lê agora e espera.
    #[cfg(feature = "dev")]
    pub fn read_now() -> Self {
        Self {
            known: scan(own_folder(), shared_folder(), &[]),
            reading: None,
            loaded: true,
        }
    }
}

/// Mesma regra do jogo: um `.zip`, ou uma pasta com `pack.mcmeta`.
fn is_pack(path: &Path, is_folder: bool) -> bool {
    if is_folder {
        path.join("pack.mcmeta").is_file()
    } else {
        path.extension()
            .is_some_and(|end| end.eq_ignore_ascii_case("zip"))
    }
}

struct File {
    path: PathBuf,
    name: String,
    shared: bool,
    modified: SystemTime,
    size: u64,
}

fn files(own: Option<PathBuf>, shared: Option<PathBuf>) -> Vec<File> {
    let mut names = HashSet::new();
    let mut found = Vec::new();
    for (folder, shared) in [(own, false), (shared, true)] {
        let Some(entries) = folder.and_then(|folder| std::fs::read_dir(folder).ok()) else {
            continue;
        };
        for entry in entries.flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            let name = name.to_string_lossy().into_owned();
            // Pelo caminho: a data que vem da lista da pasta pode estar atrasada no Windows.
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            if found.len() < MOST
                && is_pack(&path, meta.is_dir())
                && names.insert(name.to_lowercase())
            {
                found.push(File {
                    path,
                    name,
                    shared,
                    modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    size: meta.len(),
                });
            }
        }
    }
    found
}

fn scan(own: Option<PathBuf>, shared: Option<PathBuf>, known: &[Arc<Shelved>]) -> Shelf {
    let files = files(own, shared);
    let next = AtomicUsize::new(0);
    let read = Mutex::new(Vec::with_capacity(files.len()));
    let work = || {
        while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            let same = |old: &&Arc<Shelved>| {
                old.path == file.path && old.size == file.size && old.modified == file.modified
            };
            let pack = known
                .iter()
                .find(same)
                .cloned()
                .or_else(|| shelve(file).map(Arc::new));
            if let (Some(pack), Ok(mut read)) = (pack, read.lock()) {
                read.push(pack);
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 1..READERS {
            scope.spawn(work);
        }
        work();
    });
    let mut read = read.into_inner().unwrap_or_default();
    read.sort_by(|a, b| a.path.cmp(&b.path));
    let bare = read.iter().filter(|pack| pack.icon.is_none()).count();
    log::info!(
        "{} de {} pacotes abertos, {bare} sem foto",
        read.len(),
        files.len()
    );
    read
}

fn shelve(file: &File) -> Option<Shelved> {
    let pack = ResourcePack::open(&file.path)
        .inspect_err(|error| log::warn!("o pacote {} não abriu: {error}", file.name))
        .ok()?;
    Some(Shelved {
        name: file.name.clone(),
        description: pack.description.clone(),
        fits: pack.format == 1,
        icon: pack.icon.clone(),
        modified: file.modified,
        shared: file.shared,
        path: file.path.clone(),
        size: file.size,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod tests {
    use super::*;

    /// Um pacote que só existe na lista.
    pub(crate) fn shelved(name: &str, age: u64) -> Arc<Shelved> {
        Arc::new(Shelved {
            name: name.into(),
            description: format!("feito por {age}"),
            fits: true,
            icon: None,
            modified: SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(age),
            shared: false,
            path: PathBuf::from(name),
            size: age,
        })
    }

    #[test]
    fn zetten_a_name_in_both_folders_is_the_one_of_zetten() {
        let root = std::env::temp_dir().join(format!("zetten-pacotes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (own, shared) = (root.join("zetten"), root.join("minecraft"));
        let put = |folder: &Path, name: &str, text: &str| {
            let pack = folder.join(name);
            std::fs::create_dir_all(&pack).unwrap();
            let meta = format!(r#"{{"pack":{{"pack_format":1,"description":"{text}"}}}}"#);
            std::fs::write(pack.join("pack.mcmeta"), meta).unwrap();
        };
        put(&own, "Um", "do zetten");
        put(&shared, "um", "da minecraft");
        put(&shared, "Dois", "da minecraft");
        std::fs::create_dir_all(shared.join("Solta")).unwrap();
        let list = scan(Some(own.clone()), Some(shared.clone()), &[]);
        let mut seen: Vec<_> = list
            .iter()
            .map(|pack| (pack.name.as_str(), pack.description.as_str(), pack.shared))
            .collect();
        seen.sort_unstable();
        assert_eq!(
            seen,
            [("Dois", "da minecraft", true), ("Um", "do zetten", false)]
        );
        // O que não mudou é o mesmo de antes, sem ler o arquivo.
        let again = scan(Some(own), Some(shared), &list);
        assert!(list.iter().zip(&again).all(|(a, b)| Arc::ptr_eq(a, b)));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
