# `j`: jump to a folder you have been in.
TITLE="j: smart jump"
ROWS=18
fixture
seed_history 'cd src' 'ls' 'cd ../docs' 'ls' 'cd ..'
boot "$HOME"
clear_screen
run 'j docs'
run 'pwd'
run 'j -'
snap jump
