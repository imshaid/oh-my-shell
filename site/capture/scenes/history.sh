# The history builtin.
TITLE="The history builtin"
ROWS=30
fixture
seed_history 'git status' 'cat notes.txt' 'grep -n todo notes.txt' 'cat missing.txt' 'make build' 'wc -l data.csv'
fresh
clear_screen
run 'history -n 4'
run 'history --failed'
run 'history search todo'
snap history
