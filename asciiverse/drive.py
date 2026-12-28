#!/usr/bin/env python3
"""Plays rrmj at the table in a tmux pane, for the catalog preview and for tests.

  python3 -I asciiverse/drive.py SOCKET SESSION [HANDS] [PAUSE] [LOOK]

Needs a match on screen. Reads the hand, throws the tile that leaves the hand
closest to complete, calls dragons, declares riichi and wins when it can. After
HANDS hands (default 1) it stops on the result, prints it, and exits 0 when the
player won one of them, 3 otherwise. PAUSE is the time between two keys;
LOOK, when given, is how long to read the game's advice once, when a ready hand is a discard away.
"""
import functools
import re
import subprocess
import sys
import time

SOCKET, SESSION = sys.argv[1:3]
HANDS = int(sys.argv[3]) if len(sys.argv) > 3 else 1
PAUSE = float(sys.argv[4]) if len(sys.argv) > 4 else 0.1
LOOK = float(sys.argv[5]) if len(sys.argv) > 5 else 0
TILE = r"(?:[1-9][mps]r?|wd|gd|rd|[ESWN])"
HONORS = ["E", "S", "W", "N", "wd", "gd", "rd"]


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCKET, *args], capture_output=True, text=True)


def screen():
    shot = tmux("capture-pane", "-e", "-p", "-t", SESSION)
    if shot.returncode:
        sys.exit("the session is gone")
    return shot.stdout


def plain(text):
    return re.sub(r"\x1b\[[0-9;]*m", "", text)


def press(key):
    tmux("send-keys", "-t", SESSION, key)
    time.sleep(PAUSE)


def number(tile):
    """A tile as one of 34 kinds."""
    if tile in HONORS:
        return 27 + HONORS.index(tile)
    return "mps".index(tile[1]) * 9 + int(tile[0]) - 1


@functools.lru_cache(maxsize=None)
def best(kinds, sets, partials, pair, need):
    """The least distance to a complete hand (-1) from these 34 counts."""
    i = next((k for k, n in enumerate(kinds) if n), None)
    if i is None:
        partials = min(partials, need - sets)
        return 2 * (need - sets) - partials - pair

    def without(*tiles):
        rest = list(kinds)
        for t in tiles:
            rest[t] -= 1
        return tuple(rest)

    out = best(without(i), sets, partials, pair, need)
    if kinds[i] >= 3 and sets < need:
        out = min(out, best(without(i, i, i), sets + 1, partials, pair, need))
    if kinds[i] >= 2:
        if not pair:
            out = min(out, best(without(i, i), sets, partials, 1, need))
        if sets + partials < need:
            out = min(out, best(without(i, i), sets, partials + 1, pair, need))
    if i < 27:
        run = i % 9 <= 6
        if run and kinds[i + 1] and kinds[i + 2] and sets < need:
            out = min(out, best(without(i, i + 1, i + 2), sets + 1, partials, pair, need))
        for step in (1, 2):
            if i % 9 + step <= 8 and kinds[i + step] and sets + partials < need:
                out = min(out, best(without(i, i + step), sets, partials + 1, pair, need))
    return out


def distance(tiles):
    counts = [0] * 34
    for t in tiles:
        counts[number(t)] += 1
    out = best(tuple(counts), 0, 0, 0, len(tiles) // 3)
    if len(tiles) >= 13:
        out = min(out, 6 - sum(n >= 2 for n in counts))
    return out


def worth(tiles, i):
    """How good it is to throw tile i: closer first, then the loneliest tile."""
    rest = tiles[:i] + tiles[i + 1:]
    useful = 0
    base = distance(rest)
    for kind in {f"{n}{s}" for n in range(1, 10) for s in "mps"} | set(HONORS):
        if distance(rest + [kind]) < base:
            useful += 4 - sum(number(t) == number(kind) for t in rest)
    return (-base, useful, tiles[i][-1] != "r")


def hand_line(shot):
    """The own hand's line: the last one that holds only tiles."""
    lines = [l for l in shot.splitlines()
             if re.fullmatch(rf"│\s*{TILE}(\s+{TILE})+\s*│", plain(l))]
    return lines[-1] if lines else ""


def cursor(line):
    """Which tile is drawn in reverse, if any."""
    mark = re.search(r"\x1b\[[0-9;]*\b7m", line)
    return len(re.findall(TILE, plain(line[:mark.start()]))) if mark else None


def choose(key, wanted):
    press(key)
    for _ in range(16):
        line = hand_line(screen())
        at = cursor(line)
        if at is None:
            return False
        if re.findall(TILE, plain(line))[at] == wanted:
            press("Enter")
            return True
        press("Right")
    # a tile that may not be thrown now (riichi): take what the cursor is on
    press("Enter")
    return True


def main():
    done, won, look = 0, False, LOOK
    end = time.time() + 600 * HANDS
    while time.time() < end:
        shot = screen()
        text = plain(shot)
        if "Match over" in text or "Hand result" in text:
            print(text)
            won |= bool(re.search(r"Winner: .*You|You\) . ", text))
            done += 1
            if done == HANDS or "Match over" in text:
                sys.exit(0 if won else 3)
            press("Enter")
            continue
        actions = text.split("Actions", 1)[-1]
        if "(t)" in actions:
            press("t")
        elif "(r)" in actions:
            press("r")
        elif "Discard (d)" in actions:
            tiles = re.findall(TILE, plain(hand_line(shot)))
            if len(tiles) % 3 != 2:
                time.sleep(0.05)
                continue
            if look and distance(tiles) == 0:
                press("e")
                time.sleep(look)
                press("Escape")
                look = 0
                continue
            i = max(range(len(tiles)), key=lambda i: worth(tiles, i))
            choose("i" if "(i)" in actions else "d", tiles[i])
        elif "(p)" in actions:
            press("p")
        else:
            time.sleep(0.05)
    sys.exit("no result in time")


main()
