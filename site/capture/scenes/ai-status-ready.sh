# net: host
# A working setup: status, one test request, and the details of this session's calls.
TITLE="omsh ai status and test"
ROWS=40
fixture
ollama_config
boot
clear_screen
run 'omsh ai status'
run 'omsh ai test'
snap ai-status-ready
line '?? ls -la'
for i in $(seq 1 90); do screen | grep -qE "in [0-9]+ " && break; sleep 1; done
sleep 1; wait_prompt
clear_screen
line 'omsh ai details'
wait_for "AI call details"
settle 0.8
TITLE="omsh ai details"
snap ai-details
key Escape
