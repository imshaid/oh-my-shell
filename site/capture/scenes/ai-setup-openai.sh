# `omsh ai setup` for openai, up to the key prompt, then Ctrl+C: nothing is saved.
TITLE="omsh ai setup: openai"
ROWS=12
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"
type_text 'openai'
settle 0.5
key Enter
wait_for "API key (what you type is hidden)"
settle 0.5
key C-c
wait_for "cancelled; nothing was saved"
wait_prompt
settle 0.3
snap ai-setup-openai
