# Syntax from other shells that Oh My Shell does not run, and what it says.
TITLE="Unsupported syntax"
ROWS=40
fixture
boot
run 'x=(1 2)'
snap unsupported-array
clear_screen
run 'echo {a,b}'
run '[[ -f notes.txt ]] && echo yes'
snap unsupported-other
