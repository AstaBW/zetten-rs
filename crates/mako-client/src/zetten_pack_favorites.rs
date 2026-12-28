//! Os pacotes de textura favoritos (o coração na tela de pacotes), pelo nome do arquivo. É o mesmo arquivo do jogo em
//! Java (`PackFavorites`): por isso ele é lido de novo antes de cada mudança.

use std::collections::BTreeSet;
use std::path::PathBuf;

const FILE: &str = "pack-favorites.json";

#[derive(Debug, Default)]
pub struct Favorites {
    file: Option<PathBuf>,
    names: BTreeSet<String>,
}

impl Favorites {
    pub fn open() -> Self {
        let folder = crate::zetten_shelf::instance()
            .map(|instance| instance.join("config").join("zetten"))
            .or_else(crate::menu::config_dir);
        Self::at(folder.map(|folder| folder.join(FILE)))
    }

    fn at(file: Option<PathBuf>) -> Self {
        let mut favorites = Self {
            file,
            names: BTreeSet::new(),
        };
        favorites.reload();
        favorites
    }

    /// Só na memória.
    #[cfg(any(test, feature = "dev"))]
    pub fn of(names: impl IntoIterator<Item = String>) -> Self {
        Self {
            file: None,
            names: names.into_iter().collect(),
        }
    }

    /// Lê o arquivo de novo. Se ele não abrir, vale o que já se sabia.
    fn reload(&mut self) {
        let Some(file) = self.file.as_ref().filter(|file| file.is_file()) else {
            return;
        };
        let read = std::fs::read(file)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<Vec<String>>(&bytes).map_err(|error| error.to_string())
            });
        match read {
            Ok(names) => self.names = names.into_iter().collect(),
            Err(error) => log::warn!("os pacotes favoritos não foram lidos: {error}"),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    pub fn toggle(&mut self, name: &str) {
        let add = !self.has(name);
        self.reload();
        if add {
            self.names.insert(name.to_string());
        } else {
            self.names.remove(name);
        }
        if let Err(error) = self.save() {
            log::warn!("os pacotes favoritos não foram salvos: {error}");
        }
    }

    fn save(&self) -> std::io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let temp = file.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_vec_pretty(&self.names)?)?;
        std::fs::rename(temp, file)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zetten_favorite_packs_are_shared_with_the_java_game() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("zetten").join(FILE);
        let mut here = Favorites::at(Some(file.clone()));
        here.toggle("§5Meu.zip");
        // O outro jogo, aberto ao mesmo tempo, marca mais um.
        std::fs::write(&file, "[\n  \"§5Meu.zip\",\n  \"Do Java\"\n]").unwrap();
        here.toggle("b.zip");
        let mut again = Favorites::at(Some(file.clone()));
        assert!(
            ["§5Meu.zip", "Do Java", "b.zip"]
                .iter()
                .all(|name| again.has(name))
        );
        again.toggle("§5Meu.zip");
        assert!(!Favorites::at(Some(file.clone())).has("§5Meu.zip"));
        std::fs::write(&file, "estragado").unwrap();
        again.reload();
        assert!(again.has("b.zip"), "vale o que já se sabia");
    }
}
