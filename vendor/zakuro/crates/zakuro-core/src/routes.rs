//! rev7 (GitHub #30): the routes the game treats as downloadable content.
//!
//! The game asks which routes it owns through `ContentsUtil` (its own code):
//! a table gives each route a DLC content index, 0 meaning "on the game
//! card", and a route with an index is owned when that content of the
//! game's DLC title is owned (the route choice at Chapter 6 offers it) and
//! on the device (`ContentsUtil::IsOnDeviceRoute`, which the purchase
//! sequence `link::ec::pcsroute` checks before Chapter 7: if it says no, the
//! game asks to connect to the eShop and goes back to the title).
//!
//! - USA and EUR Special Edition: every route is 0, on the card.
//! - Japanese Special Edition (Fire Emblem if, 000400000012DE00): Birthright
//!   and Conquest are 0; Revelation (透魔) is content 0004 of the Japanese
//!   DLC 0004008C0012DC00, the copy Special Edition owners got. Content 0003
//!   is the same route as the single-route cartridges sell it: the same
//!   files (the user's DLC: byte for byte the same RomFS).
//!
//! What Haiku answers (`services::misc::write_content_info`): a content is
//! owned and on the device when the DLC holds it. When the Japanese DLC
//! holds Revelation only as content 0003 (a DLC bought for a single-route
//! cartridge), content 0004 is served from it here, so the Special Edition
//! plays the route the DLC really has. A DLC without either has no
//! Revelation, and the game behaves as on a console without it: the route
//! choice offers two routes.

use zakuro_fs::Dlc;

/// the Japanese Special Edition
pub const JPN_SPECIAL_EDITION: u64 = 0x0004_0000_0012_DE00;
/// the Japanese DLC, for every Japanese edition
pub const JPN_DLC: u64 = 0x0004_008C_0012_DC00;
/// Revelation for the Special Edition (ContentsUtil's table on that build)
pub const REVELATION_SE: u16 = 0x0004;
/// Revelation as the single-route cartridges buy it
pub const REVELATION: u16 = 0x0003;

/// whether the DLC holds a content (its data is there to read).
pub fn holds(dlc: &Dlc, index: u16) -> bool {
    dlc.contents.iter().any(|content| content.index == index && content.offset.is_some())
}

/// the Japanese Special Edition's Revelation from content 0003 when its DLC
/// lacks content 0004. Called after the mods are laid over the DLC, so the
/// served copy has them too. Nothing changes for any other game or DLC.
pub fn fill_in(program_id: u64, dlc: &mut [Dlc]) {
    if program_id != JPN_SPECIAL_EDITION {
        return;
    }
    for dlc in dlc.iter_mut().filter(|dlc| dlc.title_id == JPN_DLC) {
        if holds(dlc, REVELATION_SE) {
            log::info!("routes: Revelation is DLC content 0004 (the Special Edition's)");
            continue;
        }
        if !holds(dlc, REVELATION) {
            log::warn!("routes: the DLC holds no Revelation (content 0003 or 0004): the route choice offers two routes");
            continue;
        }
        let Some(source) = dlc.contents.iter().find(|content| content.index == REVELATION).copied() else { continue };
        match dlc.contents.iter_mut().find(|content| content.index == REVELATION_SE) {
            Some(content) => content.offset = source.offset,
            None => {
                let at = dlc.contents.iter().position(|content| content.index > REVELATION_SE).unwrap_or(dlc.contents.len());
                dlc.contents.insert(at, zakuro_fs::Content { index: REVELATION_SE, ..source });
            }
        }
        if let Some(folder) = dlc.folder(REVELATION) {
            dlc.folders.retain(|(index, _)| *index != REVELATION_SE);
            dlc.folders.push((REVELATION_SE, folder));
        }
        log::info!("routes: Revelation is served as DLC content 0004 from content 0003 (the DLC has no 0004)");
    }
}

/// the name `link::ec::pcsroute::Sequence::CreateBind` gives the proc that
/// buys a route (ProcInst::Create keeps it at +0x0C, the parent at +0x10).
/// The string is that sequence's alone in the USA, EUR and Japanese builds.
const PURCHASE_PROC: &[u8] = b"ProcNormalSequence";

fn word(system: &mut crate::System, at: u32) -> u32 {
    let mut bytes = [0; 4];
    system.memory.read_bytes(at, &mut bytes);
    u32::from_le_bytes(bytes)
}

/// whether a proc is the route purchase or one of its children: the eShop
/// connection the game asks for before a route it can't find on the
/// device (pcos/online.rs then says what is missing instead of "online
/// features aren't available").
pub fn in_route_purchase(system: &mut crate::System, proc: u32) -> bool {
    let mut at = proc;
    for _ in 0..8 {
        if at == 0 || at & 3 != 0 {
            return false;
        }
        let name = word(system, at + 0x0C);
        if name != 0 {
            // the name and its terminating zero
            let mut bytes = [0; PURCHASE_PROC.len() + 1];
            system.memory.read_bytes(name, &mut bytes);
            if bytes[..PURCHASE_PROC.len()] == *PURCHASE_PROC && bytes[PURCHASE_PROC.len()] == 0 {
                return true;
            }
        }
        at = word(system, at + 0x10);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use zakuro_fs::testing::{cia, ncch, write};

    fn dlc(test: &str, held: &[u16]) -> (Dlc, std::path::PathBuf) {
        let content = |i: u16| ncch(JPN_DLC, None, &[("f.bin", &[i as u8])]);
        let bytes: Vec<(u16, Vec<u8>)> = (0..6).map(|i| (i, content(i))).collect();
        let list: Vec<(u16, Option<&[u8]>)> = bytes.iter().map(|(i, b)| (*i, held.contains(i).then_some(b.as_slice()))).collect();
        let path = write("routes", &format!("{test}.cia"), &cia(JPN_DLC, 208, &list));
        (Dlc::load(&path).unwrap(), path)
    }

    /// the Special Edition plays Revelation from 0003 when the DLC lacks
    /// 0004; nothing changes with 0004 there, without either, or on
    /// another game
    #[test]
    fn revelation_comes_from_0003_only_when_0004_is_missing() {
        let (mut no4, p1) = dlc("no4", &[0, 1, 2, 3, 5]);
        let window3 = no4.romfs(REVELATION);
        assert!(window3.is_some() && !holds(&no4, REVELATION_SE));
        fill_in(JPN_SPECIAL_EDITION, std::slice::from_mut(&mut no4));
        assert!(holds(&no4, REVELATION_SE));
        assert_eq!(no4.romfs(REVELATION_SE), window3);

        let (mut other, p2) = dlc("other", &[0, 3]);
        fill_in(0x0004_0000_0012_DC00, std::slice::from_mut(&mut other));
        assert!(!holds(&other, REVELATION_SE));

        let (mut neither, p3) = dlc("neither", &[0, 1, 2]);
        fill_in(JPN_SPECIAL_EDITION, std::slice::from_mut(&mut neither));
        assert!(!holds(&neither, REVELATION_SE) && !holds(&neither, REVELATION));

        let (mut full, p4) = dlc("full", &[0, 1, 2, 3, 4, 5]);
        let window4 = full.romfs(REVELATION_SE);
        fill_in(JPN_SPECIAL_EDITION, std::slice::from_mut(&mut full));
        assert_eq!(full.romfs(REVELATION_SE), window4);
        assert_ne!(window4, full.romfs(REVELATION));
        for path in [p1, p2, p3, p4] {
            std::fs::remove_file(path).unwrap();
        }
    }
}
