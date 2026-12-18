# mycelium-acts-NAME is every door a machine's node starts an act by, one for each act the
# machine declares (modules/mycelium/acts/system.nix), so core builds none for the check to
# run. A door takes no word, or the one its act says it takes, and does its act whatever
# is typed after it, where a command answers --help first, and none was seen before the check read a name Nix works out.
{ mycelium-acts-NAME = [ "helps" ]; }
