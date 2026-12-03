# The two commands of the sample page: the version and the `omsh` command list.
TITLE="Oh My Shell: version and commands"
ROWS=22
start oh-my-shell
wait_for "Take the tour"
key Escape
wait_for "Stay up to date"
key Escape
wait_for "❯"
settle
line "oh-my-shell --version"
settle 0.8
line "omsh help"
wait_for "uninstall"
settle
snap sample
