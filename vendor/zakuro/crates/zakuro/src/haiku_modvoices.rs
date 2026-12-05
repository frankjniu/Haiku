//! refatesvoice: the Japanese voices kept under mods that bring the English
//! sound files (GitHub issue #31). See dev/reports/refatesvoice.md.
//!
//! The game's voices are its sound archive, `sound/IRON15_sound.bcsar` (the
//! battle shouts and talk lines, found by label), with its table
//! `sound/IndirectSound.bin.lz`, and the clips and movie audio under
//! `sound/stream/` and `movie/`. A mod that changes any sound ships the
//! whole archive, rebuilt from the game it was made on: Project Re-Fates
//! gives Lilith lines of her own, and so ships an English archive of
//! 10,098 sounds (the USA game's 10,080, 16 changed and 18 added). Laid
//! over the Japanese voices (the voice layer, under every mod, or the
//! Japanese game's own files), that archive put every line back in English.
//!
//! Two rules, at each game start, while the Japanese voices are in effect
//! (Voices: Japanese with a layer installed, or the Japanese game):
//!
//! - **An English sound archive that changes only voices gives way.** A
//!   mod's archive is English when it lacks the Japanese game's labels
//!   (avatar voices 4 and 5, `VOICE_PLAYER_M5_...`; Haiku Setup's own
//!   check for a Japanese dump). Compared with the English game's archive
//!   (the game's own; on the Japanese game a USA or EUR game installed
//!   beside it, else the Japanese archive's labels), if every label it adds
//!   or changes is a voice's (`VOICE_...`, `..._VOICE_...`: Re-Fates, the
//!   Lilith mod), its archive, its table beside it, and any patch to either
//!   in romfs_ext/ are left out of the RomFS, so the Japanese ones stay:
//!   the mod's new English lines aren't heard then. If it adds or changes
//!   anything else (music, sound effects: Fates Plus's ten tracks), it is
//!   laid as it is with its table, as before: its sounds play, and the
//!   voices are English while it is on. The archive and its table go
//!   together: the table's aliases name the archive's labels. A mod whose
//!   archive is Japanese (made from an undub or the Japanese game) is laid
//!   as it is, and with Voices: English every mod's archive is laid as it
//!   is.
//! - **A file the mod didn't change gives way.** A mod's file at a path the
//!   voice layer has (a clip, movie audio, a movie cue table, the table
//!   without an archive) that is the installed game's own, byte for byte
//!   or, compressed, once decompressed, was only in the files the mod was
//!   built from: it is left out too, so the layer's stays (USA and EUR).
//!
//! A mod's option `mod_sounds` (mods.toml, under `[mod.options]`) chooses
//! instead: 1 lays its sound files as they are (its own sounds, English
//! voices), 0 leaves an English archive out even when it brings other
//! sounds (the Japanese voices, without its own sounds).
//!
//! Merging a mod's own sound changes into the Japanese archive would need
//! the archive rebuilt (the sounds are renumbered, the label tree, the
//! wave archives and the groups changed): not done. The Mods screen says
//! what is left out, and the log names the mod's labels the Japanese
//! archive doesn't have (they play nothing).

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::haiku_mods::{ModInfo, Note};
use crate::settings::Voices;

/// the sound archive and its table, under sound/.
const ARCHIVE: &str = "iron15_sound.bcsar";
const TABLE: &str = "indirectsound.bin.lz";

/// a CSAR's string table: every label (sounds, banks, groups, players),
/// read from the file's header and STRG section alone.
pub fn archive_labels(path: &Path) -> Option<HashSet<String>> {
    let mut file = std::fs::File::open(path).ok()?;
    labels_with(&mut |at: u64, len: usize| {
        let mut bytes = vec![0u8; len];
        file.seek(SeekFrom::Start(at)).ok()?;
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    })
}

/// archive_labels, the archive's bytes read by read(offset, length).
fn labels_with(read: &mut dyn FnMut(u64, usize) -> Option<Vec<u8>>) -> Option<HashSet<String>> {
    let header = read(0, 0x14 + 8 * 12)?;
    if header.get(..4)? != b"CSAR" {
        return None;
    }
    let u16_at = |data: &[u8], at: usize| -> Option<usize> { Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize) };
    let u32_at = |data: &[u8], at: usize| -> Option<usize> { Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize) };
    let sections = u16_at(&header, 0x10)?.min(8);
    let (offset, size) = (0..sections).map(|i| 0x14 + i * 12).find(|&at| u16_at(&header, at) == Some(0x2000)).and_then(|at| Some((u32_at(&header, at + 4)?, u32_at(&header, at + 8)?)))?;
    if size > 64 << 20 {
        return None;
    }
    let strg = read(offset as u64, size)?;
    if strg.get(..4)? != b"STRG" {
        return None;
    }
    let body: usize = 8;
    let table = body.checked_add_signed(i32::from_le_bytes(strg.get(body + 4..body + 8)?.try_into().ok()?) as isize)?;
    let count = u32_at(&strg, table)?;
    let mut labels = HashSet::with_capacity(count);
    for i in 0..count {
        let entry = table + 4 + i * 12;
        let (at, len) = (u32_at(&strg, entry + 4)?, u32_at(&strg, entry + 8)?);
        let bytes = strg.get(table + at..table + at + len.saturating_sub(1))?;
        labels.insert(String::from_utf8_lossy(bytes).into_owned());
    }
    Some(labels)
}

/// the English game's own archive's labels (USA, EUR), from an installed
/// folder or through its RomFS.
fn game_labels(game: &Path) -> Option<HashSet<String>> {
    labels_with(&mut *game_archive(game)?)
}

/// the names in an IndirectSound table (its aliases' both sides).
fn table_names(path: &Path) -> HashSet<String> {
    let Some(data) = std::fs::read(path).ok().and_then(|bytes| zakuro_core::randomizer::rom::lz11(&bytes)) else { return HashSet::new() };
    data.split(|&byte| byte == 0).filter(|name| name.len() >= 4 && name.iter().all(|&b| b.is_ascii_graphic())).map(|name| String::from_utf8_lossy(name).into_owned()).collect()
}

/// whether an archive's labels are the Japanese game's (avatar voices 4 and
/// 5, which the USA and EUR games don't have).
pub fn japanese(labels: &HashSet<String>) -> bool {
    labels.iter().any(|label| label.starts_with("VOICE_PLAYER_M5_") || label.starts_with("VOICE_PLAYER_F5_"))
}

/// the entry of dir named name, ignoring case (mods made on Windows have
/// either), as read_dir gives its path.
fn entry_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().map(|entry| entry.path()).find(|path| path.file_name().is_some_and(|file| file.to_string_lossy().eq_ignore_ascii_case(name)))
}

/// what a mod's content folder holds of the sound archive: the archive,
/// the table beside it, and patches to either (romfs_ext/).
struct ModArchive {
    archive: PathBuf,
    others: Vec<PathBuf>,
}

fn mod_archive(content: &Path) -> Option<ModArchive> {
    let sound = entry_ci(&content.join("romfs"), "sound")?;
    let archive = entry_ci(&sound, ARCHIVE).filter(|path| path.is_file())?;
    let mut others: Vec<PathBuf> = entry_ci(&sound, TABLE).into_iter().collect();
    if let Some(ext) = entry_ci(content, "romfs_ext").and_then(|ext| entry_ci(&ext, "sound")) {
        for name in [ARCHIVE, TABLE] {
            for kind in ["ips", "bps"] {
                others.extend(entry_ci(&ext, &format!("{name}.{kind}")));
            }
        }
    }
    Some(ModArchive { archive, others })
}

/// whether the archive at path is English, cached by path, size and time
/// (the Mods screen asks at every check).
fn english(path: &Path) -> Option<bool> {
    type Key = (PathBuf, u64, Option<std::time::SystemTime>);
    static CACHE: Mutex<Option<HashMap<Key, Option<bool>>>> = Mutex::new(None);
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.len(), meta.modified().ok());
    if let Some(known) = CACHE.lock().ok().and_then(|cache| cache.as_ref()?.get(&key).copied()) {
        return known;
    }
    let answer = archive_labels(path).map(|labels| !japanese(&labels));
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_with(HashMap::new).insert(key, answer);
    }
    answer
}

/// the game's own file at a RomFS path (lower case, / separated): from an
/// installed folder's romfs/ (a path found ignoring case), else through
/// its RomFS (fanpatch's game_files).
fn game_file(game: &Path) -> Box<dyn Fn(&str) -> Option<Vec<u8>>> {
    let folder = game.join("romfs");
    if folder.is_dir() {
        return Box::new(move |path: &str| {
            let mut at = folder.clone();
            for part in path.split('/') {
                at = entry_ci(&at, part)?;
            }
            std::fs::read(at).ok()
        });
    }
    let rom = zakuro_fs::Title::load(game).ok().and_then(|title| zakuro_core::randomizer::rom::Rom::of(&title));
    Box::new(move |path: &str| rom.as_ref()?.read(path))
}

/// whether a mod's file is the game's: the same bytes, or for a compressed
/// file (.lz) the same once decompressed (Abyssal Bloodline's and Fates
/// Plus's IndirectSound.bin.lz are the game's table compressed again).
fn same(rel: &str, mine: &[u8], game: &[u8]) -> bool {
    if mine == game {
        return true;
    }
    rel.ends_with(".lz") && {
        let lz11 = zakuro_core::randomizer::rom::lz11;
        lz11(mine).zip(lz11(game)).is_some_and(|(mine, game)| mine == game)
    }
}

/// a folder's files under it, as (path from it lower case / separated, host path).
fn files_under(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            let rel = rel.to_string_lossy().replace('\\', "/").to_lowercase();
            out.push((rel, path));
        }
    }
}

/// the voices in effect for the game starting: Japanese on the Japanese
/// game, else the voice layer's language (haiku_voices::lay ran).
fn japanese_in_effect() -> bool {
    zakuro_core::region::is_jpn() || crate::haiku_voices::running() == Voices::Japanese
}

// ---- what a mod's English archive changes -----------------------------------

/// reads length bytes of an archive at an offset.
type Reader = Box<dyn FnMut(u64, usize) -> Option<Vec<u8>>>;

fn u16_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// a reference at at: its type, and where it points (an offset from base;
/// -1 for none).
fn reference(data: &[u8], base: usize, at: usize) -> Option<(usize, usize)> {
    let offset = i32::from_le_bytes(data.get(at + 4..at + 8)?.try_into().ok()?);
    if offset == -1 {
        return None;
    }
    Some((u16_at(data, at)?, base.checked_add_signed(offset as isize)?))
}

/// the archive at path, read by offset.
fn file_reader(path: &Path) -> Option<Reader> {
    let mut file = std::fs::File::open(path).ok()?;
    Some(Box::new(move |at: u64, len: usize| {
        let mut bytes = vec![0u8; len];
        file.seek(SeekFrom::Start(at)).ok()?;
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }))
}

/// the game's own archive: from an installed folder, or through its RomFS.
fn game_archive(game: &Path) -> Option<Reader> {
    if let Some(path) = entry_ci(&game.join("romfs"), "sound").and_then(|sound| entry_ci(&sound, ARCHIVE)) {
        return file_reader(&path);
    }
    if !game.exists() {
        return None;
    }
    let title = zakuro_fs::Title::load(game).ok()?;
    let rom = zakuro_core::randomizer::rom::Rom::of(&title)?;
    Some(Box::new(move |at: u64, len: usize| rom.read_part("sound/IRON15_sound.bcsar", at, len).filter(|bytes| bytes.len() == len)))
}

/// a file of an archive, as its info says.
#[derive(PartialEq)]
enum Part {
    /// in the archive: where its bytes are, and how many.
    Inside(u64, usize),
    /// a file of its own (a stream), by path.
    Outside(String),
    None,
}

/// what the comparison reads of a CSAR: its labels and their items (the
/// string tree), its info section, and where its files' bytes start; the
/// files' bytes are read when compared.
struct Csar {
    names: HashMap<String, u32>,
    info: Vec<u8>,
    refs: HashMap<usize, usize>,
    files: u64,
    read: Reader,
}

impl Csar {
    fn open(mut read: Reader) -> Option<Csar> {
        let header = read(0, 0x14 + 8 * 12)?;
        if header.get(..4)? != b"CSAR" {
            return None;
        }
        let mut sections = HashMap::new();
        for i in 0..u16_at(&header, 0x10)?.min(8) {
            let at = 0x14 + i * 12;
            sections.insert(u16_at(&header, at)?, (u32_at(&header, at + 4)? as u64, u32_at(&header, at + 8)?));
        }
        let section = |read: &mut Reader, id: usize, magic: &[u8]| -> Option<Vec<u8>> {
            let &(at, size) = sections.get(&id)?;
            let bytes = (size <= 64 << 20).then(|| read(at, size)).flatten()?;
            (bytes.get(..4)? == magic).then_some(bytes)
        };
        let strg = section(&mut read, 0x2000, b"STRG")?;
        let info = section(&mut read, 0x2001, b"INFO")?;
        let files = sections.get(&0x2002)?.0 + 8;
        let body = 8;
        // the string table, then the tree's leaves: label -> item
        let (mut table, mut tree) = (None, None);
        for i in 0..2 {
            match reference(&strg, body, body + i * 8) {
                Some((0x2400, at)) => table = Some(at),
                Some((0x2401, at)) => tree = Some(at),
                _ => {}
            }
        }
        let (table, tree) = (table?, tree?);
        let mut strings = Vec::new();
        for i in 0..u32_at(&strg, table)? {
            let entry = table + 4 + i * 12;
            let (at, len) = (u32_at(&strg, entry + 4)?, u32_at(&strg, entry + 8)?);
            strings.push(String::from_utf8_lossy(strg.get(table + at..table + at + len.saturating_sub(1))?).into_owned());
        }
        let mut names = HashMap::with_capacity(strings.len());
        for i in 0..u32_at(&strg, tree + 4)? {
            let node = tree + 8 + i * 0x14;
            if u16_at(&strg, node)? & 1 != 0 {
                if let Some(name) = strings.get(u32_at(&strg, node + 12)?) {
                    names.insert(name.clone(), u32_at(&strg, node + 16)? as u32);
                }
            }
        }
        let mut refs = HashMap::new();
        for i in 0..8 {
            if let Some((kind, at)) = reference(&info, body, body + i * 8) {
                refs.insert(kind, at);
            }
        }
        Some(Csar { names, info, refs, files, read })
    }

    /// entry index of an info table (0x2100 sounds, 0x2101 banks, 0x2103
    /// wave archives, 0x2104 sound groups, 0x2106 files).
    fn entry(&self, table: usize, index: usize) -> Option<usize> {
        let base = *self.refs.get(&table)?;
        if index >= u32_at(&self.info, base)? {
            return None;
        }
        reference(&self.info, base, base + 4 + index * 8).map(|(_, at)| at)
    }

    /// the files an item (a sound, a bank, a wave archive, a sound group) uses.
    fn files_of(&self, item: u32) -> Option<Vec<usize>> {
        let index = (item & 0xFF_FFFF) as usize;
        let table = match item >> 24 {
            1 => 0x2100,
            3 => 0x2101,
            5 => 0x2103,
            2 => {
                let at = self.entry(0x2104, index)?;
                let (_, list) = reference(&self.info, at, at + 8)?;
                return (0..u32_at(&self.info, list)?).map(|i| u32_at(&self.info, list + 4 + i * 4)).collect();
            }
            _ => return Some(Vec::new()),
        };
        Some(vec![u32_at(&self.info, self.entry(table, index)?)?])
    }

    /// a sound's player, volume and kind (stream, wave sound, sequence).
    fn sound(&self, item: u32) -> Option<(usize, u8, usize)> {
        let at = self.entry(0x2100, (item & 0xFF_FFFF) as usize)?;
        Some((u32_at(&self.info, at + 4)?, *self.info.get(at + 8)?, u16_at(&self.info, at + 0xC)?))
    }

    fn part(&self, index: usize) -> Option<Part> {
        let at = self.entry(0x2106, index)?;
        Some(match reference(&self.info, at, at) {
            Some((0x220C, inside)) => match i32::from_le_bytes(self.info.get(inside + 4..inside + 8)?.try_into().ok()?) {
                -1 => Part::None,
                offset => Part::Inside(self.files.checked_add_signed(offset as i64)?, u32_at(&self.info, inside + 8)?),
            },
            Some((0x220D, outside)) => {
                let name = self.info.get(outside..)?;
                Part::Outside(String::from_utf8_lossy(&name[..name.iter().position(|&b| b == 0)?]).to_lowercase())
            }
            _ => Part::None,
        })
    }

    /// the players, by item.
    fn players(&self) -> HashMap<u32, &str> {
        self.names.iter().filter(|(_, &item)| item >> 24 == 4).map(|(name, &item)| (item, name.as_str())).collect()
    }
}

/// whether a label is a voice's (its sound, its wave archive): VOICE_...,
/// or ..._VOICE_... (WARC_VOICE_LILITH).
fn voice(label: &str) -> bool {
    label.starts_with("VOICE_") || label.contains("_VOICE_")
}

/// the labels the USA and EUR archives have and the Japanese one doesn't
/// besides voices: movie audio split by avatar (chapters 4 and 6).
fn english_only(label: &str) -> bool {
    let Some(rest) = label.strip_prefix("STRM_MOV_") else { return false };
    let split = |cut: &str, bodies: &[&str]| rest.strip_prefix(cut).is_some_and(|tail| bodies.contains(&tail));
    split("S04_2520_", &["F1", "F2", "F3", "M1", "M2", "M3"])
        || split("S04_3660_", &["F1", "F2", "F3", "M1", "M2", "M3"])
        || split("S04_4800_", &["F1", "F2", "F3", "M1", "M2", "M3"])
        || split("S06_0420_", &["F", "M"])
        || split("S06_0600_", &["F", "M"])
}

/// whether part a of one archive and part b of another are the same file.
fn same_part(one: &mut Csar, a: usize, other: &mut Csar, b: usize) -> bool {
    match (one.part(a), other.part(b)) {
        (Some(Part::Inside(at, size)), Some(Part::Inside(other_at, other_size))) if size == other_size => {
            const CHUNK: usize = 1 << 20;
            (0..size).step_by(CHUNK).all(|done| {
                let len = CHUNK.min(size - done);
                (one.read)(at + done as u64, len).zip((other.read)(other_at + done as u64, len)).is_some_and(|(x, y)| x == y)
            })
        }
        (Some(x), Some(y)) => !matches!(x, Part::Inside(..)) && x == y,
        _ => false,
    }
}

/// the labels besides voices (music, sound effects) a mod's archive adds
/// or changes against the English game's archive: a label it has that the
/// game's lacks, or whose files, player, volume or kind differ. Groups and
/// players aren't counted (a group's file list changes with any added
/// sound).
fn compare(theirs: &mut Csar, game: &mut Csar) -> Vec<String> {
    let names: Vec<(String, u32)> = theirs.names.iter().filter(|(name, item)| !voice(name) && !matches!(**item >> 24, 4 | 6)).map(|(name, &item)| (name.clone(), item)).collect();
    let (their_players, game_players): (HashMap<u32, String>, HashMap<u32, String>) = (
        theirs.players().into_iter().map(|(item, name)| (item, name.to_owned())).collect(),
        game.players().into_iter().map(|(item, name)| (item, name.to_owned())).collect(),
    );
    let mut known: HashMap<(usize, usize), bool> = HashMap::new();
    let mut out = Vec::new();
    for (name, item) in names {
        let Some(&other) = game.names.get(&name) else {
            out.push(name);
            continue;
        };
        let mut changed = || -> Option<bool> {
            if item >> 24 != other >> 24 {
                return Some(true);
            }
            let (mine, its) = (theirs.files_of(item)?, game.files_of(other)?);
            if mine.len() != its.len() {
                return Some(true);
            }
            for (a, b) in mine.into_iter().zip(its) {
                let same = match known.get(&(a, b)) {
                    Some(&same) => same,
                    None => {
                        let same = same_part(theirs, a, game, b);
                        known.insert((a, b), same);
                        same
                    }
                };
                if !same {
                    return Some(true);
                }
            }
            if item >> 24 == 1 {
                let ((player, volume, kind), (its_player, its_volume, its_kind)) = (theirs.sound(item)?, game.sound(other)?);
                let player_name = |players: &HashMap<u32, String>, player: usize| players.get(&(player as u32)).cloned();
                return Some(player_name(&their_players, player) != player_name(&game_players, its_player) || volume != its_volume || kind != its_kind);
            }
            Some(false)
        };
        if changed().unwrap_or(true) {
            out.push(name);
        }
    }
    out.sort();
    out
}

/// the English game's archive a mod's is compared with: the game's own
/// (USA, EUR), or on the Japanese game a USA or EUR game installed beside
/// it (games\USA, games\EUR).
fn english_game(game: Option<&Path>) -> Option<Csar> {
    let candidates: Vec<PathBuf> = if zakuro_core::region::is_jpn() {
        let games = crate::haiku_mods::home().join("games");
        ["USA", "EUR"].iter().map(|version| games.join(version).join("data")).collect()
    } else {
        game.map(Path::to_path_buf).into_iter().collect()
    };
    candidates.iter().filter_map(|game| Csar::open(game_archive(game)?)).find(|csar| !csar.names.keys().any(|name| name.starts_with("VOICE_PLAYER_M5_") || name.starts_with("VOICE_PLAYER_F5_")))
}

/// what a mod's English archive changes besides voices (compare), cached
/// by path, size and time (the Mods screen asks at every check). Without
/// an English game to compare with (the Japanese game alone), the labels
/// it adds to the Japanese archive's, besides voices and english_only's:
/// changed sounds aren't seen then. None: it can't be read.
fn others(archive: &Path, game: Option<&Path>) -> Option<Vec<String>> {
    type Key = (PathBuf, u64, Option<std::time::SystemTime>, Option<PathBuf>);
    static CACHE: Mutex<Option<HashMap<Key, Option<Vec<String>>>>> = Mutex::new(None);
    let meta = std::fs::metadata(archive).ok()?;
    let key = (archive.to_path_buf(), meta.len(), meta.modified().ok(), game.map(Path::to_path_buf));
    if let Some(known) = CACHE.lock().ok().and_then(|cache| cache.as_ref()?.get(&key).cloned()) {
        return known;
    }
    let started = std::time::Instant::now();
    let answer = (|| {
        let mut theirs = Csar::open(file_reader(archive)?)?;
        if let Some(mut english) = english_game(game) {
            return Some(compare(&mut theirs, &mut english));
        }
        let japanese = labels_with(&mut *game_archive(game.filter(|_| zakuro_core::region::is_jpn())?)?)?;
        let mut added: Vec<String> = theirs.names.iter().filter(|(name, item)| !voice(name) && !matches!(**item >> 24, 4 | 6) && !japanese.contains(*name) && !english_only(name)).map(|(name, _)| name.clone()).collect();
        added.sort();
        Some(added)
    })();
    if let Some(others) = &answer {
        log::info!("voices: {}'s sound archive compared with the game's in {} ms: {} sounds of its own besides voices", archive.display(), started.elapsed().as_millis(), others.len());
    }
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_with(HashMap::new).insert(key, answer.clone());
    }
    answer
}

/// a list of labels for the log and the Mods screen: the first few.
fn some(labels: &[String], most: usize) -> String {
    let mut text = labels.iter().take(most).map(String::as_str).collect::<Vec<_>>().join(", ");
    if labels.len() > most {
        text.push_str(", ...");
    }
    text
}

// ---- the rules ----------------------------------------------------------------

/// the mod's option (mods.toml, `[mod.options]`) that chooses for its
/// sound archive while the Japanese voices are in effect: 1 lays it as it
/// is (its own sounds, English voices), 0 leaves an English one out (the
/// Japanese voices, without its own sounds); unset, Haiku chooses (the
/// rules above).
pub const OPTION: &str = "mod_sounds";

/// the mods whose option chooses: their content folders.
#[derive(Default)]
pub struct Chosen {
    /// mod_sounds = 1
    pub keep: Vec<PathBuf>,
    /// mod_sounds = 0
    pub leave: Vec<PathBuf>,
}

pub fn chosen(list: &crate::haiku_mods::ModList) -> Chosen {
    let mut chosen = Chosen::default();
    for (index, info) in list.mods.iter().enumerate() {
        let options = list.options_of(index);
        match options.get(OPTION).copied() {
            Some(0) => chosen.leave.extend(crate::haiku_fanpatch::content_dirs(info, &options)),
            Some(_) => chosen.keep.extend(crate::haiku_fanpatch::content_dirs(info, &options)),
            None => {}
        }
    }
    chosen
}

/// at each game start, after the voice layer and every mod are in the
/// list: which of the mods' files the RomFS leaves out (the rules above),
/// handed to the file layer.
pub fn decide(mods: &[PathBuf], game: &Path, chosen: &Chosen) {
    let mut skipped: Vec<PathBuf> = Vec::new();
    if japanese_in_effect() {
        let started = std::time::Instant::now();
        let layer = (!zakuro_core::region::is_jpn()).then(|| crate::haiku_voices::installed(Some(game))).flatten();
        let ours: Vec<PathBuf> = layer.iter().cloned().chain(layer.as_deref().and_then(crate::haiku_voices::installed_dlc)).chain(crate::haiku_builtin::content_dirs()).collect();
        // the archive kept: the layer's, or the Japanese game's own
        let kept = match &layer {
            Some(layer) => entry_ci(&layer.join("romfs").join("sound"), ARCHIVE),
            None => entry_ci(&game.join("romfs"), "sound").and_then(|sound| entry_ci(&sound, ARCHIVE)),
        };
        let kept_table = match &layer {
            Some(layer) => entry_ci(&layer.join("romfs").join("sound"), TABLE),
            None => entry_ci(&game.join("romfs"), "sound").and_then(|sound| entry_ci(&sound, TABLE)),
        };
        let mut kept_labels: Option<Option<HashSet<String>>> = None;
        let mut english_labels: Option<Option<HashSet<String>>> = None;
        let mut layer_files: Option<HashSet<String>> = None;
        let mut base: Option<Box<dyn Fn(&str) -> Option<Vec<u8>>>> = None;
        for content in mods.iter().filter(|dir| !ours.contains(dir)) {
            if chosen.keep.contains(content) {
                if mod_archive(content).is_some() {
                    log::info!("voices: {} has {OPTION} = 1: its sound files are laid as they are", content.display());
                }
                continue;
            }
            // an English archive and its table
            let mut companions: Vec<PathBuf> = Vec::new();
            if let Some(found) = mod_archive(content) {
                let names: Vec<String> = std::iter::once(&found.archive).chain(found.others.iter()).map(|path| path.strip_prefix(content).unwrap_or(path).display().to_string()).collect();
                match english(&found.archive) {
                    Some(true) => {
                        // its sounds besides voices: kept, unless mod_sounds = 0
                        let leave = chosen.leave.contains(content);
                        let sounds = if leave { None } else { Some(others(&found.archive, Some(game))) };
                        match sounds {
                            Some(Some(others)) if !others.is_empty() => {
                                log::info!(
                                    "voices: {} gives an English sound archive with {} sounds of its own besides voices ({}); laid as it is with its table ({}), so the voices are English while it is on ({OPTION} = 0 in mods.toml leaves it out for the Japanese voices)",
                                    content.display(),
                                    others.len(),
                                    some(&others, 8),
                                    names.join(", ")
                                );
                                companions.push(found.archive);
                                companions.extend(found.others);
                            }
                            Some(None) => {
                                log::warn!("voices: {}'s sound archive can't be compared with the game's; laid as it is with its table, so the voices are English while it is on", content.display());
                                companions.push(found.archive);
                                companions.extend(found.others);
                            }
                            _ => {
                                // its own labels (those the English game lacks, when
                                // the English game is the one installed) that the
                                // Japanese archive and its table don't name
                                let theirs = archive_labels(&found.archive).unwrap_or_default();
                                let kept_set = kept_labels.get_or_insert_with(|| {
                                    let mut names = kept.as_deref().and_then(archive_labels)?;
                                    names.extend(kept_table.as_deref().map(table_names).unwrap_or_default());
                                    Some(names)
                                });
                                let english_game = english_labels.get_or_insert_with(|| layer.as_ref().and_then(|_| game_labels(game)));
                                let mut lost: Vec<String> = kept_set
                                    .as_ref()
                                    .map(|kept| theirs.iter().filter(|label| !kept.contains(*label) && !english_game.as_ref().is_some_and(|game| game.contains(*label))).cloned().collect())
                                    .unwrap_or_default();
                                lost.sort();
                                log::info!(
                                    "voices: {} gives an English sound archive{}; the Japanese voices are in effect, so it is left out with its table ({}){}",
                                    content.display(),
                                    if leave { format!(" and has {OPTION} = 0") } else { String::from(" that changes only voices") },
                                    names.join(", "),
                                    match kept_set {
                                        Some(_) if lost.is_empty() => String::from("; the Japanese archive has every label of its own"),
                                        Some(_) => format!(
                                            "; {} of its{} labels aren't in the Japanese archive or its table and play nothing: {}",
                                            lost.len(),
                                            if english_game.is_some() { " own" } else { "" },
                                            some(&lost, 8)
                                        ),
                                        None => String::new(),
                                    }
                                );
                                skipped.push(found.archive);
                                skipped.extend(found.others);
                            }
                        }
                    }
                    Some(false) => log::info!("voices: {} gives a Japanese sound archive, laid as it is", content.display()),
                    None => log::warn!("voices: {}'s sound archive can't be read; laid as it is", found.archive.display()),
                }
            }
            // the layer's other files the mod has as the game has them (not
            // the table of an archive laid: they go together)
            let Some(layer) = &layer else { continue };
            let wanted = layer_files.get_or_insert_with(|| {
                let mut files = Vec::new();
                files_under(&layer.join("romfs"), &layer.join("romfs"), &mut files);
                files.into_iter().map(|(rel, _)| rel).filter(|rel| !rel.ends_with(ARCHIVE)).collect()
            });
            let romfs = content.join("romfs");
            let mut theirs = Vec::new();
            for top in ["sound", "movie"] {
                if let Some(dir) = entry_ci(&romfs, top) {
                    files_under(&romfs, &dir, &mut theirs);
                }
            }
            let mut stock = 0usize;
            for (rel, path) in theirs.into_iter().filter(|(rel, path)| wanted.contains(rel) && !companions.contains(path)) {
                let read = base.get_or_insert_with(|| game_file(game));
                let unchanged = std::fs::read(&path).ok().zip(read(&rel)).is_some_and(|(mine, game)| same(&rel, &mine, &game));
                if unchanged && !skipped.contains(&path) {
                    skipped.push(path);
                    stock += 1;
                }
            }
            if stock > 0 {
                log::info!("voices: {} has {stock} sound files as the game has them (English); left out, so the Japanese voice layer's stay", content.display());
            }
        }
        log::info!("voices: {} of the mods' files left out for the Japanese voices, decided in {} ms", skipped.len(), started.elapsed().as_millis());
    }
    zakuro_fs::layered::set_skipped(skipped);
}

/// the Mods screen's note for a mod with an English sound archive, when
/// the Japanese voices can be in effect (a voice layer, or the Japanese game).
pub fn notes(info: &ModInfo, options: &std::collections::BTreeMap<String, i64>) -> Vec<Note> {
    let Some(found) = info.content.as_deref().and_then(mod_archive) else { return Vec::new() };
    if english(&found.archive) != Some(true) {
        return Vec::new();
    }
    let jpn = zakuro_core::region::is_jpn();
    if !jpn && !crate::haiku_voices::available() {
        return Vec::new();
    }
    const IS: &str = "Its sound archive (sound/IRON15_sound.bcsar) is English";
    let with = if jpn { "" } else { " with Voices: Japanese" };
    let text = match options.get(OPTION).copied() {
        Some(0) => format!("{IS}, and {OPTION} = 0 in mods.toml leaves it out{with}: the Japanese voices stay, and its own sound changes aren't heard."),
        Some(_) => format!("{IS}, and {OPTION} = 1 in mods.toml uses it: the voices are English while it is on."),
        None => match others(&found.archive, crate::haiku_voices::last_game().as_deref()) {
            Some(others) if others.is_empty() => {
                if jpn {
                    format!("{IS} and changes only voices. The Japanese game keeps its own Japanese voices, so its own voice changes aren't heard; {OPTION} = 1 in mods.toml uses its archive anyway.")
                } else {
                    format!("{IS} and changes only voices. With Voices: Japanese, Haiku keeps the Japanese voices and leaves the archive out; its own voice changes play with Voices: English (or {OPTION} = 1 in mods.toml).")
                }
            }
            Some(others) => format!(
                "{IS} and brings {} sounds of its own besides voices ({}), so Haiku uses it: the voices are English{with} while it is on. {OPTION} = 0 in mods.toml keeps the Japanese voices instead, without its own sounds.",
                others.len(),
                some(&others, 3)
            ),
            // not compared yet (no game started) or not readable
            None => format!("{IS}. Haiku leaves it out{with} if it changes only voices, and keeps it (English voices) if it brings other sounds; {OPTION} = 0 or 1 in mods.toml chooses."),
        },
    };
    vec![Note { warning: false, text }]
}
