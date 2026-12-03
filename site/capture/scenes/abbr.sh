# An abbreviation expands when you press space.
TITLE="Abbreviations"
ROWS=14
fixture
mkdir -p "$HOME/.config/oh-my-shell"
printf '[editor.abbreviations]\ngst = "git status"\n' > "$HOME/.config/oh-my-shell/config.toml"
boot
clear_screen
type_text 'gst'
settle 0.4
key Space
settle 0.8
snap abbr live
key Enter
wait_prompt
snap abbr-ran
