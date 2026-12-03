# Answer "Move to trash": the files go to the trash, and undo puts them back.
TITLE="Trash and undo"
ROWS=22
fixture
boot
clear_screen
line 'rm -rf build'
wait_for "Run it?"
settle 0.5
key t   # the shortcut for "Move to trash"
wait_prompt
run 'ls build'
snap trash-moved
clear_screen
line 'undo'
wait_for "filter"
settle 0.8
snap undo-pick
key Enter
wait_for "Undo this?"
settle 0.8
snap undo-review
key y   # Enter alone takes the safe choice, Cancel
wait_prompt
run 'ls build | head -n 3'
snap undo-done
