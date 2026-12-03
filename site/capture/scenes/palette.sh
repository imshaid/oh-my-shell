# Ctrl+P: the command palette.
TITLE="Ctrl+P command palette"
ROWS=22
fixture
boot
clear_screen
key C-p
settle 1.2
snap palette
type_text 'hist'
settle 0.8
snap palette-query
key Escape
