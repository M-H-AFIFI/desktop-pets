<p align="center">
  <img src="docs/banner.png" alt="All thirty-five pets, from Mochi to Sunny, sitting on a taskbar" width="760">
</p>

<h1 align="center">Taskbar Companions</h1>

<p align="center">
  Small pixel pets that live on top of your taskbar, on Windows, Linux and macOS.<br>
  They nap, wander, dance to your music, keep you company, and get to work when your coding tools do.
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9p0fnf3xwllr"><img src="https://img.shields.io/badge/Microsoft%20Store-get%20it-0078d4" alt="Get it from the Microsoft Store"></a>
  <a href="https://github.com/M-H-AFIFI/desktop-pets/releases/latest"><img src="https://img.shields.io/github/v/release/M-H-AFIFI/desktop-pets?label=download" alt="Latest release"></a>
  <a href="https://github.com/M-H-AFIFI/desktop-pets/actions/workflows/ci.yml"><img src="https://github.com/M-H-AFIFI/desktop-pets/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-4f6bed" alt="Windows, Linux and macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT License"></a>
</p>

---

Taskbar Companions was called Desktop Pets until version 1.7.1. Only the name changed: updating keeps your pets and settings.

Taskbar Companions is a single small program written in Rust, straight against each system's own windowing: Win32 on Windows, X11 on Linux and AppKit on macOS. There's no browser engine, no runtime to install and nothing running in the background except the pets themselves. Each pet is its own tiny see-through window, so clicks on the empty space around a pet go straight through to whatever is behind it.

## Meet the pets

| | | |
| :---: | :---: | :---: |
| <img src="docs/pets/mochi.gif" width="230" alt="Mochi"><br>**Mochi** the cat<br><sub>Lazy and warm. Naps whenever it can and only gets moving when you do.</sub> | <img src="docs/pets/pip.gif" width="230" alt="Pip"><br>**Pip** the ghost<br><sub>Shy and gentle. Fades out when your cursor gets close, then peeks back. Floats instead of walking.</sub> | <img src="docs/pets/nori.gif" width="230" alt="Nori"><br>**Nori** the penguin<br><sub>Curious and a bit clumsy. Waddles everywhere and slips on nothing.</sub> |
| <img src="docs/pets/biscuit.gif" width="230" alt="Biscuit"><br>**Biscuit** the puppy<br><sub>Playful and loyal. Trots after your cursor and wags at everything.</sub> | <img src="docs/pets/ember.gif" width="230" alt="Ember"><br>**Ember** the dragon<br><sub>Hyper and curious. Chases your cursor, hops everywhere and puffs sparks when it's excited.</sub> | <img src="docs/pets/moss.gif" width="230" alt="Moss"><br>**Moss** the frog<br><sub>Calm and unbothered. Hops instead of walking and naps in the sun.</sub> |
| <img src="docs/pets/bolt.gif" width="230" alt="Bolt"><br>**Bolt** the robot<br><sub>Tidy and diligent. Patrols the taskbar at a steady pace and loves watching code scroll by.</sub> | <img src="docs/pets/clover.gif" width="230" alt="Clover"><br>**Clover** the bunny<br><sub>Jumpy and a bit timid. Hops everywhere and flops its ears while it thinks.</sub> | <img src="docs/pets/bao.gif" width="230" alt="Bao"><br>**Bao** the panda<br><sub>Mellow and always snacking. Waddles slowly, nibbles bamboo and naps right after.</sub> |
| <img src="docs/pets/fig.gif" width="230" alt="Fig"><br>**Fig** the fox<br><sub>Clever and a little sneaky. Darts after your cursor, then pretends it wasn't watching.</sub> | <img src="docs/pets/pebble.gif" width="230" alt="Pebble"><br>**Pebble** the hamster<br><sub>Busy and bouncy. Scurries in quick bursts and stuffs its cheeks with seeds.</sub> | <img src="docs/pets/bramble.gif" width="230" alt="Bramble"><br>**Bramble** the hedgehog<br><sub>Shy but sweet. Backs away when your cursor gets close and blushes behind its spines.</sub> |
| <img src="docs/pets/sesame.gif" width="230" alt="Sesame"><br>**Sesame** the black cat<br><sub>Sleek and a little mysterious. Watches everything with golden eyes, then demands cuddles.</sub> | <img src="docs/pets/olive.gif" width="230" alt="Olive"><br>**Olive** the owl<br><sub>Wise and a little sleepy. Naps often, looks around with big round eyes and flaps her wings when she's happy.</sub> | <img src="docs/pets/lumi.gif" width="230" alt="Lumi"><br>**Lumi** the axolotl<br><sub>Cheerful and easygoing. Smiles at everything, wiggles her frilly gills and paddles along at her own pace.</sub> |
| <img src="docs/pets/kai.gif" width="230" alt="Kai"><br>**Kai** the ninja turtle<br><sub>A young ninja in a red mask. Practises flips and kicks, and tucks into his shell for a nap.</sub> | <img src="docs/pets/rio.gif" width="230" alt="Rio"><br>**Rio** the parrot<br><sub>Loud and proud. Bobs his head, flaps about and squawks at anything that moves.</sub> | <img src="docs/pets/gummy.gif" width="230" alt="Gummy"><br>**Gummy** the jelly bear<br><sub>Wobbly and always grinning. Squishes flat when she dances and bounces back up.</sub> |
| <img src="docs/pets/toast.gif" width="230" alt="Toast"><br>**Toast** the slice of toast<br><sub>Warm and a bit crunchy. The pat of butter on top pops up whenever Toast gets excited.</sub> | <img src="docs/pets/nimbus.gif" width="230" alt="Nimbus"><br>**Nimbus** the rain cloud<br><sub>Drifty and dreamy. Drizzles as it goes and flashes a tiny bolt of lightning when surprised.</sub> | <img src="docs/pets/blip.gif" width="230" alt="Blip"><br>**Blip** the space blob<br><sub>Nosy and friendly. Stares at everything with one big eye and throws its arms up at anything new.</sub> |
| <img src="docs/pets/pom.gif" width="230" alt="Pom"><br>**Pom** the mint puff<br><sub>Soft, round and bouncy. Rolls everywhere it can and squishes flat when it lands.</sub> | <img src="docs/pets/onyx.gif" width="230" alt="Onyx"><br>**Onyx** the wolf pup<br><sub>Brave and loyal, with ice-blue eyes. Trots along the taskbar like it's on patrol and howls at the moon at night.</sub> | <img src="docs/pets/bizzy.gif" width="230" alt="Bizzy"><br>**Bizzy** the bee<br><sub>Always busy and always buzzing. Flies along above the taskbar, hums while it works and only lands for a nap.</sub> |
| <img src="docs/pets/puddle.gif" width="230" alt="Puddle"><br>**Puddle** the rubber duck<br><sub>A rubber duck who loves a good bug story. Sits by your code, listens without judging and quacks when you figure it out.</sub> | <img src="docs/pets/lazlo.gif" width="230" alt="Lazlo"><br>**Lazlo** the sloth<br><sub>A sloth who designs interfaces, one slow pixel at a time. Can't stand clutter, sketches while you work and naps between ideas.</sub> | <img src="docs/pets/praline.gif" width="230" alt="Praline"><br>**Praline** the café lamb<br><sub>A lamb who runs a tiny café on your desktop. Pours tea for anyone who sits still, hums while she bakes and never lets a cup go cold.</sub> |
| <img src="docs/pets/comet.gif" width="230" alt="Comet"><br>**Comet** the cheetah cub<br><sub>A cheetah cub in a red scarf who has never once walked anywhere. Races the cursor, does laps of the taskbar and naps like a dropped sock.</sub> | <img src="docs/pets/squiggle.gif" width="230" alt="Squiggle"><br>**Squiggle** the octopus<br><sub>An octopus in a bowler hat who does eight things at once and finishes about three. Waves at everything with whichever arm is free.</sub> | <img src="docs/pets/mallow.gif" width="230" alt="Mallow"><br>**Mallow** and Dot<br><sub>A girl in a pink raincoat who goes puddle hunting with Dot, a chick who follows her everywhere. Hums when it rains and always has a snack to share.</sub> |
| <img src="docs/pets/yuzu.gif" width="230" alt="Yuzu"><br>**Yuzu** the fox spirit<br><sub>A little fox spirit with a paper lantern that she lights as soon as the sun goes down. Curious about everything, and very proud of her tail.</sub> | <img src="docs/pets/taro.gif" width="230" alt="Taro"><br>**Taro** the tanuki<br><sub>Round, easygoing and never without the leaf on his head. Drums on his belly when the music is good and falls asleep wherever he sits.</sub> | <img src="docs/pets/pickle.gif" width="230" alt="Pickle"><br>**Pickle** the dinosaur<br><sub>A small green dinosaur in a jumper his gran knitted. Tries very hard to roar and mostly squeaks.</sub> |
| <img src="docs/pets/fudge.gif" width="230" alt="Fudge"><br>**Fudge** the bat<br><sub>A tiny brown bat in a stripy scarf. Flutters about above the taskbar and naps wrapped up in her own wings.</sub> | <img src="docs/pets/sunny.gif" width="230" alt="Sunny"><br>**Sunny** the capybara<br><sub>Calm about everything, with an orange balanced on her head. Her favourite thing is a warm bath.</sub> | |

Personality isn't just the bio. Each pet has its own walking speed, energy, sleepiness, curiosity and shyness, and those decide how often it naps, whether it follows your cursor or keeps its distance, and how it moves (Pip floats, Moss and Clover hop, Ember can't sit still, Bramble backs away from the cursor, Pom rolls, Onyx howls at night, Bizzy flies, Lazlo takes its sweet time getting anywhere, Comet never does and would rather curl up and roll, Fudge flutters, Pickle practises his roar and Sunny takes a bath whenever she can).

## What they do

- **Live on the taskbar.** Pets walk along the top edge of the taskbar on whichever monitor they're on, and follow it when you resize the taskbar or change monitors. If your taskbar is on the side or top, or set to auto-hide, they walk along the bottom of the screen instead. The pixel art stays crisp at any display scale. Got more than one screen? Pick which one they live on, or spread them out so each gets its own, from the tray menu or **Settings → General**.
- **Idle like real pets.** They blink, yawn, stretch, flick their tails, wander off, and curl up to sleep with little *z*s. Movement has squash and stretch so it feels soft rather than stiff.
- **Have moods.** Each pet is cheerful, content, bored, lonely, sleepy or grumpy, depending on its day, and the mood shows in what it does: a bored pet reads a little book or hums, a lonely one sighs under a small cloud, a grumpy one stomps off in a huff until you give it a treat. Hover the tray icon to see how everyone feels.
- **Notice you.** Move the mouse near a pet and it looks up; some come over, Pip hides. Click a pet to pet it and you'll get hearts. Drag one anywhere and drop it, even onto another monitor.
- **Work when you work.** Connect Claude Code, Codex, Antigravity, OpenCode or Hermes Agent and the pet you pick sits down at a tiny laptop while the tool is busy, waves a speech bubble when the tool is waiting for you, and celebrates when it's done. Puddle and Lazlo were made for this job, but any pet can do it. Pick who works with which tool under **Settings → Coding buddies**.
- **Join in with your apps.** Turn this on and the pets join in with what you're doing: they watch YouTube with a bowl of popcorn, chat along in Discord with little speech bubbles, cheer while you play a game, type on a tiny laptop while you code, paint at an easel while you draw, scribble in a notepad while you write and read a book while you read. They send little letters while you do your email, count on an abacus in a spreadsheet, study flash cards in Duolingo or Anki, pose for a camera while you look through photos and carry a shopping bag while you shop. They drum along while you make music, snap a clapperboard while you edit video, tick off a checklist in your calendar or to-do app, stick pins in a map while you plan a trip, stir a pot while you follow a recipe and read the paper while you catch up on the news. They build with a little block while you're in Blender or another 3D app, put on headphones for a podcast or an audiobook, open an umbrella while you check the weather and wave a flag while you follow the scores. On a video call they sit quietly with a little mute sign and don't make a sound. It works on Windows, Linux and macOS. It's off until you switch it on.
- **Dance to your music.** Play a song or a video and the pets start bopping along, hopping on the beat and sending up little music notes. When the sound stops, they go back to what they were doing. On Windows you can pick which apps they dance to under **Settings → Activities**, so Spotify gets them going but a video call doesn't, and any pet can sit the dancing out.
- **Play with you.** Wiggle the cursor near a pet and it crouches, wiggles and pounces. Double-click a pet for a trick, click it a few times quickly to tickle it, or toss it and watch it bounce.
- **Play on their own.** They bounce a ball on their heads, chase butterflies, get the zoomies, sneeze, and stretch after a nap. They kick a ball along the taskbar, fold paper planes and run after them, plant a seed, water it and watch it flower, skip with a jump rope, stack blocks until the tower topples and sit down for a cup of tea and a cookie. They fly a kite, play with a yo-yo and blow bubble gum until it pops. Every pet celebrates in its own way when it's done. Two pets that meet sometimes play tag.
- **Play with the taskbar.** Pets sit on the edge of the taskbar swinging their legs, drop a fishing line off it and wait for a bite, duck down behind it and pop up somewhere else, jump when you click the taskbar near them, and look up when an app flashes for your attention. Turn on Ring the hour and a pet rings a little bell on every hour.
- **Climb your windows.** Now and then a happy pet jumps up onto the top of the window you're using and sits there for a while. Drag the window and it rides along; close it and down it comes. Maximised and fullscreen windows are left alone.
- **Have quiet games of their own.** They blow soap bubbles and hop up to pop them, catch snowflakes in winter and wish on a shooting star at night. Wave the cursor over a bubble to pop it.
- **Keep you company.** Step away from the computer and the pets curl up for a nap. Come back and they wake up and run over to say hi. After a long stretch of work, one of them throws you a little celebration.
- **Get sleepy at night.** Late in the evening they nap more and move less. Asleep, they breathe softly, snore now and then and sometimes dream out loud. Yuzu lights her lantern once it's dark.
- **Say hello.** Two pets that bump into each other on the same taskbar stop to greet, and sometimes jump up for a high five.

Every one of these can be switched on or off in **Settings → Activities**.

## Little extras

All of these are in **Settings** (left-click the tray icon) and cost next to nothing when they're off.

- **Dress up.** Give any pet a name of your own, another coat (a white wolf, a green parrot, a snow leopard), spots, stripes, an eye patch or socks, and a beanie, bow, party hat, crown, flower, cap, top hat or glasses in the colour you like. It's the **Dress up** page in Settings on Windows, and in the tray menu on Linux and macOS. The pet's own frames are recoloured and the outfit is placed on its head in every frame, so it still blinks, walks and dances the way it always did.

- **Mute from the tray.** Right-click the tray icon and pick **Mute sounds** when you need some quiet. Pick it again to bring the sounds back.
- **Focus sessions.** Choose **Focus for 25 minutes** in the tray menu or in the Settings sidebar. The pets sit down at their laptops and work with you, stay quiet and hold off on break reminders until the time's up, then they celebrate.
- **Surprise me.** Can't pick who comes out next? The first tile on the Pets page picks a pet that's at home for you.
- **What's new.** After an update, Settings opens once to show what the new version adds. You can find it again any time at the bottom of the Settings sidebar.
- **Treats and happiness.** Every pet has a happiness meter (the hearts in Settings). Petting and treats raise it, and it slowly drifts down if you ignore them. Happy pets have a little more bounce. Give everyone a treat from the tray menu.
- **Break reminder.** Every 30, 45 or 60 minutes a pet brings you a cup of tea and Windows shows a gentle reminder to stand up.
- **Hide during fullscreen.** Pets step aside while a game, a video or a presentation is fullscreen.
- **Ghost mode.** Lets every click pass through the pets, for when you want them around but out of the way.
- **Size.** Five sizes, from tiny to chunky.
- **Light and dark themes.** Follows Windows, or pick one. The tray menu and title bar follow along.
- **Pet sounds.** Every pet has a voice of its own: Mochi purrs, Rio squawks, Toast crunches and Nimbus whooshes. There are little sounds as they go about their day too: a whistle when they fall, a bump when they land, a cheer when your coding tool is done. Switch them off, or pick quiet, medium or loud, under Settings → General, or mute them right from the tray icon.
- **A living tray icon.** The tray icon copies your first pet, walking when it walks and dancing when it dances, and falls asleep while the pets are paused or hidden.
- **Start with Windows.** One switch; it only writes a single value under your user's `Run` key.
- **Updates.** Once at start-up (and once a day) the app asks GitHub whether there's a newer release. If there is, a small card with one of your pets pops up above the clock to ask if you'd like it now; choose **Update now** there, in the tray menu or in Settings → About. The app downloads the new installer, checks it against the release's SHA-256 checksum, closes, updates and opens again, keeping your pets and settings. You can turn the check off.

## Memory use

Measured by CI on a GitHub `windows-latest` runner (Windows Server 2025) with the 1.0.0 release build:

<!-- ram:start -->
| | Working set | Private memory |
| --- | ---: | ---: |
| Idle, two pets out | 16.2 MB | 3.0 MB |
| Claude Code working | 16.2 MB | 3.0 MB |
| Settings window open | 25.5 MB | 6.8 MB |

Working set counts the shared Windows libraries every app loads; private memory is roughly what Taskbar Companions holds on its own.
<!-- ram:end -->

The CI job starts the app, waits, fakes a Claude Code session, opens Settings, and records the working set and private bytes at each step. You can run the same script yourself with `pwsh tools/smoke-test.ps1`.

## Install

### Microsoft Store

The simplest way on Windows 10 and 11 is [Taskbar Companions on the Microsoft Store](https://apps.microsoft.com/detail/9p0fnf3xwllr). Click **Get** (or **Install** in the Store app) and it shows up in the Start menu when it's done. The Store keeps it up to date for you, and it picks up the pets and settings from an install made with the setup below.

### Setup from GitHub

1. Download `desktop-pets-vX.Y.Z-setup.exe` from the [latest release](https://github.com/M-H-AFIFI/desktop-pets/releases/latest).
2. Run it. Setup explains what Taskbar Companions does, then lets you choose whether to start it with Windows and add a desktop shortcut. It installs for your user only, into `%LOCALAPPDATA%\Programs\Taskbar Companions`, so it doesn't need administrator rights. An install from before 1.7.1 stays in its `Desktop Pets` folder.
3. Taskbar Companions opens when setup finishes, and it's in the Start menu from then on.

The installer isn't code-signed yet, so SmartScreen may show "Windows protected your PC" the first time. Click **More info**, then **Run anyway**. Each release lists SHA-256 checksums if you'd like to check the download first:

```powershell
Get-FileHash .\desktop-pets-v1.3.0-setup.exe -Algorithm SHA256
```

To uninstall, open **Settings → Apps → Installed apps** in Windows, find Taskbar Companions and choose **Uninstall**. It removes the app, its shortcuts and the "Start with Windows" entry, then asks whether to delete your settings in `%APPDATA%\desktop-pets` too.

**Portable copy.** Each release also has `desktop-pets-vX.Y.Z-windows-x64.exe`, a single file that runs without installing. Put it somewhere it can stay and double-click it. If you choose **Update now** in a portable copy, it installs Taskbar Companions the usual way and opens the installed copy, so you can delete the portable `.exe` afterwards. To remove it, quit from the tray menu, turn off "Start with Windows" if you'd switched it on, and delete the `.exe` and `%APPDATA%\desktop-pets`.

### Linux and macOS in one line

Paste this into a terminal. It downloads the latest release, checks it against its SHA-256, installs it for you alone (no `sudo`) and starts the pets. Running it again updates them.

```sh
curl -fsSL https://raw.githubusercontent.com/M-H-AFIFI/desktop-pets/main/installer/get.sh | sh
```

On macOS it updates the copy in Applications if you have one there, and otherwise puts the app in `~/Applications`. Prefer to do it by hand? The steps are below.

### Linux

1. Download `desktop-pets-vX.Y.Z-linux-x64.tar.gz` from the [latest release](https://github.com/M-H-AFIFI/desktop-pets/releases/latest) and unpack it.
2. In the unpacked folder, run `./install.sh`. It installs for your user only, into `~/.local`, with no `sudo`.
3. Open Taskbar Companions from your apps. Everything is set from the paw icon in the tray: pets, size, sounds, activities and starting at login.

It needs an X11 session or XWayland, which nearly every desktop has. On GNOME the tray icon needs the *AppIndicator and KStatusNotifierItem Support* extension. To uninstall, run `./install.sh --remove`; your settings stay in `~/.config/desktop-pets`.

### macOS

1. Download `desktop-pets-vX.Y.Z-macos.zip` from the [latest release](https://github.com/M-H-AFIFI/desktop-pets/releases/latest) and open it to get **Desktop Pets.app**, which the Finder shows as Taskbar Companions. It runs on Apple Silicon and Intel Macs with macOS 11 or later.
2. Move it to Applications.
3. The app isn't notarized by Apple yet, so the first time, right-click it, choose **Open**, then **Open** again.

Everything is set from the paw icon in the menu bar. To uninstall, quit it from that menu and move the app to the Bin; your settings are in `~/Library/Application Support/Desktop Pets`.

### What's different on Linux and macOS

The pets, their animations, voices, games, coding buddies and joining in with your apps all work the same. A few things are Windows-only for now:

- Settings live in the tray menu instead of a Settings window.
- The pets don't dance to music.
- Dress up is in the tray menu, and a pet's new name goes in the settings file as a line like `name.onyx = Shadow`.
- On macOS, the app knows which app is in front but not its window titles, so a YouTube tab looks like any other browser tab.
- On Linux, climbing onto windows needs X11. Under Wayland the pets stay on the floor.

**Coming from 1.1.0?** 1.1.0 can't install updates by itself, so run the latest setup once. If you were using the portable `.exe`, you can delete it afterwards, and copy the coding buddy setup again from Settings → Coding buddies so the hooks point to the installed copy.

Updates install themselves on all three. When one is out, a notification asks whether to update now, and **Update now** is in the tray menu too: the new version is downloaded, checked against its SHA-256 and swapped in, and the pets restart on it. If the app can't replace itself (say it's running from a read-only folder), the menu takes you to the release page instead.

## Using it

- **Left-click the tray icon** to open Settings.
- **Right-click the tray icon** (or a pet) for the quick menu: choose pets, pick a coding buddy, give treats, call them over, start play time, start a focus session, mute sounds, pause, quit.
- **Click a pet** to pet it. **Double-click** for a trick. **Drag** to move it, and let go mid-swing to toss it.

Settings live in `%APPDATA%\desktop-pets\config.ini`. It's plain text with comments, so you can also edit it by hand while the app is closed.

```ini
pets = mochi, sesame, bolt
claude = bolt
codex = pip
antigravity = ember
opencode = fig
hermes = none
size = 3
theme = system
hide_in_fullscreen = true
break_reminder = 0
click_through = false
check_for_updates = true
dance_to_music = true
play_with_cursor = true
welcome_back = true
cheer_you_on = true
greet_each_other = true
wander = true
sleepy_at_night = true
```

## Coding buddies

Taskbar Companions listens for hook events from your coding tools. The tool runs `desktop-pets.exe hook …` on each event; that tiny process passes a one-line message to the running app and exits. Nothing is sent anywhere else, and if the app isn't running the hook does nothing.

Open **Settings → Coding buddies**, pick a pet for each tool and press **Copy setup**. The line under each tool says where the text goes. Or print every snippet from a terminal:

```powershell
desktop-pets.exe hooks
```

### Claude Code

Paste the snippet into `~/.claude/settings.json` (merge it with any `hooks` you already have). It registers async hooks for prompt submit, tool use, permission prompts and stop, so your pet starts working when Claude does, asks for attention when Claude is waiting on you, and relaxes when it's finished. The hooks run asynchronously, so they never slow Claude down.

### Codex

Add the snippet to `~/.codex/hooks.json` (or `$CODEX_HOME/hooks.json`). Codex only runs hooks you've trusted, so open `/hooks` once in the Codex CLI, or Settings → Hooks in the Codex app, and trust them. The hooks run async: the pet works through prompts and tool calls, asks for attention on permission requests, and celebrates when Codex stops.

### Antigravity

Save the snippet as `~/.gemini/config/hooks.json`. It does the same for Antigravity's agent: busy while it plans and calls tools, done when it stops.

### OpenCode

OpenCode uses plugins rather than command hooks, so the setup is a small JavaScript file. Save it as `~/.config/opencode/plugins/desktop-pets.js` and restart OpenCode. It listens for session and permission events and calls `desktop-pets.exe hook opencode …` the same way the other tools do. The one file works with OpenCode 2 and with OpenCode 1.18.29 or newer.

### Hermes Agent

Add the `hooks:` block to `~/.hermes/config.yaml` (merge it with any hooks you already have). The first time each hook runs, Hermes asks whether to allow it; say yes once and it remembers. The pet works through model and tool calls, asks for attention on approval requests, and celebrates when a turn finishes.

If you move the `.exe`, or switch from the portable copy to the installed one, copy the setup again so the path in the hooks is right.

### Local models with Unsloth

Unsloth doesn't have hooks of its own, but `unsloth start` opens Claude Code, OpenCode or Hermes on a model running on your own machine without touching their settings files. So once a tool is set up above, starting it with `unsloth start claude` (or `opencode`, `hermes`) brings your buddy along too. Codex is the odd one out: under `unsloth start codex` it runs from a temporary home folder, so it won't see your `hooks.json` there.

## Building from source

You need [Rust](https://rustup.rs) 1.80 or newer, or 1.87 on Linux. The same commands work on Linux and macOS, where the program is `target/release/desktop-pets`.

```powershell
git clone https://github.com/M-H-AFIFI/desktop-pets
cd desktop-pets
cargo build --release
.\target\release\desktop-pets.exe
```

`cargo test` runs on any OS. `sh tools/package-linux.sh` and `sh tools/package-macos.sh` build the Linux and macOS downloads. You can also cross-compile from Linux with `rustup target add x86_64-pc-windows-gnu` and the MinGW toolchain.

### How it's put together

| Path | What's there |
| --- | --- |
| `pets/*.pet` | The pets: palette, personality and every animation frame as plain text, one character per pixel |
| `src/pet.rs` | Behaviour: moods, wandering, reactions, squash and stretch, effects |
| `src/looks.rs`, `pets/outfits.pet` | Dress up: coats, patterns, outfits and names |
| `src/sprite.rs`, `src/raster.rs` | Sprite parser and a small software rasteriser with anti-aliased shapes |
| `src/activity.rs`, `src/hooks.rs` | Coding tool events and the hook snippets |
| `src/music.rs` | Finds the beat in the speaker level so the pets can dance |
| `src/win/` | Everything Windows: pet windows, tray, Settings, update check |
| `src/desk/` | Linux (`x11.rs`) and macOS (`mac.rs`): pet windows, tray menu, update check |
| `tools/previews.py` | Renders the GIFs above and the app icon from the `.pet` files |

Want to draw a new pet? Copy one of the `.pet` files, change the palette and frames, add it to the list in `src/sprite.rs`, and run `python tools/previews.py` to see it. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Releases

Taskbar Companions uses [semantic versioning](https://semver.org). Every release is built from a tag by GitHub Actions, with the Windows setup and `.exe`, the Linux and macOS downloads, and their SHA-256 checksums attached. See [CHANGELOG.md](CHANGELOG.md) for what changed and [RELEASING.md](RELEASING.md) for how a release is cut.

## Privacy

The only network request the app ever makes is the update check: one HTTPS request to `api.github.com` for the latest release of this repository, which you can switch off. No analytics, no accounts, no telemetry.

On Windows, dancing works from how loud your speakers are, or how loud the apps you picked are, the same numbers the Windows volume mixer shows. The app never hears or records what's playing, and nothing about it leaves your computer. Turn off "Dance to music and videos" and it stops checking altogether.

Joining in with your apps is off until you turn it on. When it's on, every two seconds the app reads the name and window title of the app in front, decides on your computer whether it looks like a video, a chat app, a game or a code editor, and forgets it straight away. Nothing is saved or sent anywhere. When it's off, the app doesn't look at other windows at all.

## License

[MIT](LICENSE) © 2026 M.H. Afifi

The pets and their animations are original artwork made for this project and are covered by the same license.
