# Haiku 1.4.4

Haiku 1.4.4 is a fix release: text boxes no longer stretch to the edges of a wide screen (#28), the title screen's demo keeps its frame rate on the grassy battle fields (#29), Revelation's Chapter 7 loads on the Japanese Special Edition with a DLC that holds Revelation under its other number (#30), a mod's English sound archive no longer turns the Japanese voices English (#31), the button pictures follow your controller layout and button bindings (#32), and the battle free camera no longer fogs the scene over as it backs out.

Haiku is a native Windows port of Fire Emblem Fates. The game's code is statically recompiled to x86-64 and runs on native PC code for graphics (Vulkan), audio, files, saves and input. Nothing is emulated. See the [README](https://github.com/tyle-beep/Haiku#features) for the full feature list.

**This release contains no game files.** You need your own legally obtained copy of Fire Emblem Fates Special Edition (US, European or Japanese), dumped and decrypted by you. Haiku builds the game's code from it on your PC.

## Downloads

| File | Size | What it is |
|---|---|---|
| `Haiku.zip` | 48.7 MB (48,694,204 bytes) | Haiku: `Haiku.exe` and everything it needs to build the game's code from your dump. Extract it and run `Haiku.exe`. |
| `Haiku.zip.sig` | 64 bytes | The signature of `Haiku.zip`, which Haiku's in-game updater checks. You don't need it to install by hand. |
| `Haiku-toolchain-source-w64devkit-2.11.0.zip` | 152.2 MB (152,193,966 bytes) | The source code of the bundled compiler (GCC 16.2.0, GNU Binutils 2.47, GMP, MPFR, MPC and MinGW-w64 v14.0.0, as w64devkit 2.11.0 builds them), offered under the GNU GPL version 3. Unchanged from 1.0. You don't need it to play. |

SHA-256:

```
64df4f7b95168ea33b9454c5fdd59a866d85b3960b885d63844b4cf659e88db6  Haiku.zip
2c9acf323c86b948c6fec9cba11158ce011d8edd2ce8f55b357f1d730080a557  Haiku-toolchain-source-w64devkit-2.11.0.zip
```

## Updating from 1.4.3, 1.4.2, 1.4.1 or 1.4

**In the game:** when Haiku has checked for updates (once a day), the Main Menu shows "Haiku 1.4.4 is available". Press **U** on the keyboard or **Y** on the controller, or click it, then choose **Install**. Haiku downloads it, checks it, puts it in place and starts again by itself.

**By hand**, if you turned the update check off or don't want to wait for it:

1. Close Haiku.
2. Extract the new `Haiku.zip` over your Haiku folder, replacing the files.
3. Run `Haiku.exe`.

**From 1.4.3 or 1.4.2, nothing is built again:** 1.4.4 changes only Haiku's own code, not the game's code it builds from your dump, so the game starts straight away, as before the update, and every fix below is in effect at once. Code mods that 1.4.3 compiled keep running too.

**From 1.4.1 or 1.4, the first start builds the game's code once more**, because 1.4.2 changed some of the game's functions (for Online Rewards and Boss Music Stays). Haiku does it by itself in its window, showing its progress and the time left, and then the game starts. Most of the game's code is compiled again (222 of its 254 files, from 1.4.1), so it takes nearly as long as the first build did when you installed: about 5 minutes on our test PC, longer on a slower one. If you have more than one version of the game installed (US, European, Japanese), each one does this once, the first time you play it.

Your saves, settings, mods and Japanese voices are kept as they are.

**From 1.3 or older:** those versions can't update themselves, so update by hand as above. From 1.2, 1.1 or 1.0 the first start also removes the old `Haiku Setup.exe`, as the 1.3 notes describe.

## Fixes

- **Text boxes no longer stretch to the edges of a wide screen** (#28). With the Uncensored Patch, some of the game's message boxes (the first start's "This will create additional data on the SD card." and the "Saving your progress..." box) are wider than the 3DS screen, and on a 16:9 or 21:9 screen their ends were drawn out to the screen's edges as stripes. Such a box is now shown whole, at its own size, with **Ultrawide Sides** set to Artwork or Black. Extend keeps its stretched look, since that is what Extend does. Nothing else on screen changed.
- **The title screen's demo keeps its frame rate on the grassy battle fields** (#29). Left idle at the title, the game plays a demo of each class; the scenes with a field of grass (thousands of tufts) dropped well below the display's rate, at 1x as well as at 5x. Haiku drew every 3D model through one general-purpose shader that runs the game's own vertex programs step by step, which is slow, and slower still on AMD cards. Haiku now turns each of the game's vertex programs into a shader of its own, in the background, and keeps them on disk for the next start. The pictures are exactly the same; until a scene's shaders are ready (a fraction of a second, the first time) it is drawn as before.
- **Revelation's Chapter 7 loads on the Japanese Special Edition** (#30). In the Japanese Special Edition, Revelation is a part of the Japanese DLC, and the game looks for it under one number (content 0004). Some DLC dumps have Revelation only under its other number (0003, the copy sold for the single-route cartridges: the same files). Haiku told the game the route was bought but not downloaded, so Chapter 6 offered Revelation and then, before Chapter 7, the game asked to buy it and went back to the title. Now Haiku uses the copy the DLC has, and Chapter 7 loads, with a fan translation too. If your DLC has no Revelation at all, Chapter 6 offers two routes, as on a 3DS without it; if a save already on Revelation then asks to buy the route, answering Yes shows a message saying to add the DLC that has it in Haiku Setup (Change dump or DLC), and Haiku Setup says so when you pick such a DLC. Your saves are fine; nothing needs redoing.
- **A mod's English sound archive no longer turns the Japanese voices English** (#31). Some mods (Project Re-Fates, which gives Lilith new lines) ship the game's whole sound archive, rebuilt from the English game. With **Voices: Japanese** (or on the Japanese version) that archive replaced the Japanese voices, so every voice was English. Now, when a mod's English sound archive changes only voices, Haiku leaves it out and keeps the Japanese voices; everything else in the mod still works, and only its new English lines (Lilith's, in Re-Fates) play nothing. When a mod's archive also brings music or sound effects of its own (Fates Plus adds ten music tracks), Haiku keeps it, so nothing goes silent, and its voices are English while it is on. The Mods screen says which one applies to each mod. **To choose for yourself**, add `options = { mod_sounds = 0 }` to the mod's entry in `games\<version>\mods.toml` for the Japanese voices (without the mod's own sounds), or `options = { mod_sounds = 1 }` for the mod's sounds as its author made them (English voices). With Voices: English, mods play exactly as before.
- **The button pictures follow your controller layout and button bindings** (#32). The pictures of buttons in the game (the prompts at the bottom of the screen, the A/B/X/Y and L/R buttons in menus, the bouncing button in message boxes) always showed the default buttons. With buttons rebound on the Controls page (X and Y swapped, for example) or with the layout set to "Nintendo (A right)" on an Xbox or PlayStation controller, they showed buttons that do something else. Now each picture shows the button that does that job, on Xbox, PlayStation and keyboard, drawn in the same style. The pictures also change straight away when you switch between the keyboard and a controller; before, some kept the old ones until the game loaded them again. With the default bindings the pictures are the same as before. If you edited the Xbox button pictures yourself to swap X and Y, put the original picture back, or your edited one will show its own order again.
- **The battle free camera no longer fogs the scene over as it backs out.** Zooming the free camera out in a battle, even a little, made the sky, the horizon and the far field wash into the fog's colour. The fog and haze now stay as the game's own camera has them, however far the free camera goes. My Castle's free camera gets the same fix.

## Known issues

- **On the update screen, with the Japanese game and Haiku's text in English,** a step's name ("Writing the game's code as C") can run into its "Done", and "Compiling the game's code" into its count. It shows only while the game's code is built again, and the build itself is fine.
- **The #29 fix couldn't be tested on an AMD graphics card** here. If the title demo's grass scenes still drop for you, please say so in #29.
- **Haiku's own menus** (Options, the Mods screen and the other screens Haiku adds) still show the default button pictures, not your bindings. The game's own prompts follow them (#32).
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
