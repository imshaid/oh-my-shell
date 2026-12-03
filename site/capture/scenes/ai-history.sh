# net: host
# `? history ...` searches your own history with a model's help; nothing runs.
TITLE="? history"
ROWS=30
fixture
ollama_config
seed_history 'git status' 'cat notes.txt' 'grep -n todo notes.txt' 'cat missing.txt' 'wc -l data.csv' 'du -sh build'
fresh
clear_screen
line '? history the commands that failed today'
for i in $(seq 1 90); do screen | grep -qE "in [0-9]+ " && break; sleep 1; done
sleep 2
wait_prompt
snap ai-history
