# A line the shell treats as critical.
TITLE="A critical line"
ROWS=26
fixture
boot
clear_screen
line 'rm -rf /'
wait_for 'to run it:' 20
settle 0.5
snap critical
key Enter
wait_prompt
snap critical-after
