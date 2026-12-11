# shellcheck shell=bash
# Stands in for a portal running, for the check that asks whether a file's
# line names one (modules/quickshell/checks/sessions.nix): laid out as a
# program named `portal`, which is the name the kernel keeps of it and the
# shell reads, it runs on until the check ends it, doing nothing; and laid
# out under a longer name that begins and ends with the portal's, as one that
# is no portal. Ended, it ends what it waits on, so none is left running
# behind it; nothing checks that none is.
#
# usage: portal
trap 'kill "$!" 2> /dev/null; exit' TERM
# Ten minutes, past any run of the check, which ends it long before.
sleep 600 &
wait
