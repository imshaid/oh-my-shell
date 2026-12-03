# NO_COLOR: the same shell without colors.
TITLE="NO_COLOR=1"
ROWS=18
fixture
boot "$DEMO" NO_COLOR=1
run 'ls src'
run 'gti'
run 'false'
snap nocolor
