# net: host
# `cmd | ? question`: the output of a command goes to the model with the question.
TITLE="cmd | ? question"
ROWS=24
fixture
ollama_config
boot
clear_screen
line 'cat data.csv | ? who has the highest score'
for i in $(seq 1 90); do screen | grep -qE "in [0-9]+" && break; sleep 1; done
sleep 2
wait_prompt
snap ai-pipe
