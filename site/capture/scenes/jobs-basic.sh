# Background jobs: `&`, jobs, kill.
TITLE="Background jobs"
ROWS=30
fixture
boot
run 'sleep 300 &'
run 'sleep 400 &'
run 'jobs'
run 'kill %1'
settle 0.5
run 'jobs'
snap jobs-basic
