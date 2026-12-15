# The program call-transcripts turns to where the larger model has no
# memory to load into, made of `asks`, the command that loads the
# smaller model and answers, as a shell reads it: barred as the larger
# one's is (barred.nix), and given as its cache the folder the service
# names in SUMMARIZER_SMALLER_CACHE.
#
# A load lets go of whatever else its cache folder holds
# (modules/dictation/src/cache.rs), so two models kept in one folder
# would each compile again after the other's load. With no folder
# named it ends, rather than compile into wherever it's run from.
{ callPackage, coreutils }:
asks:
callPackage ./barred.nix { } (
  ''${coreutils}/bin/env SUMMARIZER_CACHE="''${SUMMARIZER_SMALLER_CACHE:?}" '' + asks
)
