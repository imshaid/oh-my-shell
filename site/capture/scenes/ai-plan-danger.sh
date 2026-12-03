# net: host
# A plan with a step the safety rules call dangerous: the plan panel, then Run all.
TITLE="A plan with a dangerous step"
ROWS=34
fixture
ollama_config
boot
clear_screen
ask_plan '? delete the build folder'
snap ai-plan-danger
key Enter
wait_for "Run it?" 30
settle 1
TITLE="The safety question comes first"
snap ai-plan-danger-ask
key n
wait_prompt
