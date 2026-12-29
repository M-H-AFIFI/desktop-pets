# Contributing

Thanks for wanting to help. Bug reports, new pets and small fixes are all welcome.

## Before you start

For anything bigger than a small fix, open an issue first so we can agree on the idea before you put time into it. The app has a few goals that decide most questions:

- **Light.** It sits in the background all day, so memory and CPU matter more than features. CI prints the memory use of every build.
- **No dependencies we don't need.** It's plain Rust and the Win32 API. A new crate needs a good reason.
- **Quiet.** No network requests beyond the update check, no telemetry.
- **Original art.** Pets have to be your own work.

## Building and checking

```powershell
cargo build --release
cargo test
cargo fmt
cargo clippy --all-targets --release -- -D warnings
```

CI runs the same four on Windows, then starts the app for a minute and takes screenshots. A pull request has to pass all of it.

The behaviour code (`src/pet.rs`, `src/sprite.rs`, `src/config.rs` and friends) and all of Settings (`src/ui/`) don't touch Windows, so `cargo test` works on Linux and macOS too. A few tests are there to look at things rather than to pass, and only run when you ask:

- `OUT=/tmp/ui cargo test --release ui::tests::pictures -- --ignored` draws every page of Settings (`tools/ui-preview.py` puts the text on).
- `OUT=/tmp/sheets PETS=mochi,rio cargo test contact_sheets -- --ignored` draws pets in everything they can wear.
- `cargo test --release hears_what_is_playing -- --ignored --nocapture`, on Windows with a song on, says what tempo it hears.

## Adding a pet

1. Copy a file in `pets/` and give it a new id, like `pets/otter.pet`.
2. Set the name, bio, palette and personality numbers at the top. Each palette entry is one character.
3. Draw the frames. Every animation in `REQUIRED` (in `src/sprite.rs`) needs at least one frame. `cargo test` tells you if one is missing.
4. Add the pet to the list in `src/sprite.rs`, and give it a voice in `src/sound/voice.rs`.
5. Run `python tools/previews.py` to render `docs/pets/<id>.gif`, look at it, and add the pet to the README table.

Keep the outline dark, give it a highlight, and check it on both a light and a dark taskbar.

Besides the required animations there are a few that bring a pet to life: `@glance`, `@talk`, `@drowsy`, `@perch` for something that sits down in odd places, and these two, which every pet has:

- `@own` is its party piece, what it does when you double-click it.
- `@love` is what it does about the one thing it can't resist.

A line at the top says how each of them plays: seconds, how it moves, a sound and what flies off.

```
own = 5 still coo heart
love = download 5 still cheer heart
```

Other lines worth knowing:

| Line | What it does |
| --- | --- |
| `snack = fish` | its favourite, out of the `@snack_…` drawings in `pets/fx.pet` |
| `rim`, `glimmer`, `glow` | the palette entries for the lit edge, the shine in the eyes and anything that shines in the dark |
| `fit = slim`, `fit = long 4 9 16 17` | how clothes sit on a pet that isn't round; the numbers are the box its body fills |
| `aside = a b` | colours that belong to a prop, so a hat isn't put on a cardboard box |
| `off = own hat 3-7` | frames where a hat (or `kit`, or `all`) would only be in the way |
| `flies`, `flutters`, `swims`, `floaty`, `heavy`, `nimble` | how it gets about, and how it lands |

## Commits and pull requests

- One change per pull request, with a short description of what it does and why.
- Write commit messages in the imperative, like "Fix pets falling off a top taskbar".
- Add a line under `## [Unreleased]` in `CHANGELOG.md` for anything a user would notice.

By contributing you agree that your work is released under the [MIT License](LICENSE).
