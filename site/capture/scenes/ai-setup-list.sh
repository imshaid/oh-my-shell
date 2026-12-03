# `omsh ai setup`: the list of providers.
TITLE="omsh ai setup"
ROWS=14
fixture
boot
clear_screen
line 'omsh ai setup'
wait_for "Choose a provider"
settle 0.8
snap ai-setup-list
type_text 'anth'
settle 0.6
snap ai-setup-filter
key C-c
wait_prompt
