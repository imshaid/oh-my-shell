# `omsh status` and `omsh ai status` in a new home.
TITLE="omsh status"
ROWS=22
fixture
boot
run "omsh status"
snap status
clear_screen
TITLE="omsh help and the version"
run "oh-my-shell --version"
run "omsh help"
snap version-help
