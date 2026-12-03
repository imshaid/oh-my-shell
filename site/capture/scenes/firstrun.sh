# The first start in a new home: the welcome, "Stay up to date?", and then the first prompt.
TITLE="First start"
ROWS=22
fixture
start -c "$DEMO" oh-my-shell
wait_for "Take the tour"
settle
snap firstrun-welcome
key Escape
wait_for "Stay up to date"
settle
TITLE="First start: the second question"
snap firstrun-update
key Escape
wait_prompt
settle 0.8
TITLE="The first prompt"
snap first-prompt live
