# Pipes and redirections.
TITLE="Pipes and redirections"
ROWS=24
fixture
boot
run 'sort -t, -k3 -nr data.csv | head -n 2 > top.txt && cat top.txt'
run 'wc -l < data.csv'
run 'ls /nonexistent 2>&1 | wc -c'
run 'rm top.txt'
snap lang-pipes
