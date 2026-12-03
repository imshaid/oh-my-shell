# Here-documents and here-strings.
TITLE="Here-documents"
ROWS=24
fixture
boot
run 'name=omsh'
line 'cat <<EOF'; settle 0.3
line 'hello $name,'; line 'this is a here-document'; line 'EOF'
settle 0.3; wait_prompt
run 'tr a-z A-Z <<< "shout"'
snap lang-heredoc
