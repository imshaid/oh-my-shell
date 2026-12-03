# `omsh update --check` with no network.
TITLE="omsh update --check, offline"
ROWS=16
fixture
boot
run 'omsh update --check'
snap update-offline
