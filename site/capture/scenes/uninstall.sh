# `omsh uninstall`: refused inside the shell, then run from another shell. This runs in a throwaway
# container, so the answers really remove the program there.
TITLE="omsh uninstall"
ROWS=34
fixture
boot
clear_screen
run 'omsh uninstall'
snap uninstall-refused
key C-d
sleep 0.5
tmux kill-session -t "$S" 2>/dev/null || true
start -c "$HOME" env PS1='❯ ' bash --norc -i
sleep 0.5
line 'omsh uninstall'
wait_for "[y/N]"
settle 0.4
snap uninstall-ask live
key y
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  settle 0.8
  if screen | sed '/^ *$/d' | tail -n 1 | grep -q '\[y/N\]'; then key n; fi
done
settle 1
snap uninstall-done
