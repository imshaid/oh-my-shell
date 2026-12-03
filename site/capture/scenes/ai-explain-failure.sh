# net: host
# Alt+? after a failed command: the shell sends the command and its exit status, nothing else.
TITLE="Alt+? explains a failure"
ROWS=48
fixture
ollama_config
boot
clear_screen
run 'cat missing.txt'
key M-?
for i in $(seq 1 90); do screen | grep -qE "in [0-9]+" && break; sleep 1; done
sleep 2
snap ai-explain-failure
