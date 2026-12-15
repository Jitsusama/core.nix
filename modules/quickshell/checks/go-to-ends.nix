# The lines the shell itself must write of a Go To's ends, reports on or off,
# each without the "sessions: " it opens with and each whole but the one that
# ends in how long a late window took, a start by the space and three dots
# it ends in (modules/quickshell/tests/sessions-wrote.sh): what the two Go To
# checks hand their builder (checks/sessions.nix, goToCaseHeard), kept apart
# so that file stays under its length.
let
  moved = "the focus moved since the press";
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
  # nothing again (modules/quickshell/tests/sessions-go-to-ostiole.qml).
  ostiole = [
    "Go To raised the ostiole turned to TURNSHOWN, window 51"
    "Go To asked nothing more of TURNSHOWN: an ostiole is still being asked to show it"
    "Go To raised the ostiole already on LATELYSHOWN, window 50"
    "Go To left the ostiole already on LATELYSHOWN where it is, window 50: ${moved}"
    "Go To opened an ostiole on NAPMOVED, held here, left where it opened: ${moved}"
    "Go To left the viewer of SEENREFUSED where it is, window 62: ${moved}"
    "Go To opened an ostiole on HOSTREFUSED, held here"
    "Go To raised the ostiole opened on HOSTREFUSED, window 61"
    "Go To opened an ostiole on AWAYNONE, on elsewhere"
    "Go To left the ostiole opened on NAPLISTED where it is, window 62: ${moved}"
  ];
}
