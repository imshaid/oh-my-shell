# A config.toml with [ai] filled in by hand, and no key stored: status and test.
TITLE="omsh ai status"
ROWS=22
fixture
mkdir -p "$HOME/.config/oh-my-shell"
printf '[ai]\nprovider = "ollama"\nmodel = "llama3.2"\n' > "$HOME/.config/oh-my-shell/config.toml"
boot
clear_screen
run 'omsh ai status'
run 'omsh ai test'
run 'omsh ai details'
snap ai-status
