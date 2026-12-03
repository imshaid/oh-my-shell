# A line that holds something that looks like a key is not stored in the history.
TITLE="Secrets stay out of the history"
ROWS=18
fixture
boot
run 'echo before'
# the key-shaped text is made here, at run time, so that no source file holds one
tok="ghp_$(printf 'a%.0s' $(seq 1 36))"
run "export GITHUB_TOKEN=$tok"
run 'echo after'
clear_screen
run 'history -n 5'
snap secrets
