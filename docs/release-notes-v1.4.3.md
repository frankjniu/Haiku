# Haiku 1.4.3

Haiku 1.4.3 is a fix release: the skill menu after a level-up no longer gets stuck with the battle free camera on (#25), code mods' saves no longer seem lost after an update (#23), the randomizer keeps Corrin's class past Chapter 5 and gives returning units weapons they can use (#22), the targeting lines no longer vanish for the rest of a map (#24), and HD movies for mods are smoothed again like on MoflexTool (#7).

Haiku is a native Windows port of Fire Emblem Fates. The game's code is statically recompiled to x86-64 and runs on native PC code for graphics (Vulkan), audio, files, saves and input. Nothing is emulated. See the [README](https://github.com/tyle-beep/Haiku#features) for the full feature list.

**This release contains no game files.** You need your own legally obtained copy of Fire Emblem Fates Special Edition (US, European or Japanese), dumped and decrypted by you. Haiku builds the game's code from it on your PC.

## Downloads

| File | Size | What it is |
|---|---|---|
| `Haiku.zip` | 48.4 MB (48,424,682 bytes) | Haiku: `Haiku.exe` and everything it needs to build the game's code from your dump. Extract it and run `Haiku.exe`. |
| `Haiku.zip.sig` | 64 bytes | The signature of `Haiku.zip`, which Haiku's in-game updater checks. You don't need it to install by hand. |
| `Haiku-toolchain-source-w64devkit-2.11.0.zip` | 152.2 MB (152,193,966 bytes) | The source code of the bundled compiler (GCC 16.2.0, GNU Binutils 2.47, GMP, MPFR, MPC and MinGW-w64 v14.0.0, as w64devkit 2.11.0 builds them), offered under the GNU GPL version 3. Unchanged from 1.0. You don't need it to play. |

SHA-256:

```
3d15030d49da2f40ce6764842decb439541b1a8f67c56a5867052893f91850e5  Haiku.zip
2c9acf323c86b948c6fec9cba11158ce011d8edd2ce8f55b357f1d730080a557  Haiku-toolchain-source-w64devkit-2.11.0.zip
```

## Updating from 1.4.2, 1.4.1 or 1.4

**In the game:** when Haiku has checked for updates (once a day), the Main Menu shows "Haiku 1.4.3 is available". Press **U** on the keyboard or **Y** on the controller, or click it, then choose **Install**. Haiku downloads it, checks it, puts it in place and starts again by itself.

**By hand**, if you turned the update check off or don't want to wait for it:

1. Close Haiku.
2. Extract the new `Haiku.zip` over your Haiku folder, replacing the files.
3. Run `Haiku.exe`.

**From 1.4.2, nothing is built again:** 1.4.3 changes only Haiku's own code, not the game's code it builds from your dump, so the game starts straight away, as before the update. Code mods that 1.4.2 compiled keep running too.

**From 1.4.1 or 1.4, the first start builds the game's code once more**, because 1.4.2 changed some of the game's functions (for Online Rewards and Boss Music Stays). Haiku does it by itself in its window, showing its progress and the time left, and then the game starts. Most of the game's code is compiled again (222 of its 254 files, from 1.4.1), so it takes nearly as long as the first build did when you installed: about 5 minutes on our test PC, longer on a slower one. If you have more than one version of the game installed (US, European, Japanese), each one does this once, the first time you play it.

Your saves, settings, mods and Japanese voices are kept as they are.

**From 1.3 or older:** those versions can't update themselves, so update by hand as above. From 1.2, 1.1 or 1.0 the first start also removes the old `Haiku Setup.exe`, as the 1.3 notes describe.

## Fixes

- **The skill menu after a level-up no longer gets stuck with the battle free camera on** (#25). When a unit with five skills learned a sixth, the "choose a skill to unequip" menu opened inside the battle scene, where the free camera took the D-pad and the stick, so Up and Down moved the camera instead of the menu. Now, while one of the game's menus is open in a battle (that skill menu and its Yes/No), the D-pad, the stick and L/R go to the menu and the camera holds still; it gets them back a moment after the menu closes.
- **Code mods' saves no longer seem to vanish after an update** (#23). A mod that changes the game's code keeps its own saves, apart from the game's. After an update that changed the game's code (1.4.1 and 1.4.2 both did), or after changing the code mods' order, such a mod had to be compiled again, and until then Haiku quietly started without it, so the game's own, older saves showed and the progress looked lost. Nothing was ever deleted. Now Haiku says so at the start (which mods, and where their saves are kept), and when a mod only needs compiling again it does that at once and restarts the game with the mod and its saves. **If this happened to you on 1.4.1 or 1.4.2:** your code mod's saves are still there. Open **Options > Mods** and choose **Apply and Restart**; once the mods are compiled, the game restarts with them and with their saves. (Updating from 1.4.2 to 1.4.3 doesn't change the game's code, so code mods that 1.4.2 compiled keep running, with their saves.)
- **Randomizer: Corrin keeps the randomized class after Chapter 5** (#22). At the end of Chapter 5 the game's own script turns Corrin back from the dragon by setting the class to Nohr Prince(ss) outright, which undid the randomizer's choice. Haiku now puts Corrin back in the randomized class (of the same tier) when the next chapter starts. This also fixes a save where it already happened, in a run that randomized Corrin's class: Corrin is back in that class at the start of the next chapter you play.
- **Randomizer: units who rejoin the army get weapons their class can use** (#22). In Chapter 6 the game clears everyone's inventory (it does that on a 3DS too) and gives the units who come back their usual items, which the randomizer only fitted for Corrin, so for example Jakob, shown as another character in another class, came back with Jakob's dagger and staff. Every randomized unit who rejoins now gets weapons that fit their class. Their class itself was never reset; only the items were.
- **The targeting lines no longer switch off for the rest of a map** (#24). The lines come from Haiku working out the enemy phase ahead of time. If that ever took too long once (a big map, or a modded campaign's AI with many enemies), the lines went off until the next map or a reset. Now a situation that's too heavy only skips its own lines, the lines go off only after three such situations in a row, and even then they try again at the start of every turn.
- **HD movies for mods are smoothed again** (#7). Since 1.4.1 Haiku skipped the movie format's deblocking filter (which smooths the edges between the picture's blocks) on movies bigger than the 3DS's 400x240, to keep them fast, so they looked blockier than in MoflexTool. Haiku now applies it on HD movies whenever your PC keeps up at the full frame rate, and only skips it on a PC that can't. The game's own movies are unchanged.

## Known issues

- **On the update screen, with the Japanese game and Haiku's text in English,** a step's name ("Writing the game's code as C") can run into its "Done", and "Compiling the game's code" into its count. It shows only while the game's code is built again, and the build itself is fine.
- **Variable Refresh isn't turned on by itself**: Windows doesn't tell programs whether a display is using G-SYNC or FreeSync, so turn it on yourself. We couldn't test it on a variable-refresh display; if motion still isn't even with it on, please say so in #1.
- **Boss Music Stays:** after loading a save or a suspend, a boss you had fought but who is back to full HP isn't remembered; its music comes back the next time you fight it.
- **Online Rewards, not checked in game:** picking up the Presents' accessories at the Accessory Shop (the game's own step, which none of our test saves could reach). Other players' gifts (Inbox > Accessories), bond units and castle-battle loot are not covered: those came from other players.
- **On a very slow PC the first-time build still takes a long time** (about 4 to 5 hours on a 2-core Celeron). It only happens once, and Haiku carries on from where it was if you close it. The Steam Deck / Proton fix of 1.4.2 was tested on Windows by simulating what the logs in #17 show; please report how it goes there.
- **Movies over 1024 pixels wide or high (1080p) can't be played.** The game's own movie decoder stops at 1024; such a movie is skipped. Use 1024x576 at most for 16:9.
- **16:9 movies are squashed slightly**: the game draws every movie over the whole 5:3 top screen. For 16:9 footage, letterbox it into **960x576** (exactly 5:3).
- **Picking a mod's other code patch** can only be done in `games\<version>\mods.toml` (for example `code_patch = 1` in the mod's entry). The Mods screen has no control for it yet.
- **Not checked in game:** Nyx Veil Fix's veil, Unofficial Gay Fates' paralogues and endings, and Playable Lilith's Lilith herself (she joins late in the story). These mods load, but we didn't reach those parts.
- **Haiku's compiler isn't offered for code mods** if your Haiku folder's path has letters outside plain English (A to Z). Zig still works there.
- With the Uncensored Patch, a save state taken during its subtitled opening movie doesn't resume. Save before or after the movie.
- Under a translation, the same-gender S-supports use general rules rather than hand-checked edits, so a line may keep a word for the wrong gender.
- Team If's translation has been tested less than the Uncensored Patch.
- The Steam overlay itself couldn't be tested for #14. If a menu still stutters with an overlay on, please attach `userdata\haiku\haiku.log` to the issue.
- If the first-time build still seems stuck on your PC (#13, #17), please attach `setup-work\setup.log` from your Haiku folder to the issue.
- Still being looked into: #3 (stuck on the Initializing screen), #15 (a DLC error we couldn't make happen: the DLC loads here) and #18 (Revelation Chapter 9's wind staying on screen: not reproduced yet; a save from just before it would help).

## Notes

- Requirements: Windows 10 or 11 (64-bit), a GPU with Vulkan, and about 3 GB of disk space for each version you install.
- Haiku only goes online for online battles, for the update check (which can be turned off in Options > Interface > Check for Updates), or if you choose to download Zig for code mods. Haiku's own compiler needs no download, and Haiku Setup never uses the network.

## Legal

Haiku is an unofficial fan project, not affiliated with or endorsed by Nintendo or Intelligent Systems. Fire Emblem and Fire Emblem Fates are trademarks of Nintendo / Intelligent Systems. Haiku is MIT-licensed and provided as is, without warranty. The bundled compiler is GPL-3.0; its source is the third download above. Fan translations and other mods belong to their authors and are not part of Haiku.
