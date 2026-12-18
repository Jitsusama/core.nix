# The program call-transcripts turns to where the larger model has no
# memory to load into, made of `asks`, the command that loads the
# smaller model and answers, as a shell reads it: barred as the larger
# one's is (barred.nix), given as its cache the folder the service
# names in SUMMARIZER_SMALLER_CACHE, and not told of the socket the
# service names in SUMMARIZER_ROOM.
#
# A load lets go of whatever else its cache folder holds
# (modules/dictation/service/src/cache.rs), so two models kept in one folder
# would each compile again after the other's load. With no folder
# named it ends, rather than compile into wherever it's run from.
#
# The room root makes at that socket is the larger model's, by its
# size (nixos.nix): made for the smaller it would take over twice the
# cache this one needs, and rest the socket for the larger's next
# round. So the smaller asks its own account's groups alone.
{ callPackage, coreutils }:
asks:
callPackage ./barred.nix { } (
  "${coreutils}/bin/env --unset=SUMMARIZER_ROOM "
  + ''SUMMARIZER_CACHE="''${SUMMARIZER_SMALLER_CACHE:?}" ''
  + asks
)
