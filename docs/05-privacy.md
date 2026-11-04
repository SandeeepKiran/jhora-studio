# 05: Privacy

**Updated:** 2026-11-04. This repo will be public. Rules: `AGENTS.md` §6 and §11.

## 1. What is private

- Real birth data: names, dates, times and places of real people.
- Real `.jhd` charts, their JHora exports, and pictures or logs that show them.
- JHora's program files (`.exe`, `.dll`, ephemeris copies, atlas, fonts, help, installers, `jhora.ini`).
- Pictures of JHora's own screens.
- The answer-key sets (they stay in the maintainer's private folder; the hold-out set must stay unseen).
- Local paths that contain the Windows user name, and the location of the maintainer's private folder.

## 2. What may be in the repo

- Generated (fake) charts only: `TestCity…`, `TestLand`, random dates. The committed sample is in
  `tests/fixtures/generated/`; line 1 of each export is `<chart path>`.
- The official Swiss Ephemeris source code (`crates/swisseph-sys/vendor/swisseph`, AGPL) and our star file.
- Not the ephemeris data files (too big; `tools/fetch-ephemeris.ps1` downloads them).

## 3. Traps that leak data

| Trap | What leaks | What to do |
|---|---|---|
| Line 1 of every JHora export | The full `.jhd` path (user name, file name) | The oracle replaces it with `<chart path>`. Check every new fixture |
| JHora's recent-file list (registry) | Paths of opened charts | The oracle saves and restores it. Never copy a registry export into the repo |
| Pictures | Chart names and places | Take pictures only with a fake chart |
| Logs | Chart data and paths | Logs stay outside the repo (`*.log` is in `.gitignore`) |
| `jhora.ini` | The default place of the user | Never commit it (in `.gitignore`) |

## 4. Procedure: privacy pass before every push

Claude Code does all git and GitHub work. Do this procedure before every push.

1. Make a list of all files in the push.
2. Make sure that no file is a JHora file, a real `.jhd` file, a `.log` file, `jhora.ini` or an `.se1` file.
3. Search the changes for `Users\`, `Users/`, `@gmail`, the name of the maintainer's private folder and the maintainer's name. Remove each private hit.
4. Search the changes for the names of the real test charts. The file names in the maintainer's private test-data folder give these names. Remove each hit.
5. Open each new picture. Make sure that it shows only a fake chart and no private path.
6. Open each new fixture. Make sure that line 1 of each export is `<chart path>` and the city is `TestCity…`.
7. If you find private data in an earlier commit, stop. Tell the maintainer. Do not push.
