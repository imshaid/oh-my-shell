# Syntax highlighting while typing: the line is not entered.
TITLE="Highlighting as you type"
ROWS=8
fixture
boot
clear_screen
type_text 'cat notes.txt | grep -i "todo" > out.txt; gti status # a comment'
settle 0.8
snap highlight live
