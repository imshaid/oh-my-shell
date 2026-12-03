# The settings view, from the palette.
TITLE="Settings view"
ROWS=30
fixture
boot
clear_screen
key C-p
settle 0.8
type_text 'settings'
settle 0.6
key Enter
settle 1.2
snap settings
key Down Down Down
settle 0.6
snap settings-moved
key Escape
