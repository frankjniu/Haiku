//! codemods: the Mods screen's part in code mods: working out and checking
//! them when the game starts, compiling them when the player applies (after
//! asking to download a compiler when there is none), the progress dialog
//! and the consent dialog, both drawn as the game's own dialogs.

use std::path::Path;
use std::sync::Arc;

use egui::Color32;

use super::kit::{Art, Canvas, TEXT_CREAM, TEXT_DARK};
use super::options::{PANEL_H, PANEL_Y, WIDTH};
use crate::haiku_codemods::{self as codemods, Game, Job, Stage};
use crate::haiku_mods::Note;
use crate::settings::CodeModsCompiler;
use crate::App;
use zakuro_core::codemods::CodeMods;

/// the compile in progress, as the page shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JobView {
    pub title: String,
    pub line: String,
    pub fraction: f32,
    /// zigdl: a second, smaller line (how long the slow compiler takes)
    pub hint: String,
}

impl JobView {
    pub fn of(job: &Job) -> JobView {
        let stage = job.stage();
        let line = match &stage {
            Stage::Downloading(f) => format!("Downloading the compiler... {:.0}%", f * 100.0),
            Stage::Unpacking => "Unpacking the compiler...".to_owned(), // zigdl
            Stage::Analysing => "Finding the code the mods change...".to_owned(),
            // zigdl: the compiler that came with Haiku takes minutes on a
            // big code mod: the time so far shows it is going
            Stage::Compiling { done, total } if job.slow.load(std::sync::atomic::Ordering::Relaxed) => {
                let seconds = job.started.elapsed().as_secs();
                format!("Compiling, {done} of {total} done, {}:{:02} so far...", seconds / 60, seconds % 60)
            }
            Stage::Compiling { done, total } => format!("Compiling... {done} of {total}"),
            Stage::Done => "Done.".to_owned(),
            Stage::Failed(error) => error.clone(),
        };
        let hint = if job.slow.load(std::sync::atomic::Ordering::Relaxed) && matches!(stage, Stage::Analysing | Stage::Compiling { .. }) {
            "With the compiler that came with Haiku: a big code mod takes several minutes.".to_owned()
        } else {
            String::new()
        };
        JobView { title: format!("Preparing {}", job.names.join(", ")), line, fraction: stage.fraction(), hint }
    }
}

/// the state FatesUi keeps for code mods.
#[derive(Default)]
pub struct CodeModsState {
    pub job: Option<Job>,
    /// the game's code, read once per game.
    pub game: Option<(std::path::PathBuf, Arc<Game>)>,
    /// restart once the job is done.
    pub restart_after: bool,
    /// the consent dialog's question, while it is up: the download's size.
    pub asking: Option<Ask>,
    /// issues #23: code mods on that keep saves of their own but can't run
    /// this start: what the player is told when the game starts (else they
    /// see the game's own saves, older, and think their progress is lost)
    pub saves_note: Option<String>,
    /// issues #23: and they only need compiling again (Haiku was updated,
    /// or the code mods changed): compiled at once, then the restart
    pub compile_at_start: bool,
}

/// zigdl: the compiler question: Zig's download size, and whether the
/// compiler that came with Haiku is there to choose instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub mb: u64,
    pub setup: bool,
}

const DIALOG_W: f32 = 300.0;

/// the consent dialog's text.
pub fn download_text(ask: Ask) -> String {
    let mb = ask.mb;
    if ask.setup {
        // zigdl: the choice, when Haiku Setup's compiler is there
        return format!("Code mods need a compiler. Zig is a one-time download of {mb}\u{a0}MB and compiles code mods in under a minute. The compiler that came with Haiku needs no download, but a big code mod takes several minutes. You can change this on the Mods page.");
    }
    format!("Code mods need a compiler: a one-time download of {mb}\u{a0}MB from ziglang.org. Download it now?")
}

/// issues #23: what the player is told at the start when code mods on
/// that keep saves of their own can't run (stale: they only need compiling
/// again, which starts at once).
pub fn saves_note(names: &[String], folder: &str, stale: bool) -> String {
    let one = names.len() == 1;
    let who = match names {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let (its, they, runs, them) = if one { ("Its", "it", "runs", "it") } else { ("Their", "they", "run", "them") };
    let saves = format!(
        "{its} saves are kept apart from the game's own, in userdata\\haiku\\user-mods\\{folder}, and are safe: until {they} {runs} again, the saves you see are the game's own."
    );
    if stale {
        format!("{who} must be compiled again for this version of Haiku before {they} can run. That starts now on the Mods page and takes a minute or two, then the game restarts with {them}. {saves}")
    } else {
        format!("{who} can't run this time: see the note in Options > Mods. {saves}")
    }
}

/// zigdl: the answers to the question.
pub fn answers(ask: Ask) -> [&'static str; 2] {
    if ask.setup {
        ["Download Zig", "Use Haiku's compiler"]
    } else {
        ["Yes", "No"]
    }
}

/// draws the compile's progress over the menu, as the game's dialog with a
/// bar; B or Esc cancels it.
pub fn draw_job(canvas: &Canvas, job: &JobView, now: f64) {
    let white = Color32::WHITE;
    canvas.fill(0.0, 0.0, WIDTH, super::options::HEIGHT, Color32::from_black_alpha(90));
    let lines = canvas.kit.wrap_even(&job.title, DIALOG_W - 36.0, 0.9);
    // zigdl: the slow compiler's hint, under the line
    let hint = if job.hint.is_empty() { Vec::new() } else { canvas.kit.wrap_even(&job.hint, DIALOG_W - 50.0, 0.62) };
    let height = lines.len() as f32 * 15.0 + 22.0 + 40.0 + hint.len() as f32 * 10.0;
    let x = (WIDTH - DIALOG_W) / 2.0;
    let y = PANEL_Y + (PANEL_H - height) / 2.0;
    canvas.nine(Art::Dialog, x, y, DIALOG_W, height, [22.0, 22.0, 22.0, 22.0], 0.5, white);
    for (index, line) in lines.iter().enumerate() {
        canvas.text_centered(x + DIALOG_W / 2.0, y + 11.0 + index as f32 * 15.0, line, 0.9, TEXT_DARK);
    }
    let bar_y = y + 14.0 + lines.len() as f32 * 15.0;
    let bar_w = DIALOG_W - 70.0;
    // the game's pill as the bar's track, the red bar as its fill
    canvas.nine(Art::PillLabel, x + 35.0, bar_y, bar_w, 10.0, [8.0, 8.0, 8.0, 8.0], 0.5, white);
    let filled = (bar_w - 4.0) * job.fraction.clamp(0.0, 1.0);
    if filled > 2.0 {
        canvas.three(Art::Highlight, x + 37.0, bar_y + 1.5, filled, 7.0, [3.0, 3.0], white);
    }
    let dots = ".".repeat(((now * 2.0) as usize) % 3 + 1);
    let line = job.line.trim_end_matches("...").to_owned();
    let line = if job.line.ends_with("...") { format!("{line}{dots}") } else { line };
    canvas.text_centered(x + DIALOG_W / 2.0, bar_y + 14.0, &line, 0.72, TEXT_DARK);
    for (index, line) in hint.iter().enumerate() {
        canvas.text_centered(x + DIALOG_W / 2.0, bar_y + 27.0 + index as f32 * 10.0, line, 0.62, TEXT_DARK); // zigdl
    }
    let _ = TEXT_CREAM;
}

impl App {
    /// the game's code, read once per game.
    fn fates_code_game(&mut self, path: &Path) -> Result<Arc<Game>, String> {
        if let Some((known, game)) = &self.fates.code.game {
            if known == path {
                return Ok(game.clone());
            }
        }
        let game = Arc::new(Game::load(path)?);
        self.fates.code.game = Some((path.to_owned(), game.clone()));
        Ok(game)
    }

    /// what the code mods turned on make of the game, for the game about to
    /// start at path: checked, compiled (headless, or when
    /// FATES_CODEMODS_BUILD=1, with a compiler there), loaded. a code mod
    /// that can't be used is left out whole with a note: its files too.
    pub(crate) fn fates_code_mods(&mut self, path: &Path) -> CodeMods {
        let data_dir = self.data_dir.clone();
        let list = &mut self.fates.mods;
        list.code_notes.clear();
        list.left_out.clear();
        zakuro_core::codemods::set_running(Vec::new(), None);
        zakuro_core::codemods::set_replaced(Vec::new()); // codemods2
        codemods::set_saves(&[]); // codemods2: the game's own saves unless a code patch runs
        // codemods2: every mod that patches the code says it keeps saves
        // of its own, on or off
        for index in 0..list.mods.len() {
            if list.mods[index].code_files.as_ref().is_some_and(|files| files.changes_code()) {
                let id = list.mods[index].id.clone();
                let text = codemods::own_saves_note(&id);
                list.code_notes.entry(id).or_default().push(Note { warning: false, text });
            }
        }
        // the code mods the last run turned off
        if let Some((names, at)) = codemods::take_failed(data_dir.as_deref()) {
            for index in 0..list.mods.len() {
                if names.iter().any(|name| *name == list.mods[index].name) {
                    list.set_enabled(index, false);
                    let text = format!("It took the game to code Haiku can't run{}, so it was turned off.", if at.is_empty() { String::new() } else { format!(" (at {at})") });
                    list.code_notes.entry(list.mods[index].id.clone()).or_default().push(Note { warning: true, text });
                }
            }
        }
        let using: Vec<usize> = (0..list.mods.len()).filter(|&index| list.uses_code(index)).collect();
        if using.is_empty() {
            list.check();
            return CodeMods::default();
        }
        let leave_out = |list: &mut crate::haiku_mods::ModList, indices: &[usize], why: &str| {
            for &index in indices {
                let id = list.mods[index].id.clone();
                list.left_out.insert(id.clone());
                list.code_notes.entry(id).or_default().push(Note { warning: true, text: why.to_owned() });
                log::warn!("codemods: {} is left out: {why}", list.mods[index].name);
            }
        };
        // codemods2: a failed build's note goes on the mods it is about, and
        // the others are left out with them (never half the code mods)
        let leave_out_failed = |list: &mut crate::haiku_mods::ModList, indices: &[usize], failure: &codemods::Failure, more: &str| {
            let (about, rest): (Vec<usize>, Vec<usize>) = indices.iter().partition(|&&index| failure.about(&list.mods[index].name));
            leave_out(list, &about, &format!("{}{more}", codemods::failure_note(failure)));
            leave_out(list, &rest, "It is left out with the other code mods this time: one of them can't be used.");
        };
        let Some(linked) = self.linked else {
            leave_out(&mut self.fates.mods, &using, "Code mods need the recompiled game, which this build doesn't have.");
            self.fates.mods.check();
            self.fates_code_saves_note(false); // issues #23
            return CodeMods::default();
        };
        let base = match codemods::base(&linked) {
            Ok(base) => base,
            Err(error) => {
                leave_out(&mut self.fates.mods, &using, &format!("Its code can't be checked: {error}."));
                self.fates.mods.check();
                self.fates_code_saves_note(false); // issues #23
                return CodeMods::default();
            }
        };
        let digest = base.digest();
        let game = match self.fates_code_game(path) {
            Ok(game) => game,
            Err(error) => {
                leave_out(&mut self.fates.mods, &using, &format!("Its code can't be applied: {error}."));
                self.fates.mods.check();
                self.fates_code_saves_note(false); // issues #23
                return CodeMods::default();
            }
        };
        let list = &mut self.fates.mods;
        // modfix: the code mods that failed to compile with the others are
        // left out, and the others run without them (never all of them for
        // one that can't be compiled); their notes say why
        // issues #23: FATES_CODEMODS_BUILD=0 has a headless test start as a
        // window does (nothing compiled before the game starts)
        let build_env = std::env::var("FATES_CODEMODS_BUILD").ok();
        let build_now = (self.options.headless.is_some() && build_env.as_deref() != Some("0")) || build_env.as_deref() == Some("1");
        let mut stale = false; // issues #23: only not compiled yet
        let left_alone = |list: &mut crate::haiku_mods::ModList, failed: &[(usize, codemods::Failure)]| {
            let fresh: Vec<(usize, codemods::Failure)> = failed.iter().filter(|(index, _)| !list.left_out.contains(&list.mods[*index].id)).cloned().collect();
            for (index, failure) in fresh {
                leave_out(list, &[index], &format!("{} The other code mods run without it.", codemods::failure_note(&failure)));
            }
        };
        let (mut plan, failed) = codemods::plan_past_failures(list, &game, digest);
        left_alone(list, &failed);
        loop {
            if !plan.patches() || codemods::is_built(&plan) {
                break;
            }
            let patching: Vec<usize> = plan.mods.iter().map(|(index, _)| *index).collect();
            match codemods::pick(self.settings.pc.code_mods_compiler).filter(|_| build_now) { // zigdl: as chosen
                Some(compiler) => {
                    log::info!("codemods: compiling {} with {}", plan.names().join(", "), compiler.describe());
                    let never = std::sync::atomic::AtomicBool::new(false);
                    let Err(failure) = codemods::build(&plan, &game, &base, &compiler, &|stage| log::debug!("codemods: {stage:?}"), &never) else { break };
                    log::warn!("codemods: the code mods could not be compiled: {failure}");
                    codemods::record_failure(plan.key, &failure);
                    // modfix: about some of them: the rest go on without them
                    let (next, more) = codemods::plan_past_failures(list, &game, digest);
                    if more.is_empty() {
                        leave_out_failed(list, &patching, &failure, "");
                        break;
                    }
                    left_alone(list, &more);
                    plan = next;
                }
                // codemods2: why it failed last time, rather than "not
                // compiled yet", until the player tries again
                None => {
                    match codemods::last_failure(plan.key) {
                        Some(failure) => leave_out_failed(list, &patching, &failure, " Choose Apply and Restart to try again."),
                        None if build_now => leave_out(list, &patching, "Its code isn't compiled, and there is no compiler: open the Mods screen and choose Apply and Restart."),
                        None => {
                            leave_out(list, &patching, "Its code isn't compiled yet: choose Apply and Restart to compile it.");
                            stale = true; // issues #23
                        }
                    }
                    break;
                }
            }
        }
        for (index, problem) in &plan.problems {
            leave_out(list, &[*index], &format!("Its code can't be used: {problem}. It stays out until that is fixed."));
        }
        for (index, notes) in &plan.notes {
            let id = list.mods[*index].id.clone();
            list.code_notes.entry(id).or_default().extend(notes.iter().map(|text| Note { warning: true, text: text.clone() }));
        }
        let patching: Vec<usize> = plan.mods.iter().map(|(index, _)| *index).collect();
        let list = &mut self.fates.mods;
        let mods = if patching.iter().any(|index| list.left_out.contains(&list.mods[*index].id)) {
            // never half the code mods: with one of them out, the patched
            // code is not what was compiled; the plugins still load
            let rest: Vec<usize> = patching.iter().copied().filter(|index| !list.left_out.contains(&list.mods[*index].id)).collect();
            leave_out(list, &rest, "It is left out with the other code mods this time: one of them can't be used.");
            CodeMods { plugins: plan.plugins.clone(), ..CodeMods::default() }
        } else {
            match codemods::prepare(&plan, digest) {
                Ok(mut mods) => {
                    // codemods2: their files, which the loader leaves out
                    // with their code if it can't use it
                    mods.content = patching.iter().filter_map(|&index| list.mods[index].content.clone()).collect();
                    if let Some(built) = codemods::built(plan.key).filter(|_| plan.patches()) {
                        // codemods2: where they overlap the mod's code wins
                        zakuro_core::codemods::set_replaced(built.replaced.clone());
                        codemods::log_overlaps(&plan.names(), &built.replaced);
                        for &index in &patching {
                            let id = list.mods[index].id.clone();
                            let notes = list.code_notes.entry(id).or_default();
                            notes.extend(codemods::built_notes(&built).into_iter().map(|text| Note { warning: text.contains("Off while it runs"), text }));
                            // zigdl: which compiler, when Zig failed: first, so the box shows it
                            if !built.compiler_note.is_empty() {
                                notes.insert(0, Note { warning: false, text: built.compiler_note.clone() });
                            }
                        }
                    }
                    mods
                }
                Err(error) => {
                    leave_out(list, &patching, &format!("Its compiled code can't be used ({error}): choose Apply and Restart to compile it again."));
                    let _ = std::fs::remove_file(codemods::module_path(plan.key));
                    CodeMods { plugins: plan.plugins.clone(), ..CodeMods::default() }
                }
            }
        };
        // plugins of mods left out go too
        let left: Vec<String> = list.left_out.iter().cloned().collect();
        let mut mods = mods;
        mods.plugins.retain(|plugin| !left.contains(&plugin.id));
        let running: Vec<String> = patching.iter().filter(|index| !list.left_out.contains(&list.mods[**index].id)).map(|index| list.mods[*index].name.clone()).chain(mods.plugins.iter().map(|plugin| plugin.name.clone())).collect();
        // codemods2: the code patches that run have saves of their own
        if mods.code.is_some() {
            let ids: Vec<String> = patching.iter().filter(|index| !list.left_out.contains(&list.mods[**index].id)).map(|&index| list.mods[index].id.clone()).collect();
            codemods::set_saves(&ids);
        }
        zakuro_core::codemods::set_running(running, codemods::failed_path(data_dir.as_deref()));
        list.check();
        self.fates_code_saves_note(stale); // issues #23
        mods
    }

    /// issues #23 (GitHub: "Losing progress by updating Haiku"): a code mod
    /// that changes the game's code keeps saves of its own
    /// (userdata/haiku/user-mods/<ids>), and the game's own saves
    /// (userdata/haiku/user) are used whenever no code mod runs. When one
    /// that is on couldn't run at a start, the game used the game's own
    /// saves without a word: older ones, so the player saw their progress
    /// gone ("back to Chapter 5"). That happened after every update that
    /// changes the game's code (the compiled code mods were for the old
    /// code, so they were "not compiled yet" and left out until Apply and
    /// Restart), and after a change of the code mods' order or versions
    /// (other patched code, another key). Now the player is told when the
    /// game starts, and code mods that only need compiling again are
    /// compiled at once, the game restarting with them and their saves.
    /// Their saves were never touched.
    fn fates_code_saves_note(&mut self, stale: bool) {
        self.fates.code.saves_note = None;
        self.fates.code.compile_at_start = false;
        let list = &self.fates.mods;
        let out: Vec<usize> = (0..list.mods.len())
            .filter(|&index| list.uses_code(index) && list.left_out.contains(&list.mods[index].id))
            .filter(|&index| list.mods[index].code_files.as_ref().is_some_and(|files| files.changes_code()))
            .collect();
        if out.is_empty() {
            return;
        }
        let names: Vec<String> = out.iter().map(|&index| list.mods[index].name.clone()).collect();
        // the folder of the whole set that is on (one of two left out still
        // moves the other's saves to a folder of its own)
        let ids: Vec<String> = (0..list.mods.len())
            .filter(|&index| list.uses_code(index) && list.mods[index].code_files.as_ref().is_some_and(|files| files.changes_code()))
            .map(|index| list.mods[index].id.clone())
            .collect();
        let note = saves_note(&names, &codemods::saves_folder(&ids), stale);
        log::warn!("codemods: {note}");
        self.fates.code.saves_note = Some(note);
        self.fates.code.compile_at_start = stale && self.options.headless.is_none();
    }

    /// after the game is loaded: what the loader said about the code mods,
    /// on the mods it was about.
    pub(crate) fn fates_code_mods_loaded(&mut self) {
        let notes = zakuro_core::codemods::take_notes();
        if notes.is_empty() {
            return;
        }
        let list = &mut self.fates.mods;
        for text in notes {
            let index = list.mods.iter().position(|info| text.starts_with(&info.name) || text.contains(&format!("{}:", info.name)));
            if let Some(index) = index {
                let id = list.mods[index].id.clone();
                list.code_notes.entry(id).or_default().push(Note { warning: true, text });
            }
        }
        list.check();
        self.fates.env.mods = super::mods::ModsView::of(&self.fates.mods);
    }

    /// whether the restart can go ahead: the code mods turned on are
    /// compiled. if not, compiling starts (or the player is asked to
    /// download the compiler), and the restart follows once it is done.
    pub(crate) fn fates_code_mods_ready(&mut self) -> bool {
        self.fates_code_mods_ready_with(true)
    }

    /// modfix: fates_code_mods_ready; retry (the player's Apply and
    /// Restart) compiles every code mod on again, also those that failed
    /// before; without it (the restart after a compile), the ones that
    /// failed are left out and the rest compiled, and a set that failed as a
    /// whole goes ahead without its code mods, so the other mods are used.
    pub(crate) fn fates_code_mods_ready_with(&mut self, retry: bool) -> bool {
        if self.fates.code.job.is_some() {
            return false;
        }
        let Some(path) = self.game.as_ref().map(|game| game.path.clone()) else { return true };
        let Some(linked) = self.linked else { return true };
        let list = &self.fates.mods;
        if !(0..list.mods.len()).any(|index| list.uses_code(index)) {
            return true;
        }
        let Ok(base) = codemods::base(&linked) else { return true };
        let Ok(game) = self.fates_code_game(&path) else { return true };
        let plan = if retry { codemods::plan(&self.fates.mods, &game, base.digest()) } else { codemods::plan_past_failures(&self.fates.mods, &game, base.digest()).0 };
        if !plan.patches() || codemods::is_built(&plan) || (!retry && codemods::last_failure(plan.key).is_some()) {
            return true;
        }
        let choice = self.settings.pc.code_mods_compiler;
        match codemods::pick(choice) {
            Some(compiler) => {
                log::info!("codemods: compiling {} with {} before the restart", plan.names().join(", "), compiler.describe());
                self.fates.code.job = Some(Job::start(plan, game, Arc::new(base), Some(compiler), None));
                self.fates.code.restart_after = true;
            }
            // zigdl: Zig, or the compiler that came with Haiku (Setup's)
            None => match (codemods::setup_compiler(), codemods::download_mb()) {
                (Some(setup), Some(_)) if choice == CodeModsCompiler::Zig => {
                    log::info!("codemods: no compiler; downloading Zig, as chosen before (the compiler that came with Haiku if that fails)");
                    self.fates.code.job = Some(Job::start(plan, game, Arc::new(base), None, Some(setup)));
                    self.fates.code.restart_after = true;
                }
                (Some(_), Some(mb)) => {
                    log::info!("codemods: no compiler; asking whether to download Zig ({mb} MB) or use the compiler that came with Haiku");
                    self.fates.code.asking = Some(Ask { mb, setup: true });
                }
                (Some(setup), None) => {
                    log::info!("codemods: compiling {} with the compiler that came with Haiku, {}", plan.names().join(", "), setup.describe());
                    self.fates.code.job = Some(Job::start(plan, game, Arc::new(base), Some(setup), None));
                    self.fates.code.restart_after = true;
                }
                (None, Some(mb)) => {
                    log::info!("codemods: no compiler; asking to download one ({mb} MB)");
                    self.fates.code.asking = Some(Ask { mb, setup: false });
                }
                (None, None) => self.menus.message = Some("Code mods need a C compiler, and Haiku has none to download for this computer. Put one in the tools folder next to Haiku.exe.".to_owned()),
            },
        }
        self.fates_code_view();
        false
    }

    /// the player answered the download question.
    pub(crate) fn fates_code_mods_download(&mut self, yes: bool) {
        let asked = self.fates.code.asking.take();
        if !yes {
            log::info!("codemods: the compiler download was declined; the code mods stay as they were");
            self.menus.toast = Some(("Code mods need the compiler: nothing was downloaded".to_owned(), std::time::Instant::now()));
            self.fates_code_view();
            return;
        }
        let Some(path) = self.game.as_ref().map(|game| game.path.clone()) else { return };
        let (Some(linked), Ok(game)) = (self.linked, self.fates_code_game(&path)) else { return };
        let Ok(base) = codemods::base(&linked) else { return };
        let plan = codemods::plan(&self.fates.mods, &game, base.digest());
        log::info!("codemods: downloading the compiler, which the player said yes to");
        // zigdl: the choice is kept, and the compiler that came with Haiku
        // is the backup when it is there
        let backup = codemods::setup_compiler();
        if asked.is_some_and(|ask| ask.setup) {
            self.fates_code_mods_choose(CodeModsCompiler::Zig);
        }
        self.fates.code.job = Some(Job::start(plan, game, Arc::new(base), None, backup));
        self.fates.code.restart_after = true;
        self.fates_code_view();
    }

    /// zigdl: the player chose the compiler that came with Haiku.
    pub(crate) fn fates_code_mods_use_setup(&mut self) {
        self.fates.code.asking = None;
        self.fates_code_mods_choose(CodeModsCompiler::Haiku);
        let Some(setup) = codemods::setup_compiler() else { return };
        let Some(path) = self.game.as_ref().map(|game| game.path.clone()) else { return };
        let (Some(linked), Ok(game)) = (self.linked, self.fates_code_game(&path)) else { return };
        let Ok(base) = codemods::base(&linked) else { return };
        let plan = codemods::plan(&self.fates.mods, &game, base.digest());
        log::info!("codemods: compiling {} with the compiler that came with Haiku, {}, as the player chose", plan.names().join(", "), setup.describe());
        self.fates.code.job = Some(Job::start(plan, game, Arc::new(base), Some(setup), None));
        self.fates.code.restart_after = true;
        self.fates_code_view();
    }

    /// zigdl: keeps the compiler choice in the settings.
    pub(crate) fn fates_code_mods_choose(&mut self, choice: CodeModsCompiler) {
        if self.settings.pc.code_mods_compiler != choice {
            log::info!("codemods: the compiler for code mods is now {choice:?}");
            self.settings.pc.code_mods_compiler = choice;
            self.settings.save();
        }
        self.fates_code_view();
    }

    /// cancels the compile.
    pub(crate) fn fates_code_mods_cancel(&mut self) {
        if let Some(job) = &self.fates.code.job {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// each frame: follows the compile, restarting once it is done, and
    /// putting its failure on the mods.
    pub(crate) fn fates_code_mods_poll(&mut self) {
        let Some(job) = &self.fates.code.job else { return };
        match job.stage() {
            Stage::Done => {
                self.fates.code.job = None;
                self.fates_code_view();
                // modfix: what is left to compile, if a failure before left
                // some out, then the restart (never compiling the whole set
                // again, which failed)
                if std::mem::take(&mut self.fates.code.restart_after) && self.fates_code_mods_ready_with(false) {
                    self.fates_mods_restart_now();
                }
            }
            Stage::Failed(error) => {
                let names = job.names.clone();
                // codemods2: the note, in plain words, on the mods it is
                // about; the toast names them
                let failure = job.failure.lock().ok().and_then(|failure| failure.clone()).unwrap_or(codemods::Failure { text: error, mods: Vec::new() });
                self.fates.code.job = None;
                let restart = std::mem::take(&mut self.fates.code.restart_after) && failure.text != "cancelled";
                let list = &mut self.fates.mods;
                let mut about = Vec::new();
                for index in 0..list.mods.len() {
                    if names.contains(&list.mods[index].name) {
                        let id = list.mods[index].id.clone();
                        let text = if failure.text == "cancelled" {
                            "Compiling its code was cancelled; it stays as it was.".to_owned()
                        } else if failure.about(&list.mods[index].name) {
                            about.push(list.mods[index].name.clone());
                            codemods::failure_note(&failure)
                        } else if restart && !failure.mods.is_empty() {
                            // modfix: the others are compiled without it
                            "Another code mod turned on with it can't be compiled: it runs without that one.".to_owned()
                        } else {
                            "It can't run this time: another code mod turned on with it can't be compiled.".to_owned()
                        };
                        list.code_notes.entry(id).or_default().push(Note { warning: true, text });
                    }
                }
                list.check();
                let toast = if about.is_empty() { "The code mods couldn't be compiled".to_owned() } else { format!("{} couldn't be compiled: see its note", about.join(", ")) };
                self.menus.toast = Some((toast, std::time::Instant::now()));
                self.fates_code_view();
                // modfix: the restart the player asked for goes ahead without
                // the code that failed: the other code mods (compiled now if
                // they need it) and every other mod are used
                if restart {
                    log::info!("codemods: going on without {}", if about.is_empty() { names.join(", ") } else { about.join(", ") });
                    if self.fates_code_mods_ready_with(false) {
                        self.fates_mods_restart_now();
                    }
                }
            }
            _ => {
                let view = Some(JobView::of(job));
                if self.fates.env.mods.job != view {
                    self.fates.env.mods.job = view;
                }
            }
        }
    }

    /// what the page shows of the code mods.
    pub(crate) fn fates_code_view(&mut self) {
        self.fates.env.mods = super::mods::ModsView::of(&self.fates.mods);
        self.fates.env.mods.job = self.fates.code.job.as_ref().map(JobView::of);
        self.fates.env.mods.ask_download = self.fates.code.asking;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// issues #23: the start's note names the code mods and where their
    /// saves are, one or several
    #[test]
    fn the_saves_note_says_where_the_saves_are() {
        let one = saves_note(&["FE1".to_owned()], "FE1", true);
        assert!(one.starts_with("FE1 must be compiled again"), "{one}");
        assert!(one.contains("Its saves are kept apart") && one.contains(r"userdata\haiku\user-mods\FE1") && one.contains("until it runs again"), "{one}");
        let two = saves_note(&["A".to_owned(), "B".to_owned()], "A+B", false);
        assert!(two.starts_with("A and B can't run this time"), "{two}");
        assert!(two.contains("Their saves") && two.contains("until they run again"), "{two}");
    }
}
