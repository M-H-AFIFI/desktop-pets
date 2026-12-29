<p align="center">
  <img src="docs/banner.png" alt="Forty-two pixel pets sitting on three taskbars, from Mochi the cat to Puck the seal pup" width="760">
</p>

<h1 align="center">Taskbar Companions</h1>

<p align="center">
  Forty-two pixel pets that live on top of your taskbar, on Windows, Linux and macOS.<br>
  They nap, they bicker, they dance on the beat and they get to work when you do.
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9p0fnf3xwllr"><img src="https://img.shields.io/badge/Microsoft%20Store-get%20it-0078d4" alt="Get it from the Microsoft Store"></a>
  <a href="https://github.com/M-H-AFIFI/desktop-pets/releases/latest"><img src="https://img.shields.io/github/v/release/M-H-AFIFI/desktop-pets?label=download" alt="Latest release"></a>
  <a href="https://github.com/M-H-AFIFI/desktop-pets/actions/workflows/ci.yml"><img src="https://github.com/M-H-AFIFI/desktop-pets/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-4f6bed" alt="Windows, Linux and macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT License"></a>
</p>

---

It's one small program, about 3 MB, written in Rust straight against each system's own windows: Win32, X11 and AppKit. No browser engine and no runtime to install. Every pet is a tiny see-through window of its own, so clicks beside a pet go to whatever is behind it.

(It was called Desktop Pets until 1.7.1. If you remember that name, your pets remember you: updating keeps them and your settings.)

## Meet the pets

| | | |
| :---: | :---: | :---: |
| <img src="docs/pets/mochi.gif" width="230" alt="Mochi"><br>**Mochi** the cat<br><sub>Lazy and warm. Naps whenever it can and only gets moving when you do.</sub> | <img src="docs/pets/pip.gif" width="230" alt="Pip"><br>**Pip** the ghost<br><sub>Shy and gentle. Fades out when your cursor gets close, then peeks back. Floats instead of walking.</sub> | <img src="docs/pets/nori.gif" width="230" alt="Nori"><br>**Nori** the penguin<br><sub>Curious and a bit clumsy. Waddles everywhere and slips on nothing.</sub> |
| <img src="docs/pets/biscuit.gif" width="230" alt="Biscuit"><br>**Biscuit** the puppy<br><sub>Playful and loyal. Trots after your cursor and wags at everything.</sub> | <img src="docs/pets/ember.gif" width="230" alt="Ember"><br>**Ember** the dragon<br><sub>Hyper and curious. Chases your cursor, hops everywhere and puffs sparks when it's excited.</sub> | <img src="docs/pets/moss.gif" width="230" alt="Moss"><br>**Moss** the frog<br><sub>Calm and unbothered. Hops instead of walking and naps in the sun.</sub> |
| <img src="docs/pets/bolt.gif" width="230" alt="Bolt"><br>**Bolt** the robot<br><sub>Tidy and diligent. Patrols the taskbar at a steady pace and loves watching code scroll by.</sub> | <img src="docs/pets/clover.gif" width="230" alt="Clover"><br>**Clover** the bunny<br><sub>Jumpy and a bit timid. Hops everywhere and flops its ears while it thinks.</sub> | <img src="docs/pets/bao.gif" width="230" alt="Bao"><br>**Bao** the panda<br><sub>Mellow and always snacking. Waddles slowly, nibbles bamboo and naps right after.</sub> |
| <img src="docs/pets/fig.gif" width="230" alt="Fig"><br>**Fig** the fox<br><sub>Clever and a little sneaky. Darts after your cursor, then pretends it wasn't watching.</sub> | <img src="docs/pets/pebble.gif" width="230" alt="Pebble"><br>**Pebble** the hamster<br><sub>Busy and bouncy. Scurries in quick bursts and stuffs its cheeks with seeds.</sub> | <img src="docs/pets/bramble.gif" width="230" alt="Bramble"><br>**Bramble** the hedgehog<br><sub>Shy but sweet. Backs away when your cursor gets close and blushes behind its spines.</sub> |
| <img src="docs/pets/sesame.gif" width="230" alt="Sesame"><br>**Sesame** the black cat<br><sub>Sleek and a little mysterious. Watches everything with golden eyes, then demands cuddles.</sub> | <img src="docs/pets/olive.gif" width="230" alt="Olive"><br>**Olive** the owl<br><sub>Wise and a little sleepy. Naps often, looks around with big round eyes and flaps her wings when she's happy.</sub> | <img src="docs/pets/lumi.gif" width="230" alt="Lumi"><br>**Lumi** the axolotl<br><sub>Cheerful and easygoing. Smiles at everything, wiggles her frilly gills and paddles along at her own pace.</sub> |
| <img src="docs/pets/kai.gif" width="230" alt="Kai"><br>**Kai** the ninja turtle<br><sub>A young ninja turtle in a red mask. Practises flips and kicks, and tucks into his shell for a nap.</sub> | <img src="docs/pets/rio.gif" width="230" alt="Rio"><br>**Rio** the parrot<br><sub>A chatty red parrot. Bobs its head to every song, flaps about when happy and squawks hello.</sub> | <img src="docs/pets/gummy.gif" width="230" alt="Gummy"><br>**Gummy** the jelly bear<br><sub>A bouncy raspberry jelly bear with a huge grin. Wobbles when it laughs and squishes flat when it lands.</sub> |
| <img src="docs/pets/toast.gif" width="230" alt="Toast"><br>**Toast** the slice of toast<br><sub>A warm slice of toast with a pat of butter on top. Pops up when it's excited and loves a morning stretch.</sub> | <img src="docs/pets/nimbus.gif" width="230" alt="Nimbus"><br>**Nimbus** the rain cloud<br><sub>A soft little rain cloud. Drizzles as it drifts along and makes a tiny flash of lightning when it's surprised.</sub> | <img src="docs/pets/blip.gif" width="230" alt="Blip"><br>**Blip** the space blob<br><sub>A tiny green space blob with one big eye. Its antenna glows while it's awake, and it throws up its arms at anything new.</sub> |
| <img src="docs/pets/pom.gif" width="230" alt="Pom"><br>**Pom** the mint puff<br><sub>Soft, round and bouncy. Rolls everywhere it can and squishes flat when it lands.</sub> | <img src="docs/pets/onyx.gif" width="230" alt="Onyx"><br>**Onyx** the wolf pup<br><sub>Brave and loyal, with ice-blue eyes. Trots along the taskbar like it's on patrol and howls at the moon at night.</sub> | <img src="docs/pets/bizzy.gif" width="230" alt="Bizzy"><br>**Bizzy** the bee<br><sub>Always busy and always buzzing. Flies along above the taskbar, hums while it works and only lands for a nap.</sub> |
| <img src="docs/pets/puddle.gif" width="230" alt="Puddle"><br>**Puddle** the rubber duck<br><sub>A rubber duck who loves a good bug story. Sits by your code, listens without judging and quacks when you figure it out.</sub> | <img src="docs/pets/lazlo.gif" width="230" alt="Lazlo"><br>**Lazlo** the sloth<br><sub>A sloth who designs interfaces, one slow pixel at a time. Can't stand clutter, sketches while you work and naps between ideas.</sub> | <img src="docs/pets/praline.gif" width="230" alt="Praline"><br>**Praline** the café lamb<br><sub>A lamb who runs a tiny café on your desktop. Pours tea for anyone who sits still, hums while she bakes and never lets a cup go cold.</sub> |
| <img src="docs/pets/comet.gif" width="230" alt="Comet"><br>**Comet** the cheetah cub<br><sub>A cheetah cub in a red scarf who has never once walked anywhere. Races the cursor, does laps of the taskbar and naps like a dropped sock.</sub> | <img src="docs/pets/squiggle.gif" width="230" alt="Squiggle"><br>**Squiggle** the octopus<br><sub>An octopus in a bowler hat who does eight things at once and finishes about three. Waves at everything with whichever arm is free.</sub> | <img src="docs/pets/mallow.gif" width="230" alt="Mallow"><br>**Mallow** and Dot<br><sub>A girl in a pink raincoat who goes puddle hunting with Dot, a chick who follows her everywhere. Waves at everyone, hums when it rains and always has a snack to share.</sub> |
| <img src="docs/pets/yuzu.gif" width="230" alt="Yuzu"><br>**Yuzu** the fox spirit<br><sub>A little fox spirit who carries a paper lantern and lights it as soon as the sun goes down. Curious about everything, and very proud of her tail.</sub> | <img src="docs/pets/taro.gif" width="230" alt="Taro"><br>**Taro** the tanuki<br><sub>A round little tanuki who keeps a leaf on his head for luck. Drums on his belly when the music is good and falls asleep wherever he sits down.</sub> | <img src="docs/pets/pickle.gif" width="230" alt="Pickle"><br>**Pickle** the dinosaur<br><sub>A small green dinosaur in a jumper his gran knitted. Tries very hard to roar and mostly squeaks. Loves a nap after a snack.</sub> |
| <img src="docs/pets/fudge.gif" width="230" alt="Fudge"><br>**Fudge** the bat<br><sub>A tiny brown bat in a stripy scarf. Flutters about above the taskbar, is scared of nothing except loud noises, and naps wrapped up in her own wings.</sub> | <img src="docs/pets/sunny.gif" width="230" alt="Sunny"><br>**Sunny** the capybara<br><sub>A calm capybara who balances an orange on her head and never drops it. Nothing bothers her much. Her favourite thing is a warm bath.</sub> | <img src="docs/pets/winkle.gif" width="230" alt="Winkle"><br>**Winkle** the butterfly<br><sub>A butterfly who settles on windows, on your cursor and on anybody who sits still long enough. The wings do as they please.</sub> |
| <img src="docs/pets/saffron.gif" width="230" alt="Saffron"><br>**Saffron** the phoenix<br><sub>A young phoenix. Every so often he goes up in flames, on purpose, and climbs out of the ashes rather pleased with himself.</sub> | <img src="docs/pets/glim.gif" width="230" alt="Glim"><br>**Glim** the anglerfish<br><sub>An anglerfish from a very long way down. Swims through the air as if nobody had told him, and keeps the light on for you.</sub> | <img src="docs/pets/pesto.gif" width="230" alt="Pesto"><br>**Pesto** the chameleon<br><sub>A chameleon with one eye on you and one on everything else. Two steps forward, one back, and nobody has ever seen the tongue coming.</sub> |
| <img src="docs/pets/juno.gif" width="230" alt="Juno"><br>**Juno** the astronaut<br><sub>Came down from orbit for a look round and never quite got used to the gravity. Plants a flag on anything flat.</sub> | <img src="docs/pets/cobble.gif" width="230" alt="Cobble"><br>**Cobble** the golem<br><sub>A small golem who was a wall for eight hundred years. His arms aren't attached, which turns out to be useful.</sub> | <img src="docs/pets/puck.gif" width="230" alt="Puck"><br>**Puck** the seal pup<br><sub>A seal pup with somewhere to be and no legs to get there with. Will balance anything on his nose if you clap.</sub> |

The words under each pet aren't just decoration. Every pet has its own speed, energy, sleepiness, curiosity and shyness, and those decide how it spends its day. Pip floats, Moss hops, Bramble backs away from your cursor, Lazlo gets there when he gets there and Comet has never walked anywhere.

Each one also has a party piece of its own, a favourite snack and one thing on your PC it can't resist. Mochi wants the box when a download lands. Sesame lies down on the keyboard when you write.

## What they do

- **Live on the taskbar.** They follow it when you move it, resize it or change screens. With a taskbar on the side, on top or hiding itself, they walk along the bottom of the screen instead. With more than one screen, pick one or let them spread out.
- **Dance on the beat.** The app finds the tempo of what's playing and the pets step on it, not somewhere near it. Two or more dance in a row, and when the song stops so do they. Windows only for now.
- **Mind your hands.** Click to pet one, press and hold for a hug, double-click for its party piece. Hold the cursor still just above a head and it jumps up to boop it. Throw one and it does a somersault. Shake one and it gets dizzy, so maybe don't.
- **Join in.** Popcorn for films, a pad for games, an apron for recipes, an umbrella for the weather, glasses for code. There are 27 kinds of apps they know, from anime to spreadsheets, and in a call they sit still and keep quiet. Off until you switch it on.
- **Notice things.** A low battery, a USB stick, a finished download, a Recycle Bin that needs emptying, the internet going down, the volume turned right up. Each has its own switch.
- **Sit with your coding tools.** Claude Code, Codex, Antigravity, OpenCode or Hermes Agent can each have a buddy that types along while the tool is busy, waves when it's waiting for you and celebrates when it's done. [How to set that up](#coding-buddies).
- **Have moods.** Cheerful, content, bored, lonely, sleepy or grumpy, depending on the day you've given them. A treat fixes most of it.
- **Get on with their own lives.** They play tag, fly kites, plant a seed and wait for the flower, fold paper planes, fish off the edge of the taskbar, climb onto the window you're using and ride along when you drag it.
- **Know when you're gone.** They curl up when you step away and come running when you're back. Late in the evening they nap more.

Everything here has a switch in Settings, so you can have three pets who do nothing but sleep if that's what you need.

## Dressing up

Any pet can have a name of your own, a different coat, one of 16 markings, new eyes, a hat, glasses, clothes and something to carry. There are 20 colours to do it in, 17 hats, 13 things to wear and 10 to hold. Yuzu's lantern comes in six shapes and any colour, and once it's dark it lights up the taskbar around her. Pickle's jumper, Fudge's scarf and Sunny's orange can be changed too.

It's the **Dress up** page in Settings on Windows, and the Dress up menu in the tray on Linux and macOS.

## Seasons

Turn them on and the taskbar gets weather: snow that settles and takes footprints, blossom in spring, fireflies on summer nights and leaves to kick through in autumn. Follow the calendar (there's a switch for the southern half of the world) or keep it winter all year. Clicks go straight through it, and it stays away from full-screen apps.

## The diary

Each pet keeps one: how long it has been out, how much of that it slept, what got it going (music, videos, code, games, you) and how many pats and treats it has had. It's a small file on your PC. Clear it or switch it off from the same page.

## Little extras

- **Focus.** 25 minutes of quiet. The pets get their laptops out and work next to you, then celebrate when the time's up.
- **Breaks.** Every 30, 45 or 60 minutes one of them comes over and does its stretches at you.
- **Voices.** Every pet has one: a squawk for the parrot, a ribbit for the frog, a crunch for the toast. All soft, and there's a mute in the tray menu.
- **The tray icon** is your first pet. It walks when they walk, and sleeps when they're away.
- **Out of the way.** They hide while something is full screen, and there's a switch that lets every click pass through them.
- **Updates.** Once a day the app asks GitHub whether there's a new version, and asks you before doing anything about it. The Store copy leaves that to the Store.

## Memory use

Measured by CI on a GitHub `windows-latest` runner (Windows Server 2025) with the 1.9.0 release build:

<!-- ram:start -->
| | Working set | Private memory |
| --- | ---: | ---: |
| Idle, two pets out | 25.5 MB | 5.0 MB |
| Claude Code working | 25.5 MB | 5.0 MB |
| Settings window open | 38.2 MB | 11.4 MB |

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

The pets, their voices, dressing up, seasons, the diary's counting, coding buddies and joining in with your apps all work. These don't yet:

- Settings live in the tray menu instead of a window, so the diary has no page to read it on. The numbers are in `stats.ini`, next to the config file.
- The pets don't dance to music and don't notice the volume. On a Mac they only notice USB drives: the rest it keeps to itself.
- A pet's new name goes in the settings file, as a line like `name.onyx = Shadow`.
- On macOS the app sees which app is in front but not its window titles, so a YouTube tab looks like any other tab.
- On Linux, climbing onto windows needs X11. Under Wayland the pets stay on the floor.

**Coming from 1.1.0?** 1.1.0 can't install updates by itself, so run the latest setup once. If you were using the portable `.exe`, you can delete it afterwards, and copy the coding buddy setup again from Settings → Coding buddies so the hooks point to the installed copy.

Updates install themselves on all three. When one is out, a notification asks whether to update now, and **Update now** is in the tray menu too: the new version is downloaded, checked against its SHA-256 and swapped in, and the pets restart on it. If the app can't replace itself (say it's running from a read-only folder), the menu takes you to the release page instead.

## Using it

- **Left-click the tray icon** for Settings.
- **Right-click the tray icon** or a pet for the menu: treats, a call to come over, play time, focus, sounds, a break from the pets.
- **Click** a pet to pet it, **hold** for a hug, **double-click** for its party piece, **drag** to move it and let go mid-swing to throw it.

Settings live in `%APPDATA%\desktop-pets\config.ini`. It's plain text with comments, so you can also edit it by hand while the app is closed.

```ini
pets = mochi, yuzu, winkle
size = 3
theme = system
claude = mochi
dance_to_music = true
keep_time = true
season = auto
name.yuzu = Marmalade
coat.mochi = smoke
pattern.mochi = freckles ginger
wear.mochi = jumper cherry
carry.yuzu = lantern star cherry honey night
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
| `src/pet.rs`, `src/pet/` | What a pet does all day: moods, walks, dancing, hands, hobbies, its own moves |
| `src/looks.rs`, `src/looks/`, `pets/outfits.pet`, `pets/carry.pet` | Dressing up: coats, markings, eyes, clothes and things to carry |
| `src/sprite.rs`, `src/raster.rs` | Reads the drawings, and a small rasteriser with smooth edges |
| `src/scene.rs`, `src/around.rs` | Works out what you're doing, and what's going on with the PC |
| `src/music.rs`, `src/win/listen.rs` | Finds the tempo and says when the next beat is due |
| `src/season.rs`, `src/air.rs` | Snow, petals, fireflies and leaves |
| `src/stats.rs` | The diary's counting |
| `src/sound/` | Every voice and noise, worked out in code. There isn't a sound file in here |
| `src/activity.rs`, `src/hooks.rs` | Coding tool events and the hook snippets |
| `src/ui/` | Settings, the menu and the notices, drawn from scratch and the same on any system |
| `src/win/` | Everything Windows: pet windows, tray, the windows the UI is drawn in, updates |
| `src/desk/` | Linux (`x11.rs`) and macOS (`mac.rs`): pet windows, tray menu, updates |
| `tools/previews.py` | Makes the pictures above and the app icon from the `.pet` files |

Want to draw a new pet? Copy one of the `.pet` files, change the palette and frames, add it to the list in `src/sprite.rs`, and run `python tools/previews.py` to see it. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Releases

Taskbar Companions uses [semantic versioning](https://semver.org). Every release is built from a tag by GitHub Actions, with the Windows setup and `.exe`, the Linux and macOS downloads, and their SHA-256 checksums attached. See [CHANGELOG.md](CHANGELOG.md) for what changed and [RELEASING.md](RELEASING.md) for how a release is cut.

## Privacy

There's no account, no analytics and nothing to sign up for. The only thing the app ever asks the internet is whether there's a new version: one request to `api.github.com`, once a day, and you can switch it off. The Store copy doesn't even do that.

Everything else happens on your PC and stays there.

- **Your music.** To find the beat, the app listens to what your PC is playing while the pets dance. It works that out in memory and forgets it straight away. No sound is ever saved, and none of it leaves your PC. Your microphone isn't used. Turn off **Keep time with the music** and they go by how loud it is instead, the number the volume mixer shows. Turn off **Dance to music and videos** and they leave your music alone.
- **Your apps.** Joining in is off until you turn it on. When it's on, the app reads the name and window title of whatever is in front every two seconds, decides whether that looks like a film, a chat or a spreadsheet, and forgets it.
- **Your PC.** The battery, USB drives, the internet, the volume and the Recycle Bin are only looked at: is it low, is it full, is it there. For downloads, which start switched off, it counts the finished files in your Downloads folder. It never opens them. Each has its own switch, and anything switched off isn't looked at.
- **The diary.** Minutes, pats and treats, in one small text file next to your settings (`%APPDATA%\desktop-pets\stats.ini`). It says "music, 40 minutes". It doesn't say which songs, which videos or which apps.

## License

[MIT](LICENSE) © 2026 M.H. Afifi

The pets and their animations are original artwork made for this project and are covered by the same license.
