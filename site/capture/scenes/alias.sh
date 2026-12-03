# Aliases, `type`, and init.omsh (read before the first prompt).
TITLE="Aliases and init.omsh"
ROWS=26
fixture
mkdir -p "$HOME/.config/oh-my-shell"
printf 'alias ll="ls -l"\nexport EDITOR=nano\ngreet() { echo "hello, $1"; }\n' > "$HOME/.config/oh-my-shell/init.omsh"
boot
clear_screen
run 'type ll'
run 'type cd'
run 'type greet'
run 'greet there; echo $EDITOR'
snap init
