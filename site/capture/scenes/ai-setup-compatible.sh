# `omsh ai setup` for an OpenAI-compatible server, first on this computer, then on another one.
TITLE="omsh ai setup: OpenAI-compatible server"
ROWS=16
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"
settle 0.4
type_text 'compat'
settle 0.4
key Enter
wait_for "Server address"
settle 0.4
line 'http://192.168.1.20:8080/v1'
wait_for "Continue without a key?"
settle 0.5
key C-c
wait_for "cancelled"
wait_prompt
settle 0.3
snap ai-setup-compatible
