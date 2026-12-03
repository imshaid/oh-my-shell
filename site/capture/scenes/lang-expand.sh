# Expansions: parameters, arithmetic, command substitution, globbing.
TITLE="Expansions"
ROWS=22
fixture
boot
run 'name=omsh'
run 'echo "${name:-none} ${missing:-fallback} ${#name} ${name%sh}"'
run 'echo $((6 * 7)) $(echo nested) ~'
run 'echo src/*.sh docs/*.md'
run 'set -- a b c; echo $# "$@"'
snap lang-expand
