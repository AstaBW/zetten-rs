//! O arquivo de um replay (.zrp), o mesmo do ZETTEN em Java: um abre a gravação do outro.
//!
//! ```text
//! "ZRPL" versão tamanho json      cabeçalho
//! 'B' tamanho comprimido dados    quantos blocos precisar
//! 'F' tamanho json                resumo
//! posição-do-resumo "ZEND"
//! ```
//!
//! Cada bloco se abre sozinho. Se o jogo fechar no meio, o que já foi escrito continua legível e o resumo é refeito a
//! partir dos blocos ([`recover`]).

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

use super::info::{Info, Kind, Mark};

const MAGIC: u32 = 0x5A52_504C;
const END: u32 = 0x5A45_4E44;
const VERSION: i32 = 1;
const TAIL: u64 = 12;
/// Um bloco fecha depois de passar disto.
const BLOCK: usize = 128 * 1024;
/// Nada de verdade passa disto: maior é arquivo estragado.
const LIMIT: usize = 64 * 1024 * 1024;
const LEVEL: u32 = 3;

const FRAME: u8 = 0;
const PACKET: u8 = 1;
const ITEM: u8 = 2;
const STATS: u8 = 3;
const MARK: u8 = 4;
const KEEP: u8 = 5;
const ME: u8 = 6;

pub const GROUND: u8 = 1;
pub const SNEAK: u8 = 2;
pub const SPRINT: u8 = 4;
pub const SWING: u8 = 8;
pub const INVISIBLE: u8 = 16;
pub const FIRE: u8 = 32;
pub const FLYING: u8 = 64;

/// O seu personagem no fim de um tick. O servidor não manda de volta onde você está nem para onde olha, então isso sai
/// do jogo, 20 vezes por segundo.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frame {
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub flags: u8,
    /// Balanço do braço, de 0 a 1.
    pub swing: f32,
    /// Quanto falta para acabar de usar o item; 0 = não está usando.
    pub using: i32,
    /// Espaço da barra de itens (0 a 8).
    pub slot: u8,
}

impl Frame {
    pub fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// O que o HUD do jogo mostra embaixo. Só é gravado quando muda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub health: f32,
    pub absorption: f32,
    pub xp: f32,
    pub food: u8,
    pub level: i32,
    pub gamemode: u8,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            health: 20.0,
            absorption: 0.0,
            xp: 0.0,
            food: 20,
            level: 0,
            gamemode: 0,
        }
    }
}

/// Quem é você na gravação: o número do seu personagem naquele mundo, o nick e as camadas da skin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Me {
    pub entity_id: i32,
    pub uuid: u128,
    pub name: String,
    pub skin_parts: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// Vazio enquanto o mundo carrega: não há personagem.
    Frame(Option<Frame>),
    /// Um pacote como veio do servidor: número e conteúdo.
    Packet(Vec<u8>),
    /// Um espaço do seu inventário: 0 a 35 itens, 36 a 39 armadura (dos pés à cabeça).
    Item(u8, Vec<u8>),
    Stats(Stats),
    Mark(Kind, String),
    Keep,
    Me(Me),
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// Texto como o `writeUTF` do Java escreve.
fn put_text(out: &mut Vec<u8>, text: &str) {
    let mut bytes = Vec::with_capacity(text.len());
    for unit in text.encode_utf16() {
        let start = bytes.len();
        match unit {
            1..=0x7F => bytes.push(unit as u8),
            0 | 0x80..=0x7FF => {
                bytes.extend([0xC0 | (unit >> 6) as u8, 0x80 | (unit & 0x3F) as u8]);
            }
            _ => bytes.extend([
                0xE0 | (unit >> 12) as u8,
                0x80 | (unit >> 6 & 0x3F) as u8,
                0x80 | (unit & 0x3F) as u8,
            ]),
        }
        if bytes.len() > usize::from(u16::MAX) {
            bytes.truncate(start);
            break;
        }
    }
    out.extend((bytes.len() as u16).to_be_bytes());
    out.extend(bytes);
}

fn text_of(bytes: &[u8]) -> String {
    let mut units = Vec::with_capacity(bytes.len());
    let mut rest = bytes.iter().map(|byte| u16::from(*byte));
    while let Some(first) = rest.next() {
        let mut more = || rest.next().unwrap_or_default() & 0x3F;
        units.push(match first >> 4 {
            0..=7 => first,
            0xC | 0xD => (first & 0x1F) << 6 | more(),
            _ => (first & 0x0F) << 12 | more() << 6 | more(),
        });
    }
    String::from_utf16_lossy(&units)
}

fn put_info(out: &mut Vec<u8>, info: &Info) -> io::Result<()> {
    let json = serde_json::to_vec(info)?;
    out.extend((json.len() as i32).to_be_bytes());
    out.extend(json);
    Ok(())
}

fn put_tail(file: &mut File, info: &Info) -> io::Result<()> {
    let at = file.stream_position()?;
    let mut out = vec![b'F'];
    put_info(&mut out, info)?;
    out.extend(at.to_be_bytes());
    out.extend(END.to_be_bytes());
    file.write_all(&out)?;
    file.set_len(at + out.len() as u64)
}

/// Escreve um replay.
pub struct Writer {
    path: PathBuf,
    pub info: Info,
    file: File,
    block: Vec<u8>,
    kept: bool,
}

impl Writer {
    pub fn create(path: PathBuf, info: Info) -> io::Result<Self> {
        let mut open = File::options();
        open.write(true).create_new(true);
        // O ZETTEN em Java usa a mesma pasta: ele não pode mexer numa gravação que está andando aqui.
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut open, 1);
        let mut file = open.open(&path)?;
        let mut head = Vec::new();
        head.extend(MAGIC.to_be_bytes());
        head.extend(VERSION.to_be_bytes());
        put_info(&mut head, &info)?;
        file.write_all(&head)?;
        Ok(Self {
            path,
            info,
            file,
            block: Vec::with_capacity(BLOCK + 32 * 1024),
            kept: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn kept(&self) -> bool {
        self.kept
    }

    pub fn write(&mut self, record: &Record) -> io::Result<()> {
        let out = &mut self.block;
        match record {
            Record::Frame(frame) => {
                out.extend([FRAME, u8::from(frame.is_some())]);
                if let Some(frame) = frame {
                    for axis in frame.pos {
                        out.extend(axis.to_be_bytes());
                    }
                    out.extend(frame.yaw.to_be_bytes());
                    out.extend(frame.pitch.to_be_bytes());
                    out.push(frame.flags);
                    out.extend(frame.swing.to_be_bytes());
                    out.extend(frame.using.to_be_bytes());
                    out.push(frame.slot);
                }
                self.info.ticks += 1;
            }
            Record::Packet(raw) => {
                out.push(PACKET);
                out.extend((raw.len() as i32).to_be_bytes());
                out.extend(raw);
            }
            Record::Item(slot, stack) => {
                out.extend([ITEM, *slot]);
                out.extend((stack.len() as i32).to_be_bytes());
                out.extend(stack);
            }
            Record::Stats(stats) => {
                out.push(STATS);
                out.extend(stats.health.to_be_bytes());
                out.extend(stats.absorption.to_be_bytes());
                out.extend(stats.xp.to_be_bytes());
                out.push(stats.food);
                out.extend(stats.level.to_be_bytes());
                out.push(stats.gamemode);
            }
            Record::Mark(kind, text) => {
                out.extend([MARK, kind.code()]);
                put_text(out, text);
                self.info.mark(Mark {
                    tick: self.info.ticks,
                    kind: *kind,
                    text: text.clone(),
                });
            }
            Record::Keep => {
                if self.kept {
                    return Ok(());
                }
                self.kept = true;
                out.push(KEEP);
                // Se o jogo cair agora, a recuperação já sabe que é para guardar.
                return self.flush();
            }
            Record::Me(me) => {
                out.push(ME);
                out.extend(me.entity_id.to_be_bytes());
                out.extend(me.uuid.to_be_bytes());
                put_text(out, &me.name);
                out.push(me.skin_parts);
            }
        }
        let full = self.block.len() >= BLOCK;
        if full
            && matches!(
                record,
                Record::Frame(_) | Record::Packet(_) | Record::Item(..)
            )
        {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.block.is_empty() {
            return Ok(());
        }
        // Tudo numa escrita só: um bloco pela metade não confunde a leitura.
        let mut out = vec![b'B'];
        out.extend((self.block.len() as i32).to_be_bytes());
        out.extend([0; 4]);
        let mut packer = ZlibEncoder::new(out, Compression::new(LEVEL));
        packer.write_all(&self.block)?;
        let mut out = packer.finish()?;
        let packed = (out.len() - 9) as i32;
        out[5..9].copy_from_slice(&packed.to_be_bytes());
        self.block.clear();
        self.file.write_all(&out)
    }

    /// Fecha com o resumo.
    pub fn finish(mut self) -> io::Result<()> {
        self.flush()?;
        put_tail(&mut self.file, &self.info)
    }
}

fn read_int(file: &mut File) -> io::Result<i32> {
    let mut bytes = [0; 4];
    file.read_exact(&mut bytes)?;
    Ok(i32::from_be_bytes(bytes))
}

fn read_info(file: &mut File) -> io::Result<Info> {
    let len = usize::try_from(read_int(file)?).map_err(|_| bad("resumo estragado"))?;
    let left = file
        .metadata()?
        .len()
        .saturating_sub(file.stream_position()?);
    if len > LIMIT || len as u64 > left {
        return Err(bad("resumo estragado"));
    }
    let mut json = vec![0; len];
    file.read_exact(&mut json)?;
    let info: Info = serde_json::from_slice(&json)?;
    Ok(info.clean())
}

fn read_head(file: &mut File) -> io::Result<Info> {
    if read_int(file)? as u32 != MAGIC {
        return Err(bad("não é um replay do ZETTEN"));
    }
    if read_int(file)? != VERSION {
        return Err(bad("replay de outra versão"));
    }
    read_info(file)
}

/// Onde o resumo começa, se o arquivo foi fechado direito.
fn tail_at(file: &mut File) -> io::Result<Option<u64>> {
    let len = file.metadata()?.len();
    if len < TAIL {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(len - TAIL))?;
    let mut at = [0; 8];
    file.read_exact(&mut at)?;
    let at = u64::from_be_bytes(at);
    let ended = read_int(file)? as u32 == END;
    Ok((ended && at > 0 && at < len - TAIL).then_some(at))
}

/// Lê só o resumo.
pub fn info(path: &Path) -> io::Result<Info> {
    let mut file = File::open(path)?;
    read_head(&mut file)?;
    let at = tail_at(&mut file)?.ok_or_else(|| bad("replay sem o fim"))?;
    file.seek(SeekFrom::Start(at))?;
    let mut tag = [0];
    file.read_exact(&mut tag)?;
    if tag != [b'F'] {
        return Err(bad("replay estragado"));
    }
    read_info(&mut file)
}

/// Troca o resumo (nome, guardado) sem mexer na gravação.
pub fn update(path: &Path, info: &Info) -> io::Result<()> {
    let mut file = File::options().read(true).write(true).open(path)?;
    read_head(&mut file)?;
    let at = tail_at(&mut file)?.ok_or_else(|| bad("replay sem o fim"))?;
    file.seek(SeekFrom::Start(at))?;
    put_tail(&mut file, info)
}

/// Uma gravação que ficou sem o fim (o jogo caiu): refaz o resumo com o que dá para ler. `None` = não era para guardar.
pub fn recover(path: &Path) -> io::Result<Option<Info>> {
    let mut reader = Reader::open(path)?;
    let mut info = std::mem::take(&mut reader.info);
    info.ticks = 0;
    info.marks.clear();
    let mut keep = false;
    while let Some(record) = reader.next()? {
        match record {
            Record::Frame(_) => info.ticks += 1,
            Record::Keep => keep = true,
            Record::Mark(kind, text) => info.mark(Mark {
                tick: info.ticks,
                kind,
                text,
            }),
            _ => {}
        }
    }
    let end = reader.good_end;
    drop(reader);
    if !keep {
        return Ok(None);
    }
    let mut file = File::options().read(true).write(true).open(path)?;
    file.seek(SeekFrom::Start(end))?;
    put_tail(&mut file, &info)?;
    Ok(Some(info))
}

/// Lê os registros em ordem.
pub struct Reader {
    pub info: Info,
    file: File,
    first: u64,
    block: Vec<u8>,
    at: usize,
    /// Até onde o arquivo está inteiro.
    good_end: u64,
}

impl Reader {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut info = read_head(&mut file)?;
        let first = file.stream_position()?;
        if let Some(at) = tail_at(&mut file)? {
            file.seek(SeekFrom::Start(at + 1))?;
            info = read_info(&mut file)?;
        }
        file.seek(SeekFrom::Start(first))?;
        Ok(Self {
            info,
            file,
            first,
            block: Vec::new(),
            at: 0,
            good_end: first,
        })
    }

    /// Volta ao começo.
    pub fn rewind(&mut self) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(self.first))?;
        self.block.clear();
        self.at = 0;
        Ok(())
    }

    /// Abre o próximo bloco. Um bloco cortado no fim do arquivo conta como fim.
    fn open_block(&mut self) -> io::Result<bool> {
        let mut head = [0; 9];
        match self.file.read_exact(&mut head) {
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(false),
            other => other?,
        }
        let size = |at: usize| {
            let bytes = [head[at], head[at + 1], head[at + 2], head[at + 3]];
            usize::try_from(i32::from_be_bytes(bytes))
                .ok()
                .filter(|size| (1..=LIMIT).contains(size))
        };
        let (b'B', Some(raw), Some(packed)) = (head[0], size(1), size(5)) else {
            return Ok(false);
        };
        let here = self.file.stream_position()?;
        if packed as u64 > self.file.metadata()?.len().saturating_sub(here) {
            return Ok(false);
        }
        let mut bytes = vec![0; packed];
        self.file.read_exact(&mut bytes)?;
        self.block.clear();
        self.at = 0;
        let mut plain = ZlibDecoder::new(&bytes[..]).take(raw as u64);
        if plain.read_to_end(&mut self.block).is_err() || self.block.len() != raw {
            self.block.clear();
            return Ok(false);
        }
        self.good_end = here + packed as u64;
        Ok(true)
    }

    fn take(&mut self, count: usize) -> io::Result<&[u8]> {
        let end = self.at.checked_add(count);
        let bytes = end.and_then(|end| self.block.get(self.at..end));
        let bytes = bytes.ok_or_else(|| bad("registro estragado"))?;
        self.at += count;
        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn u8(&mut self) -> io::Result<u8> {
        Ok(u8::from_be_bytes(self.array()?))
    }

    fn i32(&mut self) -> io::Result<i32> {
        Ok(i32::from_be_bytes(self.array()?))
    }

    fn f32(&mut self) -> io::Result<f32> {
        Ok(f32::from_be_bytes(self.array()?))
    }

    fn f64(&mut self) -> io::Result<f64> {
        Ok(f64::from_be_bytes(self.array()?))
    }

    fn bytes(&mut self) -> io::Result<Vec<u8>> {
        let len = usize::try_from(self.i32()?).map_err(|_| bad("registro estragado"))?;
        Ok(self.take(len)?.to_vec())
    }

    fn text(&mut self) -> io::Result<String> {
        let len = u16::from_be_bytes(self.array()?);
        Ok(text_of(self.take(usize::from(len))?))
    }

    /// O próximo registro, ou nada no fim.
    pub fn next(&mut self) -> io::Result<Option<Record>> {
        if self.at >= self.block.len() && !self.open_block()? {
            return Ok(None);
        }
        Ok(Some(match self.u8()? {
            FRAME if self.u8()? == 0 => Record::Frame(None),
            FRAME => Record::Frame(Some(Frame {
                pos: [self.f64()?, self.f64()?, self.f64()?],
                yaw: self.f32()?,
                pitch: self.f32()?,
                flags: self.u8()?,
                swing: self.f32()?,
                using: self.i32()?,
                slot: self.u8()?,
            })),
            PACKET => Record::Packet(self.bytes()?),
            ITEM => Record::Item(self.u8()?, self.bytes()?),
            STATS => Record::Stats(Stats {
                health: self.f32()?,
                absorption: self.f32()?,
                xp: self.f32()?,
                food: self.u8()?,
                level: self.i32()?,
                gamemode: self.u8()?,
            }),
            MARK => Record::Mark(Kind::from_code(self.u8()?), self.text()?),
            KEEP => Record::Keep,
            ME => Record::Me(Me {
                entity_id: self.i32()?,
                uuid: u128::from_be_bytes(self.array()?),
                name: self.text()?,
                skin_parts: self.u8()?,
            }),
            _ => return Err(bad("registro desconhecido")),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records() -> Vec<Record> {
        let frame = Frame {
            pos: [1.5, 64.0, -7.25],
            yaw: 90.0,
            pitch: -12.5,
            flags: GROUND | SWING,
            swing: 0.5,
            using: 31,
            slot: 8,
        };
        vec![
            Record::Packet(vec![1, 2, 3]),
            Record::Me(Me {
                entity_id: 7,
                uuid: 0x0123_4567_89ab_cdef_0011_2233_4455_6677,
                name: "Ação😀\0fim".into(),
                skin_parts: 0x7F,
            }),
            Record::Item(39, vec![255, 255]),
            Record::Stats(Stats {
                health: 3.5,
                gamemode: 2,
                ..Stats::default()
            }),
            Record::Frame(None),
            Record::Mark(Kind::Bed, "Azul".into()),
            Record::Frame(Some(frame)),
        ]
    }

    fn read_all(path: &Path) -> Vec<Record> {
        let mut reader = Reader::open(path).unwrap();
        std::iter::from_fn(|| reader.next().unwrap()).collect()
    }

    #[test]
    fn zetten_replay_file_gives_back_what_was_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.zrp");
        let mut writer = Writer::create(path.clone(), Info::default()).unwrap();
        // Bastante para passar de um bloco.
        let big = Record::Packet((0..60_000u32).map(|i| (i * 7 % 251) as u8).collect());
        let mut wrote = records();
        wrote.extend(std::iter::repeat_n(big, 5));
        wrote.push(Record::Keep);
        wrote.push(Record::Frame(None));
        for record in &wrote {
            writer.write(record).unwrap();
        }
        writer.finish().unwrap();
        assert_eq!(read_all(&path), wrote);
        let mut read = info(&path).unwrap();
        assert_eq!((read.ticks, read.beds, read.marks[0].tick), (3, 1, 1));
        read.keep = true;
        read.title = "A melhor".into();
        update(&path, &read).unwrap();
        assert_eq!(info(&path).unwrap(), read);
        assert_eq!(read_all(&path), wrote, "trocar o resumo não mexe no resto");
    }

    #[test]
    fn zetten_replay_cut_in_the_middle_is_recovered() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.part");
        let mut writer = Writer::create(path.clone(), Info::default()).unwrap();
        for record in records() {
            writer.write(&record).unwrap();
        }
        writer.flush().unwrap();
        drop(writer);
        assert!(info(&path).is_err());
        assert_eq!(recover(&path).unwrap(), None, "ninguém pediu para guardar");
        std::fs::remove_file(&path).unwrap();

        let mut writer = Writer::create(path.clone(), Info::default()).unwrap();
        for record in records() {
            writer.write(&record).unwrap();
        }
        writer.write(&Record::Keep).unwrap();
        writer.write(&Record::Frame(None)).unwrap();
        writer.flush().unwrap();
        drop(writer);
        let len = std::fs::metadata(&path).unwrap().len();
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(len - 3)
            .unwrap();
        let back = recover(&path).unwrap().unwrap();
        assert_eq!((back.ticks, back.beds), (2, 1), "o bloco cortado se perde");
        assert_eq!(info(&path).unwrap(), back);
        assert_eq!(read_all(&path).len(), records().len() + 1);
    }

    /// Replays gravados pelo ZETTEN em Java: `ZETTEN_REPLAYS=pasta`.
    #[test]
    fn zetten_replay_opens_the_files_of_the_java_client() {
        let Some(folder) = std::env::var_os("ZETTEN_REPLAYS") else {
            return;
        };
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let records = read_all(&entry.path());
            let mut events = mako_protocol::PacketEvents::default();
            let (mut frames, mut packets, mut broken, mut items) = (0, 0, 0, 0);
            for record in &records {
                match record {
                    Record::Frame(_) => frames += 1,
                    Record::Packet(raw) => {
                        packets += 1;
                        broken += i32::from(events.read(raw).is_err());
                        while events.try_recv().is_ok() {}
                    }
                    Record::Item(_, raw) => {
                        mako_protocol::slot::read_slot(&mut &raw[..]).unwrap();
                        items += 1;
                    }
                    _ => {}
                }
            }
            let info = info(&entry.path()).unwrap();
            println!(
                "{} {frames} quadros, {packets} pacotes, {broken} ilegíveis, {items} itens, {info:?}",
                info.name()
            );
            assert_eq!((frames, broken), (info.ticks, 0));
        }
    }

    #[test]
    fn zetten_replay_refuses_other_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.zrp");
        std::fs::write(&path, b"nada a ver com isto").unwrap();
        assert!(info(&path).is_err() && Reader::open(&path).is_err());
    }
}
