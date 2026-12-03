# net: host
# `?? command` explains a command; nothing runs.
TITLE="?? explains a command"
ROWS=34
fixture
ollama_config
boot
clear_screen
line '?? tar -xzf backup.tgz -C /tmp'
for i in $(seq 1 90); do screen | grep -q "in 2" && break; sleep 1; done
sleep 1
wait_prompt
snap ai-explain
