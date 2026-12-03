# `omsh ai setup` for anthropic, up to the key prompt, then Ctrl+C: nothing is saved.
TITLE="omsh ai setup: anthropic"
ROWS=12
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"
type_text 'anth'
settle 0.5
key Enter
wait_for "API key (what you type is hidden)"
settle 0.5
key C-c
wait_for "cancelled; nothing was saved"
wait_prompt
settle 0.3
snap ai-setup-anthropic
