# A hint from history, shown in gray after the cursor.
TITLE="A hint from your history"
ROWS=8
fixture
seed_history 'git status' 'ls -la src' 'cat notes.txt' 'grep -n todo notes.txt' 'git log --oneline'
fresh
clear_screen
type_text 'grep -n'
settle 1
snap hint live
