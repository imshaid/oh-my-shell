# Another dangerous line: chmod -R.
TITLE="chmod -R"
ROWS=26
fixture
boot
clear_screen
line 'chmod -R 777 .'
wait_for "Run it?"
settle 0.8
snap chmod
key n
wait_prompt
