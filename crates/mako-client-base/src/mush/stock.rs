//! Os minérios do seu time (`BaseStock` do Java): o que está caído no gerador da base e o que você viu nos baús. Fora do
//! alcance vale a última vez que você viu.

use std::collections::HashMap;

/// Ferro, ouro, diamante e esmeralda.
pub type Ores = [u32; 4];

const NEAR: f64 = 8.0;
/// O servidor demora uns blocos para tirar da vista o que ficou longe.
const MARGIN: f64 = 5.0;
const CHEST_RANGE: f64 = 20.0;
const CHEST_HEIGHT: f64 = 12.0;
/// Olhadas seguidas para acreditar, de longe, que alguém pegou parte dos itens.
const SURE: u8 = 3;
const LOADING_MS: u64 = 300;

/// Qual minério é este item.
pub fn ore(item: u16) -> Option<usize> {
    [265, 266, 264, 388].iter().position(|ore| *ore == item)
}

/// O que está no chão perto da base.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ground {
    pub count: Ores,
    /// O meio dos minérios.
    pub at: (f64, f64),
    /// Até onde os itens estão chegando.
    pub sight: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chest {
    pub ender: bool,
    pub at: [i32; 3],
    pub ores: Ores,
    pub empty: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Stock {
    home: Option<[f64; 3]>,
    generator: (f64, f64),
    sight: f64,
    drops: Option<Ores>,
    seeing: bool,
    fewer: u8,
    chests: HashMap<[i32; 3], Ores>,
    ender: Option<Ores>,
    open: Option<([i32; 3], u64)>,
}

impl Stock {
    pub fn clear(&mut self) {
        *self = Self {
            sight: self.sight,
            ..Self::default()
        };
    }

    pub fn set_home(&mut self, at: [f64; 3]) {
        self.home = Some(at);
        self.generator = (at[0], at[2]);
    }

    /// Onde você nasce, se já dá para saber.
    pub fn home(&self) -> Option<[f64; 3]> {
        self.home
    }

    /// O que dá para ver no chão da base com você em (x, z).
    pub fn ground(&mut self, ground: Ground, (x, z): (f64, f64)) {
        self.sight = self.sight.max(ground.sight);
        let now: u32 = ground.count.iter().sum();
        let before = self.drops.map(|drops| drops.iter().sum::<u32>());
        let away = (x - self.generator.0)
            .abs()
            .max((z - self.generator.1).abs());
        let close = away <= NEAR.max(self.sight - MARGIN);
        self.seeing = close || now > 0;
        if !close && before.is_some_and(|before| now < before) {
            // De longe, sumir tudo é o servidor que parou de mandar; uma parte pode ser alguém pegando.
            if now == 0 {
                self.fewer = 0;
                return;
            }
            self.fewer += 1;
            if self.fewer < SURE {
                return;
            }
        }
        self.fewer = 0;
        if !close && now == 0 {
            return;
        }
        self.drops = Some(ground.count);
        if now > 0 {
            self.generator = ground.at;
        }
    }

    /// Uma vez por tique, com o baú aberto.
    pub fn chest(&mut self, chest: Option<Chest>, now: u64) {
        let Some(chest) = chest else {
            self.open = None;
            return;
        };
        let since = match self.open {
            Some((at, since)) if at == chest.at => since,
            _ => now,
        };
        self.open = Some((chest.at, since));
        if chest.empty && now.saturating_sub(since) < LOADING_MS {
            return;
        }
        let mine = self.home.is_none_or(|home| {
            let away = |axis: usize| (f64::from(chest.at[axis]) - home[axis]).abs();
            away(0) <= CHEST_RANGE && away(2) <= CHEST_RANGE && away(1) <= CHEST_HEIGHT
        });
        if chest.ender {
            self.ender = Some(chest.ores);
        } else if mine {
            self.chests.insert(chest.at, chest.ores);
        }
    }

    pub fn drops(&self) -> Option<Ores> {
        self.drops
    }

    /// A contagem do gerador é de agora?
    pub fn seeing(&self) -> bool {
        self.seeing
    }

    /// Somados todos os baús da base que você já abriu.
    pub fn chests(&self) -> Option<Ores> {
        if self.chests.is_empty() {
            return None;
        }
        let mut all = Ores::default();
        for ores in self.chests.values() {
            for (sum, ore) in all.iter_mut().zip(ores) {
                *sum += ore;
            }
        }
        Some(all)
    }

    pub fn ender(&self) -> Option<Ores> {
        self.ender
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_base_is_remembered_from_far_away() {
        let mut stock = Stock::default();
        stock.set_home([0.0, 60.0, 0.0]);
        let ground = |iron| Ground {
            count: [iron, 0, 0, 0],
            ..Ground::default()
        };
        stock.ground(ground(10), (0.0, 0.0));
        stock.ground(ground(0), (100.0, 0.0));
        assert_eq!(stock.drops(), Some([10, 0, 0, 0]));
        assert!(!stock.seeing());
        stock.ground(ground(0), (1.0, 0.0));
        assert_eq!(stock.drops(), Some([0; 4]));
    }

    #[test]
    fn zetten_only_the_chests_of_the_base_count() {
        let mut stock = Stock::default();
        stock.set_home([0.0, 60.0, 0.0]);
        let chest = |x, ores, empty| Chest {
            ender: false,
            at: [x, 60, 0],
            ores,
            empty,
        };
        stock.chest(Some(chest(4, [0; 4], true)), 0);
        assert_eq!(stock.chests(), None);
        stock.chest(Some(chest(4, [5, 1, 0, 0], false)), 50);
        stock.chest(Some(chest(90, [9, 9, 9, 9], false)), 60);
        assert_eq!(stock.chests(), Some([5, 1, 0, 0]));
    }
}
