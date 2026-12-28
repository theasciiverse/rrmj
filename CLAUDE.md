@AGENTS.md

<!-- Claude Code reads this file, not AGENTS.md, so it imports AGENTS.md: the instructions
for every agent live there (Coding agents: skills, the question tool, scratch files).
Add only what is for Claude Code alone below this comment. -->

# Asciiverse packaging (branch `asciiverse`)

Riichi mahjong by Gigas002, packaged for the Asciiverse catalog (id `rrmj`, kind
`game`, genre `board`). Not our code: keep our changes small and separate, and
list every one in PATCHES.md. AGENTS.md is upstream's way of working.

- `upstream` is github.com/Gigas002/rrmj; ours is branch `asciiverse`, `origin`
  github.com/theasciiverse/rrmj. Never push upstream's tags.
- Only `rrmj-ratatui` is built, never the Bevy crates: always name the crate.
  Build: `cargo build --release --locked -p rrmj-ratatui`; test: the `cargo
  test` line in `.github/workflows/asciiverse-release.yml`.
- Release: tag `v<version>-av.<n>`, push it.
- State is in `$XDG_STATE_HOME/rrmj`. Scripted runs set a scratch `HOME` and
  `XDG_STATE_HOME` in the same command.
- Preview: `asciiverse/record-preview.sh target/release/rrmj-ratatui`.
- Catalog drafts: `asciiverse/rrmj.toml` and `.md`, copied to hub.
