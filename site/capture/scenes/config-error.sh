# A config.toml with a mistake: the shell starts with the defaults and says where.
TITLE="A mistake in config.toml"
ROWS=14
fixture
mkdir -p "$HOME/.config/oh-my-shell"
printf '[ui]\nstyle = "spaced"\nmotion = [broken\n' > "$HOME/.config/oh-my-shell/config.toml"
start -c "$DEMO" oh-my-shell
sleep 2
settle
snap config-error live
