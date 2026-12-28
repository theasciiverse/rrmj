# rrmj

Four seats, 136 tiles, one empty chair: yours. rrmj is riichi mahjong, the
Japanese game of hidden hands and one very loud word, played in the terminal
against three computer players.

Start it, press Enter twice, and you are East with a fresh hand. Throw a tile
with `d`, choose it with the arrows, and press Enter. New to riichi? Turn both
timers off in the setup, set the others to Easy, and keep `?` close: it opens a
cheatsheet of every winning hand with an example. `h` lists the keys.

`RULES.md` has the full rules, as the game plays them.

## Your files

Settings, saves, replays and scenario packs are in `$XDG_STATE_HOME/rrmj`
(usually `~/.local/state/rrmj`; on Windows `%LOCALAPPDATA%\rrmj`).
`examples/config.toml` and `examples/keybinds.toml` show every setting and
key; copy them there to change them. Keep `assets/` beside the program: it
holds the game's texts.

`LOG_LEVEL=info rrmj 2>rrmj.log` writes a log of the match; `debug` adds the
keys.

## Credits

rrmj is by [Gigas002](https://github.com/Gigas002/rrmj), licensed under the
GPL-3.0 (`LICENSE`). The layout of the cheatsheet is based on the
[Riichi Cheat Sheet](https://drive.google.com/drive/folders/18hxO5DMVAqxSNV9VvpjAg6YjyPVAMzyS).

This is the Asciiverse edition of the terminal game; `PATCHES.md` lists what
it changes. Source: [theasciiverse/rrmj](https://github.com/theasciiverse/rrmj).
