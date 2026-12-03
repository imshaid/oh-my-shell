# Ctrl+C stops the command, not the shell.
TITLE="Ctrl+C"
ROWS=16
fixture
boot
line 'sleep 30'
settle 1
key C-c
wait_prompt
run 'echo the shell is still here'
snap ctrlc
