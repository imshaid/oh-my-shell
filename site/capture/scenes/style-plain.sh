# ui.style = "plain" and prompt.transient = true, set in config.toml.
TITLE="The plain style and the transient prompt"
ROWS=18
fixture
mkdir -p "$HOME/.config/oh-my-shell"
printf '[ui]\nstyle = "plain"\n\n[prompt]\ntransient = true\n' > "$HOME/.config/oh-my-shell/config.toml"
boot
clear_screen
run 'echo first'
run 'ls src'
run 'false'
snap style-plain
