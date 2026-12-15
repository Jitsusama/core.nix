# The lines the shell itself must write of a Go To's ends, reports on or off,
# each without the "sessions: " it opens with and each whole but those that
# end in a time, how long a late window took or how long his keys were still
# at a raise, each a start by the space and three dots it ends in
# (modules/quickshell/tests/sessions-wrote.sh): what the two Go To
# checks hand their builder (checks/sessions.nix, goToCaseHeard), kept apart
# so that file stays under its length.
let
  moved = "the focus moved since the press";
  still = "his keys still since ...";
in
{
  # A window left where it opened: one that came too late, and two after his
  # keys moved (modules/quickshell/tests/sessions-go-to-focuses.qml).
  window = [
    "Go To's window 63 left where it opened: it took ..."
    "Go To's window 64 left where it opened: the focus moved"
    "Go To's window 67 left where it opened: the focus moved"
  ];
  # An end of each kind an ostiole's press takes, and the press that asks
  # nothing again (modules/quickshell/tests/sessions-go-to-ostiole.qml). One
  # shown in an ostiole that runs is said as a row's Reopen is, by the road
  # the two share (Sessions.rowShown), its act named last.
  ostiole = [
    "showed TURNSHOWN in the ostiole in window 51 and raised it, for his Go To: ${still}"
    "Go To asked nothing more of TURNSHOWN: an ostiole is still being asked to show it"
    "showed LATELYSHOWN in the ostiole in window 50 and raised it, for his Go To: ${still}"
    "found LATELYSHOWN in the ostiole in window 50 and left it where it is, for his Go To: ${moved}"
    "showed HELDNONE in no ostiole, for his Go To: the ostiole of process 9002 said no-answer"
    "showed HUNGNEVER in no ostiole, for his Go To: those open were never listed"
    "Go To opened an ostiole on NAPMOVED, held here, left where it opened: ${moved}"
    "Go To left the viewer of SEENREFUSED where it is, window 62: ${moved}"
    "Go To opened an ostiole on HOSTREFUSED, held here"
    "Go To raised the ostiole opened on HOSTREFUSED, window 61"
    "Go To opened an ostiole on AWAYNONE, on elsewhere"
    "Go To left the ostiole opened on NAPLISTED where it is, window 62: ${moved}"
  ];
}
