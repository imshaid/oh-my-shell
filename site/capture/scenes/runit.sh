# A risky line: the "Run it?" panel, and answering no.
TITLE="Run it?"
ROWS=26
fixture
boot
clear_screen
line 'rm -rf build'
wait_for "Run it?"
settle 0.8
snap runit
key n
wait_prompt
run 'ls build | head -n 3'
snap runit-no
