# Tab completion: paths, then git names.
TITLE="Tab completion"
ROWS=12
fixture
boot
clear_screen
type_text 'cat src/'
key Tab
settle 1
snap tab-path live
key C-c
wait_prompt
clear_screen
type_text 'git ch'
key Tab
settle 1
snap tab-git live
