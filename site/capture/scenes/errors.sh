# A command that is not found, one that cannot run, and how the exit status shows.
TITLE="Errors and exit status"
ROWS=30
fixture
boot
run 'gti status'
run './notes.txt'
run 'ls /nonexistent'
run 'false'
run 'echo "status was $?"'
snap errors
