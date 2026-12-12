# Changelog

All notable changes to Desktop Pets are listed here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.4.0] - 2026-12-12

Pom and Onyx join the gang, pets have moods and hobbies, and they join in with more of your apps. There's a lot more to see and hear, and Linux and macOS now update themselves.

### Added

- Pom, a soft, round mint puff with a little sprout on top. Pom bounces along, rolls when it's in a hurry, squishes flat when it lands and talks in breathy little puffs.
- Onyx, a black wolf pup with ice-blue eyes and a pale grey chest. Onyx trots along the taskbar like it's on patrol, wags its bushy tail, and at night sits back and howls at the moon.
- Blip, a tiny green space blob with one big eye and an antenna that glows while it's awake. It throws its arms up at anything new and talks in spacey warbles.
- Moods. Each pet is cheerful, content, bored, lonely, sleepy or grumpy, depending on how its day is going. Leave them alone for a while and they get bored, then lonely. Toss them around too hard and they get grumpy until you give them a treat. Late at night they get sleepy. Hover the tray icon to see how everyone feels.
- Things to do that fit the mood: reading a little book, humming a tune, twirling on the spot, sighing under a small cloud, stomping off in a huff, and hiccups after a treat that come in threes.
- Hobbies. Pets kick a ball along the taskbar and score, fold paper planes and run after them, and plant a seed, water it and watch it come up as a flower.
- More apps to join in with. Pets paint at a little easel while you draw in apps like Krita, GIMP, Photoshop, Figma or Canva, scribble in a notepad while you write in Word, Google Docs, Notion or Obsidian, and read a book of their own while you read a PDF or an e-book. On a Zoom, Teams, Webex or Google Meet call they sit quietly with a little mute sign and make no sound until it's over. This works on Windows, Linux and macOS, though macOS doesn't share window titles, so there a call is only spotted in apps made just for calls, like FaceTime or Webex.
- Rolling. Round pets like Pom roll along when they're in a hurry and pop back upright at the end.
- Sixteen new sounds: hums, sighs, coos, huffs, gasps, whirls, rolls, page turns, hiccups, snores, squishes, howls, kicks, swooshes, drips and scribbles.
- Update now on Linux and macOS. When an update is out, the tray menu downloads it, checks it against its SHA-256, swaps it in and restarts the pets on the new version. If it can't, it opens the release page as before.
- A one-line installer for Linux and macOS: `curl -fsSL https://raw.githubusercontent.com/M-H-AFIFI/desktop-pets/main/installer/get.sh | sh`. Run it again to update.

### Changed

- Smoother movement. Pets lean into their steps and runs, swing from the cursor when you carry them, tilt as they fall and breathe gently while they rest. The breathing only redraws when it shows, so it costs next to nothing.
- Every sound has a little room around it, a touch of warmth and a softer ending, and plays very slightly differently each time so repeated sounds don't feel stuck.
- Squishy pets flatten more when they land and bounce back further.
- Pets gasp instead of boing when you click the taskbar next to them.
- The tray tooltip says how the pets are feeling.
- `install.sh` on Linux takes `--start` or `--no-start` and no longer waits for an answer when there's nobody at the keyboard.
- The Pets page fits all 23 pets on one screen, six to a row.
- The release build stops early when a release's tag doesn't start with v or doesn't match the app's version, so a mistyped tag can't publish a release with nothing to download.

## [1.3.0] - 2026-12-11

Desktop Pets comes to Linux and macOS, pets join in with what you're doing, five new friends, a voice for every pet, and lots more to do.

### Added

- Desktop Pets for Linux and macOS. On Linux, unpack the download and run `./install.sh`; it installs for your user only, with no sudo. On macOS, open **Desktop Pets.app** (Apple Silicon and Intel, macOS 11 or later). The pets live on your panel or Dock, and everything is set from the paw icon in the tray or menu bar. Settings are in the tray menu, the pets don't dance to music yet, and updates open the release page instead of installing themselves.
- Pets join in with your apps. Put on a YouTube video and a pet sits down to watch with a bowl of popcorn, laughing and jumping at the good bits. Open Discord or another chat app and it chats along with little speech bubbles. Start a game and it plays along, cheering when it wins a round. Open a code editor and it gets typing on its laptop. It's off until you turn it on, either on the What's new page or under Settings → Activities, and you can switch it off again any time. When it's on, only the name and title of the app in front are looked at, on your computer, and nothing is kept or sent anywhere. When it's off, Desktop Pets doesn't look at other windows at all.
- Kai, a young ninja turtle in a red mask. He practises flips and kicks, and tucks into his shell for a nap.
- Rio, a bright red parrot with blue and yellow wings. He bobs his head, flaps about and squawks.
- Gummy, a wobbly raspberry jelly bear with a huge grin who squishes flat when she dances.
- Toast, a slice of toast with a pat of butter on top. The butter pops up when Toast gets excited.
- Nimbus, a little rain cloud who drizzles as it walks and flashes a tiny bolt of lightning when it's surprised.
- A voice for every pet. Each one now sounds like itself: Mochi purrs, Pip goes ooo, Rio squawks, Gummy wobbles, Toast crunches and Nimbus whooshes.
- The tray icon comes alive. It copies your first pet, walking when it walks and dancing when it dances, and falls asleep while the pets are paused or hidden.
- Quiet games of their own: blowing soap bubbles and hopping up to pop them, catching snowflakes on their tongues in winter, and wishing on a shooting star at night. Wave the cursor over a bubble to pop it.
- Tricks. Double-click a pet and it does a little trick: a spin, a big jump with stars, a wiggle, or a crouch and a twirl.
- Tickles. Click a pet a few times quickly and it giggles and wriggles.
- Bouncy tosses. Throw a pet and it bounces when it lands. Drop it from high up and it sits there a little dizzy for a moment.
- Games of their own: bouncing a ball on their head, chasing butterflies and running around with the zoomies.
- Tag. Two pets that meet sometimes start a game of tag and chase each other along the taskbar.
- Hide and peek. Pets duck down behind the taskbar, sneak along under it and pop up somewhere else. They duck again if your cursor comes too close.
- Pets notice the taskbar. They jump when you click the taskbar near them, and one looks up when an app flashes for your attention.
- Ring the hour. Turn it on and, on every hour, a pet walks over toward the clock and rings a little bell. It's off unless you switch it on.
- New little moments: sneezes, big stretches and yawns after a nap, and looking around with a question mark.
- Two new items in the tray menu: **Call them over**, which brings everyone running to your cursor, and **Play time**, which starts a game.
- New sounds to go with all of it: a whee, a giggle, a sneeze, a yawn, a pop and a tap.
- Six new switches under Settings → Activities: join in with your apps, play on their own, play tag together, hide in the taskbar, notice the taskbar, and ring the hour.

### Changed

- The Activities page lays its switches out in two columns, so they all fit without scrolling.
- The What's new page shows the new pets and lets you turn on joining in with your apps right there.
- Settings looks softer: cards sit on gentle shadows, pet cards lift when you point at them and your chosen pets are tinted in the accent colour, and the header shows which version you have.
- The Pets page fits all 20 pets on one screen.

## [1.2.0] - 2026-12-11

Two new friends, little voices, and updates that install themselves.

### Added

- Olive, a sleepy little owl with big round eyes who flaps her wings when she's happy.
- Lumi, a cheerful pink axolotl who wiggles her frilly gills and paddles along at her own pace.
- Pet sounds: a whistle when a pet falls, a soft bump when it lands, a happy chirp when you pet it, a cheer when a coding tool finishes, and more. Switch them off or pick quiet, medium or loud under Settings → General.
- A proper installer. It explains what the app does before anything is installed, installs for your user only (no administrator rights needed), adds a Start menu entry, and lets you choose to start Desktop Pets with Windows and add a desktop shortcut. Desktop Pets shows up in Windows' list of installed apps, where you can uninstall it.

### Changed

- Updates install themselves. When a new version is out, choose **Update now** in the tray notice, the tray menu or Settings → About. Desktop Pets downloads the installer from GitHub, checks it against the release's checksum, closes, updates and opens again. Your pets and settings stay as they are.
- The pet cards in Settings have a tidier footer: the hearts and the on/off switch sit in their own row, apart from the pet's description.

### Upgrading from 1.1.0

1.1.0 can't install updates by itself yet, so download `desktop-pets-v1.2.0-setup.exe` from the release page once and run it. From then on, updates install from inside the app. If you were running the portable `.exe`, you can delete it after installing, and copy the coding buddy setup again from Settings → Coding so the hooks point to the installed copy.

## [1.1.0] - 2026-12-11

More of a companion for everyone, not only for coding.

### Added

- Sesame, a black cat with golden eyes and a little red collar. She has her own dance moves.
- Pets dance when music or a video is playing. They bop to the beat, flip around, toss out music notes and do a big jump every so often, then finish with a bow when the sound stops. They only look at how loud the speakers are, like the volume meter in Windows. Nothing is recorded.
- More reactions to you: pets pounce on a wiggly cursor, curl up for a nap when you step away, greet you with hearts when you're back, and cheer you on after a long stretch of work.
- A new Activities page in Settings to switch each of these on or off: dancing, playing with the cursor, napping while you're away, cheering you on, saying hi to each other, wandering around and getting sleepy at night.
- A "What's new" page that opens once after updating, and from the About page any time.

### Changed

- The Pets page shows five pets to a row so all thirteen fit.
- With wandering turned off, pets stay where you put them.

## [1.0.0] - 2026-12-11

The first release.

### Added

- Twelve original pets, each with its own personality: Mochi the cat, Pip the ghost, Nori the penguin, Biscuit the puppy, Ember the dragon, Moss the frog, Bolt the robot, Clover the bunny, Bao the panda, Fig the fox, Pebble the hamster and Bramble the hedgehog.
- Pets walk along the top of the Windows taskbar on any monitor, at any display scale. With a side, top or auto-hide taskbar they walk along the bottom of the screen.
- Idle life: blinking, yawning, stretching, tail flicks, wandering, napping with little *z*s, and squash and stretch on every move.
- Cursor reactions, petting with hearts, and drag and drop anywhere, including onto another monitor.
- Coding buddies for Claude Code, Codex, Antigravity, OpenCode and Hermes Agent, through each tool's hooks or plugins. The pet you choose for each tool works at a tiny laptop while the tool is busy, asks for attention when it's waiting on you, and celebrates when it's done.
- Settings window with Pets, General, Coding and About pages, in light and dark themes that can follow Windows.
- Tray icon and menu for choosing pets and coding buddies, giving treats, pausing and quitting.
- Happiness meter, treats, sleepier pets at night, greetings between pets, an optional break reminder, hiding during fullscreen apps, a click-through mode, five sizes and a "Start with Windows" switch.
- Update check against GitHub Releases at start-up, with a "click to update" prompt in the tray and in Settings. It can be turned off.
- Plain-text config at `%APPDATA%\desktop-pets\config.ini`.
- `desktop-pets.exe hooks` prints ready-to-paste setup for every coding tool.

### Notes

- The `.exe` isn't code-signed yet, so SmartScreen may warn on first launch.

[Unreleased]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.4.0...HEAD
[1.4.0]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/M-H-AFIFI/desktop-pets/releases/tag/v1.0.0
