# Security policy

## Supported versions

Only the latest release gets fixes. If you're on an older version, update first and check whether the problem is still there.

| Version | Supported |
| --- | --- |
| 1.9.x | Yes |
| older | No |

## Reporting a problem

Please don't open a public issue for a security problem. Use GitHub's private reporting instead: go to the **Security** tab of this repository and press **Report a vulnerability**.

Include what you found, the version (Settings → About, or `desktop-pets.exe --version`), your version of Windows, Linux or macOS, and the steps to reproduce it. I'll reply within a week, and I'll let you know when a fix is out. If you'd like to be credited in the release notes, say so.

## What the app does that's worth knowing

- **Network:** one HTTPS request to `api.github.com` for the latest release, at start-up and once a day, which can be turned off in Settings. Nothing else goes out.
- **Hooks:** `desktop-pets.exe hook <tool> <event>` reads the event JSON from standard input, looks at a couple of fields, and passes a short message to the running app with `WM_COPYDATA`. It never runs anything it reads.
- **Files:** it keeps `config.ini`, `state.ini` and `stats.ini` in `%APPDATA%\desktop-pets` (and `crash.txt`, if it ever falls over). The updater saves the new setup in your temp folder. It writes nowhere else. With "Downloads" switched on it lists the names in your Downloads folder to count the finished ones. It never opens a file there.
- **Sound:** while the pets dance, it reads the mix on its way to your speakers (WASAPI loopback) and works out the tempo in memory. Nothing it hears is written to a file or sent anywhere, and there's a test that keeps it that way (`what_it_hears_goes_nowhere` in `src/music.rs`). It never opens a microphone.
- **Windows and apps:** with "Join in with your apps" on, it reads the program name and title of the window in front every two seconds, and keeps neither.
- **Registry:** only when you turn on "Start with Windows", one value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **Links:** the only web pages it opens are this repository's pages on `github.com`.

Each release is built by GitHub Actions from the tagged commit and comes with a SHA-256 checksum, so you can check that the file you downloaded is the one that was built.
