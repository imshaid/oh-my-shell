"""Turns what `tmux capture-pane -e -p` wrote into a site capture (`site/captures/NAME.ansi`).

usage: tmux2cap.py NAME OUTDIR      reads OUTDIR/NAME.txt, takes the title from the scene's TITLE
                                    (OUTDIR/NAME.title, if the scene wrote one) and prints the capture.

What it does: drops the blank rows at the end, trims the end of each row, writes the colors the
way the strict reader of omsh-site wants them (the 16 ANSI colors only; 256-color codes below 16
are folded to them, anything else is an error), and marks a row as typed when it starts with the
prompt symbol and something was typed after it (a snapshot marked `live` by the scene shows its
last prompt row as it is, because that line was not entered).
"""
import os
import re
import sys

PROMPT = "❯ "  # the prompt symbol of the shell and a blank
SGR = re.compile(r"\x1b\[([0-9;]*)m")


def fold_colors(line, where):
    def one(match):
        codes = match.group(1).split(";") if match.group(1) else ["0"]
        out, i = [], 0
        while i < len(codes):
            code = codes[i]
            if code in ("38", "48") and i + 2 < len(codes) and codes[i + 1] == "5":
                n = int(codes[i + 2])
                if n >= 16:
                    sys.exit(f"{where}: color {n} is outside the 16 ANSI colors")
                base = 30 if code == "38" else 40
                out.append(str(base + n if n < 8 else base + 60 + n - 8))
                i += 3
                continue
            if code in ("38", "48"):
                sys.exit(f"{where}: true-color or odd color code {';'.join(codes)}")
            out.append(code)
            i += 1
        return "\x1b[" + ";".join(out) + "m"

    return SGR.sub(one, line)


def plain(line):
    return SGR.sub("", line)


def main():
    name, outdir = sys.argv[1], sys.argv[2]
    with open(f"{outdir}/{name}.txt", encoding="utf-8") as handle:
        rows = handle.read().split("\n")
    try:
        with open(f"{outdir}/{name}.title", encoding="utf-8") as handle:
            title = handle.read().strip()
    except FileNotFoundError:
        title = name
    cleaned = []
    for index, row in enumerate(rows):
        row = re.sub(r"(?:\x1b\[[0-9;]*m| )+$", "", row)
        cleaned.append(fold_colors(row, f"row {index + 1}"))
    while cleaned and not plain(cleaned[-1]).strip():
        cleaned.pop()
    if not cleaned:
        sys.exit("an empty screen")
    cols = 100
    live = os.path.exists(f"{outdir}/{name}.live")
    last_prompt = max((i for i, r in enumerate(cleaned) if plain(r).startswith(PROMPT)), default=-1)
    print(f"%title {title}")
    print(f"%cols {cols}")
    for index, row in enumerate(cleaned):
        text = plain(row)
        if live and index == last_prompt:
            print(f".|{row}")
        elif text.startswith(PROMPT) and len(text) > len(PROMPT):
            print(f"t2|{row}")
        else:
            print(f".|{row}")


main()
