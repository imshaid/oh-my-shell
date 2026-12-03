# Helpers for the capture scenes. This file runs INSIDE the capture container (see run.sh), as the
# ordinary user, with no network. A scene is a bash file that sources this one, drives a shell in
# tmux with `key`, `line` and `wait_for`, and ends with `snap`.
S=cap
export TERM=xterm-256color
COLS=100
ROWS=${ROWS:-24}

# start COMMAND...  : a new terminal of COLS x ROWS running the command
start() { tmux -f /dev/null new-session -d -s "$S" -x "$COLS" -y "$ROWS" "$@"; }
# key KEY...  : tmux key names (Enter, Escape, C-c, Tab, ...)
key() { tmux send-keys -t "$S" "$@"; }
# type TEXT  : the text, as typed, without Enter
type_text() { tmux send-keys -t "$S" -l "$1"; }
# line TEXT  : the text and Enter
line() { type_text "$1"; key Enter; }
screen() { tmux capture-pane -p -t "$S"; }
# wait_for TEXT [SECONDS]  : poll the screen until TEXT (a fixed string) is on it
wait_for() {
  local limit=${2:-10} i=0
  while ! screen | grep -qF -- "$1"; do
    sleep 0.1; i=$((i + 1))
    if [ "$i" -gt $((limit * 10)) ]; then echo "scene: gave up waiting for: $1" >&2; screen >&2; exit 1; fi
  done
}
# settle  : let the shell finish drawing
settle() { sleep "${1:-0.4}"; }
# snap NAME  : keep the screen, colors included, and the scene's TITLE, for the converter
snap() { tmux capture-pane -e -p -t "$S" > "/out/$1.txt"; printf '%s\n' "$TITLE" > "/out/$1.title"; }
