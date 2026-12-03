# net: host
# `? request`: the plan panel from a local model (one sample run), then Run all.
TITLE="? request: the plan panel"
ROWS=26
fixture
ollama_config
boot
clear_screen
ask_plan '? show the three biggest files in the build folder'
snap ai-plan
key Enter
wait_prompt
settle 0.5
snap ai-plan-ran
