# net: host
# In the plan panel `i` shows the details of the call and `v` shows what was sent to the model.
ROWS=50
fixture
ollama_config
boot
clear_screen
ask_plan '? show the three biggest files in the build folder'
key i
settle 1
TITLE="i: the details of the call"
snap ai-plan-details
key Escape; settle 0.6
key v
settle 1.2
TITLE="v: what was sent to the model"
snap ai-context
key Escape
wait_prompt
