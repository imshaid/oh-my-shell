# net: host
# `omsh update --check` against the real release list.
TITLE="omsh update --check"
ROWS=10
fixture
boot
clear_screen
run 'omsh update --check'
snap update-check
