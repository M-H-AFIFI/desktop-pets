# Releasing

Releases are built by GitHub Actions. Pushing a tag like `v1.0.1`, or publishing a release for a new tag on GitHub's Releases page, runs `.github/workflows/release.yml`, which checks that the tag matches the version in `Cargo.toml`, runs the tests, builds the `.exe`, starts it to measure memory, and publishes a GitHub Release with:

- `desktop-pets-vX.Y.Z-setup.exe`, the installer, built with [Inno Setup](https://jrsoftware.org/isinfo.php) from `installer/desktop-pets.iss`
- `desktop-pets-vX.Y.Z-setup.exe.sha256`
- `desktop-pets-vX.Y.Z-windows-x64.exe`, the portable copy
- `desktop-pets-vX.Y.Z-windows-x64.exe.sha256`
- notes taken from that version's section of `CHANGELOG.md`, plus install steps, the memory table and the checksums

Before publishing, the workflow installs the setup on the runner, runs it again the way an in-app update does, and uninstalls it (`tools/install-test.ps1`), checking the files, the Start menu entry and the "Start with Windows" value at each step.

The app compares its own version with the latest release, so once a release is out, everyone who has the update check on gets the prompt the next time they start the app. **Update now** downloads `desktop-pets-vX.Y.Z-setup.exe` and its `.sha256` file from the release, so both names must stay exactly as the workflow writes them.

To build the installer on your own PC, install Inno Setup 6, run `cargo build --release`, then `pwsh tools/build-setup.ps1 -Version 1.0.1`. The setup lands in `dist\`.

## Picking the number

Taskbar Companions follows [Semantic Versioning](https://semver.org):

- **Patch** (`1.0.0` → `1.0.1`): bug fixes only. Nothing new to learn.
- **Minor** (`1.0.1` → `1.1.0`): new features, new pets, new settings. Old config files still work.
- **Major** (`1.x` → `2.0.0`): something that breaks how people use it, such as config keys that no longer work.

## Steps

The example cuts `v1.0.1`. For `v1.1.0` the steps are the same with the other number.

1. Make sure `main` is green in CI and you have it locally:

   ```powershell
   git switch main
   git pull
   ```

2. Set the version in `Cargo.toml`:

   ```toml
   version = "1.0.1"
   ```

   Then run `cargo build` once so `Cargo.lock` picks it up. The About page, the `.exe` details and `--version` all read it from there. Also update `FILEVERSION`, `PRODUCTVERSION` and the two version strings in `assets/app.rc`.

3. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [1.0.1] - YYYY-MM-DD`, add a fresh empty `## [Unreleased]` above it, and update the links at the bottom:

   ```markdown
   [Unreleased]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.0.1...HEAD
   [1.0.1]: https://github.com/M-H-AFIFI/desktop-pets/compare/v1.0.0...v1.0.1
   ```

   Group entries under `Added`, `Changed`, `Fixed` and `Removed`. Write them for people who use the app, not for people who read the code.

4. Commit, tag and push:

   ```powershell
   git commit -am "Release 1.0.1"
   git tag -a v1.0.1 -m "Taskbar Companions 1.0.1"
   git push origin main
   git push origin v1.0.1
   ```

   Or, if you'd rather do this step in the browser: push the commit, then open **Releases → Draft a new release**, type `v1.0.1` under **Choose a tag** and pick **Create new tag: v1.0.1 on publish**, set the target to `main`, and press **Publish release**. Leave the notes empty; the workflow fills them in from the changelog and attaches the files a few minutes later.

5. Watch the **Release** workflow in the Actions tab. When it finishes, open the release page, download the setup, check the checksum and run it once.

## If something goes wrong

- **The workflow says the tag doesn't match `Cargo.toml`.** Delete the tag (`git tag -d v1.0.1` and `git push origin :refs/tags/v1.0.1`), fix the version, and tag again.
- **The build failed after the tag was pushed.** Fix it on `main`, delete the tag the same way, and tag the fixed commit.
- **A bad release is already out.** Don't replace its files. Publish the next patch version with the fix, so everyone's update check moves them forward.
