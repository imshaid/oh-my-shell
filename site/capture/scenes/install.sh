# net: host
# The install command of the README, run for real, and the installer's own help.
# (The one scene that uses the network: it downloads the release asset from GitHub. The image
# already holds the program, so this installs over it, into the same folder.)
ROWS=24
TITLE="The installer"
start -c "$HOME" env PS1='❯ ' bash --norc -i
sleep 0.5
line "curl -fsSL https://github.com/imshaid/oh-my-shell/releases/latest/download/install.sh | sh"
wait_for "installer" 60
sleep 3
for i in $(seq 1 180); do screen | grep -q "omsh update" && break; sleep 1; done
sleep 1
snap install-run
tmux kill-session -t "$S"
TITLE="The installer's options"
start -c "$HOME" env PS1='❯ ' bash --norc -i
sleep 0.5
line 'u=https://github.com/imshaid/oh-my-shell/releases/latest/download'
sleep 0.3
line 'curl -fsSL $u/install.sh | sh -s -- --help'
sleep 4
snap install-help
