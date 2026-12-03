# Loops, conditions, functions and case, typed over several lines.
TITLE="Loops, functions and case"
ROWS=34
fixture
boot
line 'for f in src/*.sh; do'; settle 0.3
line '  echo "found $f"'; settle 0.2
line 'done'; settle 0.3; wait_prompt
line 'greet() {'; settle 0.3
line '  echo "hi $1"'; settle 0.2
line '}'; settle 0.3; wait_prompt
run 'greet ada'
line 'if [ -f notes.txt ]; then echo present; else echo missing; fi'; settle 0.3; wait_prompt
run 'case "$PWD" in */demo) echo in the demo folder;; *) echo elsewhere;; esac'
snap lang-compound
