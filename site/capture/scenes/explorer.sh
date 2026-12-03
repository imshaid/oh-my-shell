# Ctrl+R: the history explorer.
TITLE="Ctrl+R history explorer"
ROWS=22
fixture
seed_history 'git status' 'ls -la src' 'cat notes.txt' 'grep -n todo notes.txt' 'git log --oneline' \
  'cat missing.txt' 'make build' 'wc -l data.csv' 'sort data.csv' 'head -n 2 data.csv' 'echo done' \
  'git diff --stat' 'du -sh build' 'ls docs' 'git show --stat' 'tail -n 3 logs/app.log'
fresh
clear_screen
key C-r
settle 1.2
snap explorer
type_text 'git'
settle 0.8
snap explorer-query
key Escape
