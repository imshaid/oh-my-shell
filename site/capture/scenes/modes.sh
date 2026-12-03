# The ways to start the shell without a prompt: -c, a script, input from a pipe, --no-ai.
TITLE="Start modes"
ROWS=32
fixture
boot
run "oh-my-shell -c 'echo \"command: \$0, argument: \$1\"' demo one"
run "printf 'echo this is a script\necho it got: \$1\n' > hello.sh"
run "oh-my-shell hello.sh first"
run "echo 'echo this came from a pipe' | oh-my-shell"
run "rm hello.sh"
snap modes
