# net: host
# A plan that names a folder that does not exist gets a "no such path" note.
TITLE="no such path"
ROWS=26
fixture
ollama_config
boot
clear_screen
ask_plan '? list the files in ~/demo-docs'
snap ai-nosuchpath
key Escape
wait_prompt
