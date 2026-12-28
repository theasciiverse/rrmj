#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/rrmj.cast (hub/RECORDING.md):
# the menu, the setup, and one hand played by asciiverse/drive.py. The deal is
# the clock's, so it records until the player wins a hand of 25 to 58 seconds.
# asciinema records a tmux pane (own socket, no status line, no user config)
# that drive.py reads and plays into. Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/rrmj-ratatui [out.cast]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/rrmj.cast}
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null || true; rm -rf "$home"' EXIT
mkdir -p "$home/bin" "$home/state/rrmj"
cp "$binary" "$home/bin/rrmj" && cp -r "$here/../assets" "$home/bin/assets"
printf 'default_difficulty = "easy"\ncpu_step_delay_ms = 150\n' > "$home/state/rrmj/config.toml"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" XDG_STATE_HOME="$home/state" PATH="$home/bin:$PATH" \
  USER=player LOGNAME=player TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8
key() { tmux -L "$sock" send-keys -t rec "$1"; sleep "$2"; }
for try in $(seq 40); do
  tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 "rrmj" \
    \; set -g status off \; set -g escape-time 0 \; set -ga terminal-overrides ",*:Tc"
  sleep 1
  (sleep 2
   key Enter 1.5
   key Enter 0.5  # the setup opens on "Start match"
   code=0
   python3 -I "$here/drive.py" "$sock" rec 1 0.2 3 >/dev/null || code=$?
   echo "$code" > "$home/code"
   sleep 4
   tmux -L "$sock" kill-server) &
  asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
    --capture-env "TERM,COLORTERM,LANG" --title "rrmj" \
    --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
  wait
  if [ "$(cat "$home/code")" = 0 ] && python3 -I "$here/castend.py" "$home/raw.cast" "$out" 25 58
  then echo "recorded on try $try"; exit 0; fi
done
echo "no hand won in 40 tries" >&2; exit 1
