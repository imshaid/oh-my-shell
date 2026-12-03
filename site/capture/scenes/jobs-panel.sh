# `jobs -i`: the jobs table with Foreground, Background, Stop and Kill.
TITLE="jobs -i"
ROWS=24
fixture
boot
run 'sleep 300 &'
line 'sleep 500'
settle 1
key C-z
wait_prompt
line 'jobs -i'
wait_for "Foreground"
settle 0.5
snap jobs-panel
key Escape
