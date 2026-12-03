# `? request` before AI is set up: nothing is sent.
TITLE="AI is not set up"
ROWS=14
fixture
boot
clear_screen
line '? list the biggest files here'
wait_for "AI is not set up"
settle 0.8
snap ai-not-set-up
key Escape
wait_prompt
snap ai-not-now
