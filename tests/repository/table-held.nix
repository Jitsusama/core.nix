# Whether the table the checks' descriptions were, which stays until the change
# after their move deletes it, still stands as it did, by its sha256. Nothing
# reads it, so a change editing it meanwhile would merge green and lose its
# edit; this says so instead, for every-check-says-what-it-proves to fail on.
# It pins the table whole, its note too, so only a change to the table fails,
# never one to the folder, and a rebase onto a main that moved the table pins
# it again.
{ lib }:
table: sha256:
lib.optional (builtins.hashFile "sha256" table != sha256) (
  "${baseNameOf table} changed, but nothing reads it since its sentences moved to "
  + "check-descriptions/: put the change in check-descriptions/<check>.nix and leave "
  + "${baseNameOf table} as it stood"
)
