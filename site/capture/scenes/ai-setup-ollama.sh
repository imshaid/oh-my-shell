# `omsh ai setup` for Ollama when Ollama is not running, then Ctrl+C.
TITLE="omsh ai setup: Ollama, not running"
ROWS=12
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"
settle 0.4
key Enter
wait_for "Ollama address"
settle 0.4
key Enter
wait_for "Model name"
settle 0.5
key C-c
wait_for "cancelled; nothing was saved"
wait_prompt
settle 0.3
snap ai-setup-ollama
