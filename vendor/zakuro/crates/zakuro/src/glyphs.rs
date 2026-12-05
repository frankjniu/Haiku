//! input: the game's own 3DS button pictures (A/B/X/Y/L/R/START in its UI
//! atlas, the bouncing A of message boxes) swapped at run time for Xbox,
//! PlayStation or keyboard versions drawn in the same style, following the
//! glyph set (`pc.glyphs`, Auto = the device used last).
//!
//! The pictures are Citra-format texture-pack files in
//! `assets/glyphs/<set>/` (made by `dev/glyphs/make_glyphs.py` from the
//! game's textures), keyed by the hash of the texture each replaces. They
//! are put over the player's own texture pack, if any, with
//! `Pack::merged`, and the merged pack is handed to the GPU when the set
//! changes. The Nintendo set is the game's own art: no pictures.
//!
//! xboxglyphs: each picture shows the button that does that 3DS button's
//! job on the device in use: the set's files show the default bindings
//! under the family's own layout (Xbox A on the 3DS A), and when the
//! layout (`pc.button_layout`) or the player's bindings put a 3DS button
//! elsewhere (positional on an Xbox pad: the 3DS A on Xbox B), the pictures
//! are drawn again for it (`glyph_art`), from the same resolution
//! `input_api::prompt_name` names them by. Drawn once per layout and
//! bindings, when the game first shows them, on a texture-pack reader
//! thread (never on the game's), and kept for a switch back.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use zakuro_core::System;
use zakuro_gpu::pack::Pack;

use crate::controls::{GlyphLabel, GlyphSet};
use crate::glyph_art::{self, Labels};

#[derive(Default)]
pub struct Glyphs {
    /// the set and labels drawn now, none before the first apply of a game.
    applied: Option<(GlyphSet, [GlyphLabel; 7])>,
    /// the player's own pack for this game, opened once.
    base: Option<Option<Arc<Pack>>>,
    /// each set's pictures, opened once.
    sets: HashMap<GlyphSet, Option<Arc<Pack>>>,
    /// xboxglyphs: the pictures drawn for other labels, by set and labels.
    drawn: HashMap<(GlyphSet, [GlyphLabel; 7]), Option<Arc<Pack>>>,
    /// mods: the texture packs of the mods turned on, in load order, merged
    /// over the player's own pack (a later mod's picture wins) and under
    /// the glyphs.
    pub mod_textures: Vec<PathBuf>,
}

/// the folder the glyph sets are in: assets/glyphs beside the program.
fn root() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.join("assets").join("glyphs");
    if beside.is_dir() {
        return Some(beside);
    }
    let root = std::env::var_os("FATES_ROOT").map(|root| PathBuf::from(root).join("assets").join("glyphs"))?;
    root.is_dir().then_some(root)
}

/// FATES_GLYPHS=nintendo|xbox|playstation|keyboard forces a set, for tests.
pub fn forced() -> Option<GlyphSet> {
    match std::env::var("FATES_GLYPHS").ok()?.to_ascii_lowercase().as_str() {
        "nintendo" => Some(GlyphSet::Nintendo),
        "xbox" => Some(GlyphSet::Xbox),
        "playstation" | "ps" => Some(GlyphSet::PlayStation),
        "keyboard" => Some(GlyphSet::Keyboard),
        _ => None,
    }
}

pub fn folder_name(set: GlyphSet) -> &'static str {
    match set {
        GlyphSet::Nintendo => "nintendo",
        GlyphSet::Xbox => "xbox",
        GlyphSet::PlayStation => "playstation",
        GlyphSet::Keyboard => "keyboard",
    }
}

/// xboxglyphs: the set in use (FATES_GLYPHS, or pc.glyphs resolved) and
/// what its pictures show now, for `Glyphs::apply`.
pub fn current() -> (GlyphSet, [GlyphLabel; 7]) {
    let set = forced().unwrap_or_else(crate::input_api::glyph_set);
    (set, crate::input_api::glyph_labels(set))
}

/// xboxglyphs: labels for a log line, "A=B B=A X=Y Y=X" for the buttons
/// that show another's.
fn describe(labels: &Labels) -> String {
    let names = ["A", "B", "X", "Y", "L", "R", "START"];
    let name = |label: GlyphLabel| match label {
        GlyphLabel::Pad(family, button) => button.name(family).to_owned(),
        GlyphLabel::Key(key) => crate::controls::key_name(key),
        GlyphLabel::Unbound => "-".into(),
    };
    (0..7).filter(|&i| labels.now[i] != labels.home[i]).map(|i| format!("{}={}", names[i], name(labels.now[i]))).collect::<Vec<_>>().join(" ")
}

/// xboxglyphs: a pack of `set`'s pictures drawn for `labels`: each of the
/// set's files (the game's own for the Nintendo set) made in memory, when
/// it is first drawn, from the game's art in assets/glyphs/source.
fn drawn_pack(root: &Path, set_pack: Option<&Pack>, labels: Labels) -> Option<Pack> {
    let source_dir = root.join("source");
    // the Nintendo set has no files: the game's own textures are its
    let source_pack;
    let template = match set_pack {
        Some(pack) => pack,
        None => {
            source_pack = Pack::open(&source_dir)?;
            &source_pack
        }
    };
    let assets = root.parent()?.to_path_buf();
    let font: Arc<OnceLock<Option<Arc<glyph_art::Font>>>> = Arc::default();
    let dump = std::env::var_os("FATES_GLYPHS_DUMP").map(PathBuf::from);
    let own = set_pack.is_some();
    Some(template.remade(|_, path| {
        let name = path.file_name()?.to_owned();
        let source = source_dir.join(&name);
        // the UI atlas (512x256) or the message boxes' coin (32x32)
        let coin = name.to_string_lossy().starts_with("tex1_32x32_");
        let atlas = name.to_string_lossy().starts_with("tex1_512x256_");
        if !(coin || atlas) || !source.is_file() {
            return None;
        }
        let set_file = own.then(|| path.to_path_buf());
        let (assets, font, dump) = (assets.clone(), font.clone(), dump.clone());
        let shown = PathBuf::from(format!("{} (drawn for {})", path.display(), describe(&labels)));
        let make: zakuro_gpu::pack::Make = Arc::new(move || {
            let started = std::time::Instant::now();
            let art = glyph_art::Rgba::open(&source).ok_or_else(|| format!("{} can't be read", source.display()))?;
            let pristine = glyph_art::up(&art);
            let own = set_file.as_deref().and_then(glyph_art::Rgba::open);
            let font = font.get_or_init(|| glyph_art::Font::open(&assets).map(Arc::new)).clone().ok_or("no System_L font in assets/font")?;
            let picture = if coin { glyph_art::compose_coin(&pristine, own.as_ref(), &labels, &font) } else { glyph_art::compose_atlas(&pristine, own.as_ref(), &labels, &font) };
            log::info!("input: button glyphs drawn for {} in {} ms: {}", describe(&labels), started.elapsed().as_millis(), source.file_name().unwrap_or_default().to_string_lossy());
            if let Some(dir) = &dump {
                let _ = std::fs::create_dir_all(dir);
                let file = dir.join(source.file_name().unwrap_or_default());
                if let Err(error) = image::save_buffer(&file, &picture.px, picture.w as u32, picture.h as u32, image::ColorType::Rgba8) {
                    log::warn!("input: FATES_GLYPHS_DUMP {}: {error}", file.display());
                }
            }
            Ok((picture.w as u32, picture.h as u32, picture.px))
        });
        Some((shown, make))
    }))
}

impl Glyphs {
    /// a new game: its own pack is opened again on the next apply.
    pub fn reset(&mut self) {
        self.applied = None;
        self.base = None;
    }

    /// draws `set`'s pictures from now on, showing `labels` (what each
    /// button is on: `current()`), when they are not drawn already.
    pub fn apply(&mut self, (set, labels): (GlyphSet, [GlyphLabel; 7]), system: &mut System, data_dir: Option<&Path>, texture_packs: bool) {
        if self.applied == Some((set, labels)) {
            return;
        }
        let first = self.applied.is_none();
        self.applied = Some((set, labels));
        let mod_textures = &self.mod_textures;
        let base = self
            .base
            .get_or_insert_with(|| {
                if !texture_packs {
                    return None;
                }
                let program_id = system.title.as_ref()?.program_id();
                let dir = data_dir.map(|data_dir| zakuro_core::mods::textures(data_dir, program_id));
                let mut pack = dir.and_then(|dir| Pack::open(&dir));
                // mods: each mod's pack over the ones before it
                for dir in mod_textures {
                    if let Some(over) = Pack::open(dir) {
                        log::info!("mods: the texture pack in {}, {} pictures", dir.display(), over.len());
                        pack = Some(Pack::merged(pack.as_ref(), &over));
                    }
                }
                pack.map(Arc::new)
            })
            .clone();
        let own = self
            .sets
            .entry(set)
            .or_insert_with(|| {
                let dir = root()?.join(folder_name(set));
                let pack = Pack::open(&dir).map(Arc::new);
                if pack.is_none() && set != GlyphSet::Nintendo {
                    log::warn!("input: no {} glyph pictures in {}", folder_name(set), dir.display());
                }
                pack
            })
            .clone();
        // xboxglyphs: the set's own pictures, or drawn for these labels
        let labels = Labels { now: labels, home: set.home() };
        let overlay = if labels.is_home() || (own.is_none() && set != GlyphSet::Nintendo) {
            own
        } else {
            self.drawn
                .entry((set, labels.now))
                .or_insert_with(|| {
                    let pack = root().and_then(|root| drawn_pack(&root, own.as_deref(), labels)).map(Arc::new);
                    log::info!("input: button glyphs to draw for {}: {}", describe(&labels), if pack.is_some() { "when shown" } else { "no game art in assets/glyphs/source" });
                    pack
                })
                .clone()
        };
        let pack = match (&base, overlay) {
            (_, Some(overlay)) => Some(Arc::new(Pack::merged(base.as_deref(), &overlay))),
            (Some(base), None) => Some(base.clone()),
            (None, None) => None,
        };
        // nothing changes for a game with no pack starting on the game's own
        // pictures, so its textures are not decoded again for nothing
        if first && pack.is_none() {
            return;
        }
        let pictures = pack.as_ref().map_or(0, |pack| pack.len());
        let drawn = system.gpu.set_texture_pack(pack);
        log::info!(
            "input: button glyphs now {}{} ({pictures} pictures{})",
            folder_name(set),
            if labels.is_home() { String::new() } else { format!(", {}", describe(&labels)) },
            if drawn || pictures == 0 { "" } else { ", not drawn: the 3D is not on the GPU" }
        );
    }
}
