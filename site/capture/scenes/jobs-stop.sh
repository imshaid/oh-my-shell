# Ctrl+Z stops the foreground job; bg and fg continue it.
TITLE="Stop, bg and fg"
ROWS=30
fixture
boot
line 'sleep 500'
settle 1
key C-z
wait_prompt
run 'jobs'
run 'bg'
line 'fg'
settle 1
key C-c
wait_prompt
snap jobs-stop
