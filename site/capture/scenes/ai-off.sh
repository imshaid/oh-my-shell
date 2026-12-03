# --no-ai: the layer is off for the session.
TITLE="oh-my-shell --no-ai"
ROWS=14
fixture
OMSH_ARGS=--no-ai
boot
clear_screen
run '? list the biggest files here'
run 'omsh ai setup'
snap ai-off
