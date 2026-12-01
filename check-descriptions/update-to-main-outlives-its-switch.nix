''
  neither NixOS nor nix-darwin restarts update-to-main while it switches them: the service never
  restarts on a switch, the Mac's daemon names no store path, both start it from the running
  system, the Mac's waiting until that system holds it, and its askers are its group's members
''
