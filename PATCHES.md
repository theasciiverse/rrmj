# Changes from upstream

This is the Asciiverse packaging of [rrmj](https://github.com/Gigas002/rrmj) by
Gigas002, riichi mahjong in Rust (GPL-3.0, `LICENSE`). Upstream is the
`upstream` remote; this build is v0.1.0 (97d70b7, December 24, 2026). Only the
terminal game, crate `rrmj-ratatui`, is built, and its program is named `rrmj`;
the Bevy GUI's source stays in the tree so that updates merge easily, but
nothing of it is shipped. The rules engine and the computer players are
upstream's, untouched.

## Code

- **State folder** (`crates/rrmj-ratatui/src/config/paths/`): settings, keys,
  saves, replays and scenarios are all in `$XDG_STATE_HOME/rrmj` (default
  `~/.local/state/rrmj`; Windows `%LOCALAPPDATA%\rrmj`) instead of a config
  and a data folder. Files in upstream's folders are left alone, because
  upstream's GUI shares them; `--config`, `recordings_dir` and `scenarios_dir`
  still point anywhere.
- **Session log** (`crates/rrmj-ratatui/src/logger/`, `app/`):
  `LOG_LEVEL=info rrmj 2>rrmj.log` has what happens at the table; `debug` adds
  keys. `--log-file` works as before.
- **Hidden draws** (`crates/rrmj-ratatui/src/app/play/`, `assets/locales/`):
  the status line named every tile the other players drew. It now says "drew a
  tile"; your own draws are still named.
- **Assets through a link** (`crates/rrmj-assets/src/assets/`): on macOS a
  program started through a symbolic link looked for `assets/` beside the link.
- **Cheatsheet and rules** (`assets/cheatsheet/en.toml`, `docs/RULES.md`):
  tanyao takes no honors and loses nothing when open; the junchan example had a
  pair of fives; the pinfu example was not a hand waiting on 2s or 5s; kan fu
  is four times the triplet's, closed ones too; two tsumo payments in the
  rules' examples. The engine already played all of these correctly.

## Packaging

- Upstream's workflows and Dependabot settings are removed on this branch (its
  deploy workflow starts on tags like ours).
- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux
  (static), macOS and Windows, on x86-64 and ARM64, plus SHA256SUMS, on a
  `*-av.*` tag.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py` (new):
  hub's smoke test against this repo's own release, for the time before the
  title is in the public catalog.
- `asciiverse/record-preview.sh`, `asciiverse/drive.py`,
  `asciiverse/castend.py` (new): the catalog preview, one hand played by script.
- `asciiverse/README.md` (new): the readme in the archives.
- `asciiverse/rrmj.toml`, `.md`, `.cast` (new): the catalog manifest, store
  page and preview.
- `README.md`, `CLAUDE.md`: a note on this branch. `PATCHES.md`, `UPSTREAM.md`
  (new).
