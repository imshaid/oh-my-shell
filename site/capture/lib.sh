# Helpers for the capture scenes. This file runs INSIDE the capture container (see run.sh), as the
# ordinary user, with no network (a scene that needs one says so in its first line, see run.sh).
# A scene is a bash file that sources this one, drives a shell in tmux with `key`, `line` and
# `wait_for`, and ends with `snap`.
S=cap
export TERM=xterm-256color
export GIT_PAGER=cat   # the image has no less; a pager that waits would stop a scene
COLS=100
ROWS=${ROWS:-28}
DEMO=$HOME/demo

# start [tmux options] COMMAND...  : a new terminal of COLS x ROWS running the command
start() { tmux -f /dev/null new-session -d -s "$S" -x "$COLS" -y "$ROWS" "$@"; }
# key KEY...  : tmux key names (Enter, Escape, C-c, Tab, ...)
key() { tmux send-keys -t "$S" "$@"; }
# type_text TEXT  : the text, as typed, without Enter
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
# wait_prompt  : an empty prompt is the last thing on the screen
wait_prompt() {
  local i=0
  while ! screen | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' | tail -n 1 | grep -q '^❯ *$'; do
    sleep 0.1; i=$((i + 1))
    if [ "$i" -gt 100 ]; then echo "scene: no prompt" >&2; screen >&2; exit 1; fi
  done
}
# settle  : let the shell finish drawing
settle() { sleep "${1:-0.4}"; }
# run LINE  : type a line, wait for the prompt to come back
run() { line "$1"; settle 0.3; wait_prompt; }
# snap NAME [live]  : keep the screen, colors included, and the scene's TITLE, for the converter.
# `live` says the last prompt row holds text that is not entered yet (a hint, a half-typed line):
# the converter then shows that row as it is and does not type it.
snap() {
  tmux capture-pane -e -p -t "$S" > "/out/$1.txt"; printf '%s\n' "$TITLE" > "/out/$1.title"
  if [ "${2:-}" = live ]; then : > "/out/$1.live"; fi
}

# fixture  : the folder ~/demo, a small git repository with fixed names and dates
fixture() {
  mkdir -p "$DEMO/src" "$DEMO/build" "$DEMO/logs" "$DEMO/docs"
  cd "$DEMO"
  git init -q -b main
  git config user.name demo
  git config user.email demo@example.invalid
  printf 'build/\nlogs/\n' > .gitignore
  printf '# demo\n\nA small project to try the shell on.\n' > README.md
  printf 'todo\n- write the docs\n- tag a release\n' > notes.txt
  printf 'id,name,score\n1,ada,91\n2,grace,88\n3,linus,79\n' > data.csv
  printf '#!/bin/sh\necho "hello from app"\n' > src/app.sh; chmod +x src/app.sh
  printf 'greet() { echo "hi $1"; }\n' > src/util.sh
  printf '# usage\n\nRun src/app.sh.\n' > docs/usage.md
  for n in 1 2 3 4 5 6 7 8; do head -c $((n * 40000)) /dev/zero | tr '\0' 'x' > "build/obj$n.o"; done
  printf 'app.o\nutil.o\n' > build/list.txt
  printf 'started\nready\n' > logs/app.log
  git add -A
  GIT_AUTHOR_DATE='2026-01-10T10:00:00' GIT_COMMITTER_DATE='2026-01-10T10:00:00' git commit -q -m "first version"
  printf 'one more line\n' >> notes.txt
  cd "$HOME"
}

# dismiss_first_run  : answers the two first-run panels of a fresh home with Esc (the defaults)
dismiss_first_run() {
  local i=0
  while [ "$i" -lt 150 ]; do
    if screen | grep -qF "Take the tour"; then key Escape; sleep 0.3
    elif screen | grep -qF "Stay up to date"; then key Escape; sleep 0.3
    elif screen | grep -q '^❯ *$'; then return 0
    fi
    sleep 0.1; i=$((i + 1))
  done
  echo "scene: the first-run panels did not end" >&2; screen >&2; exit 1
}
# boot [DIR] [ENV=VALUE...]  : starts the shell in DIR (default ~/demo) and waits for the first prompt;
# OMSH_ARGS (a scene may set it) holds options of the shell itself, for example --no-ai
boot() {
  local dir=${1:-$DEMO}; shift || true
  # shellcheck disable=SC2086
  start -c "$dir" env "$@" oh-my-shell ${OMSH_ARGS:-}
  dismiss_first_run
  settle
}
# seed_history LINE...  : a shell that runs the lines in ~/demo and ends, so that the next shell has
# a history (the commands really ran)
seed_history() {
  boot "$DEMO"
  local l
  for l in "$@"; do run "$l"; done
  key C-d; sleep 0.5
  tmux kill-session -t "$S" 2>/dev/null || true
}
# fresh  : a new shell in the same home (the history stays)
fresh() { tmux kill-session -t "$S" 2>/dev/null || true; boot "$@"; }
# clear_screen  : Ctrl+L, so a scene shows only what it is about
clear_screen() { key C-l; settle 0.5; }

# ollama_config  : config.toml that points at the Ollama server on this computer (the AI scenes
# that talk to a model run with `# net: host`; answers differ from run to run)
ollama_config() {
  mkdir -p "$HOME/.config/oh-my-shell"
  printf '[ai]\nprovider = "ollama"\nmodel = "qwen2.5-coder:7b"\n' > "$HOME/.config/oh-my-shell/config.toml"
}
# ask_ai LINE  : types an AI line and waits for the plan panel
ask_plan() { line "$1"; wait_for "Run all" 90; settle 1; }
