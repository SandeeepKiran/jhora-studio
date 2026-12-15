# 06: Builds and installers

**Updated:** 2026-12-14 (version 0.1.3)

GitHub Actions builds and tests the app. The workflows are in `.github/workflows/`.

## 1. Workflows

| Workflow | Starts on | What it does |
|---|---|---|
| `ci.yml` (CI) | Push to `main`, every pull request, by hand | `cargo test --workspace` and `cargo clippy` on Linux, Windows and macOS. It fetches the ephemeris files first, so the regression test runs (no "NOT RUN"). |
| `build.yml` (Build installers) | Push to `main`, tags `v*`, every pull request, by hand | Builds the installers below and keeps them as workflow artifacts. |

To get an installer: open the repo on GitHub, then **Actions** → **Build installers** → a run → **Artifacts**.
GitHub keeps the artifacts for 90 days. The workflow does not make a GitHub Release.

Clippy: on Windows, a warning stops the job (`-D warnings`). On Linux and macOS, `tools/jhora-oracle` gives 4 dead-code
warnings, because its code is for Windows only. These warnings are expected, so they do not stop the job there.

## 2. Platforms

| Platform | Runner | Files |
|---|---|---|
| Windows x64 | `windows-latest` | NSIS installer (`.exe`, per user, no admin) |
| Windows ARM64 | `windows-latest`, cross-compiled | NSIS installer (`.exe`) |
| macOS, Apple Silicon and Intel | `macos-latest`, universal binary | `.dmg` |
| Linux x64 | `ubuntu-22.04` | `.deb`, `.rpm`, `.AppImage` |
| Linux ARM64 | `ubuntu-22.04-arm` | `.deb`, `.rpm`, `.AppImage` |
| Android ARM64 | `ubuntu-24.04` | debug `.apk` (see §4) |
| iOS | — | Not built. It needs a Mac, an Apple developer account and a signing certificate. |

Every installer includes the ephemeris files (about 93 MB, `tauri.conf.json` → `bundle.resources`).
Linux is built on Ubuntu 22.04 because an AppImage only runs on systems with the same or a newer glibc.

## 3. Code signing

The installers are **not** code-signed (no certificates yet). What the user sees:

- **Windows:** SmartScreen says "Windows protected your PC". Click **More info** → **Run anyway**.
- **macOS:** the app has an ad-hoc signature only (no Apple certificate, not notarized). macOS says that it cannot check
  the app. Open **System Settings** → **Privacy & Security** → **Open Anyway**. Or type `xattr -cr "/Applications/Jhora Studio.app"`.
- **Linux:** no signing is necessary.
- **Android:** the debug APK has Gradle's debug signature. Allow "Install unknown apps" for the app that opens it.

To sign later, add the certificates as GitHub secrets. Tauri reads them from environment variables
(Windows: `bundle.windows.certificateThumbprint` or a sign command; macOS: `APPLE_CERTIFICATE`, `APPLE_SIGNING_IDENTITY`,
`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`; Android: a keystore and `signingConfigs` in Gradle).

## 4. Android: status

- The frame code is in `src-tauri/src/lib.rs` (`run()`, with `tauri::mobile_entry_point`). `main.rs` only calls it.
- The workflow makes the Android project with `tauri android init --ci` for each build. `src-tauri/gen/android` is not in git yet.
- Narrow screens: the dasa table scrolls inside its pane, not the whole screen. The body table already scrolls inside its pane.

**Not done yet (in this order):**

1. ⚠️ **Ephemeris files on Android.** The APK holds them as assets inside the APK. Swiss Ephemeris needs real files.
   So the app shows "The planet data files were not found". Fix: at the first start, copy `ephe/` from the assets to the
   app data folder, and give that folder to the engine.
2. **Open chart file.** Android gives a `content://` address, not a file path. The app then says
   "The chosen file is not a file on this computer." Fix: read the file through the dialog or fs plugin.
3. Release APK or AAB with a release key (needs a keystore from the maintainer).
4. Commit `src-tauri/gen/android` when it needs changes (app name, permissions, icons).
5. Check every screen on a real phone: touch targets of 48 px, the tab row, the charts, zoom 200 %.
6. iOS (needs a Mac runner and an Apple developer account).
