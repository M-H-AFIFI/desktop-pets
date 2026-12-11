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

The behaviour code (`src/pet.rs`, `src/sprite.rs`, `src/config.rs` and friends) doesn't touch Windows, so `cargo test` works on Linux and macOS too.

## Adding a pet

1. Copy a file in `pets/` and give it a new id, like `pets/otter.pet`.
2. Set the name, bio, palette and personality numbers at the top. Each palette entry is one character.
3. Draw the frames. Every animation in `REQUIRED` (in `src/sprite.rs`) needs at least one frame, and all frames must be the same size. `cargo test` tells you if one is missing.
4. Add the pet to the list in `src/sprite.rs`.
5. Run `python tools/previews.py` to render `docs/pets/<id>.gif`, look at it, and add the pet to the README table.

Keep the outline dark, give it a highlight, and check it on both a light and a dark taskbar.

## Commits and pull requests

- One change per pull request, with a short description of what it does and why.
- Write commit messages in the imperative, like "Fix pets falling off a top taskbar".
- Add a line under `## [Unreleased]` in `CHANGELOG.md` for anything a user would notice.

By contributing you agree that your work is released under the [MIT License](LICENSE).
