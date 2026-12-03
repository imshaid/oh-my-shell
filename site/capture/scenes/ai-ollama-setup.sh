# net: host
# `omsh ai setup` for Ollama with the server running on this computer: pick the model, one check.
TITLE="omsh ai setup: Ollama"
ROWS=22
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"; settle 0.4
key Enter
wait_for "Ollama address"; settle 0.4
key Enter
wait_for "Choose a model" 20; settle 0.8
snap ai-ollama-models
type_text 'coder'; settle 0.5
key Enter
wait_for "AI is set up" 60
wait_prompt
settle 0.5
snap ai-ollama-done
