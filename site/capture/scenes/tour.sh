# `omsh tour`: the one-minute walk, a page at a time (Enter for the next page).
TITLE="omsh tour"
ROWS=34
fixture
boot
line "omsh tour"
wait_for "(1 of 6)"
key Enter; wait_for "(2 of 6)"
key Enter; wait_for "(3 of 6)"
settle 0.5
snap tour-1
key Enter; wait_for "(4 of 6)"
key Enter; wait_for "(5 of 6)"
key Enter; wait_for "(6 of 6)"
settle 0.5
snap tour-2
