# shellcheck shell=bash
# Stands in for a portal running, for the check that asks whether a file's
# line names one (modules/quickshell/checks/sessions.nix): laid out as a
# program named `portal`, which is the name the kernel keeps of it and the
# shell reads, it runs on until the check ends it, doing nothing.
#
# usage: portal
sleep 600 &
wait
