# When a made machine's kit says it was made: the count of seconds
# since 1970 began that the machine's repository lays as the file
# `made` at the kit's root, where mycelium reads it (its PROTOCOL.md,
# a machine's `kit`) and, for work that weighs kits, places on the kit
# that says the latest.
#
# It is the newest date among the locked sources the kit's programs
# are built from, as the repository gives them: its flake's inputs,
# each saying when it was last changed. Never a build's clock, which
# Nix fixes at 1 or at 1980: mycelium would believe it and rank that
# kit over every kit that says nothing. And never the repository's own
# date where an image is named by its machine's derivation: a date
# that moved with each of its commits, or with who evaluated it, would
# rename every image and split the name one machine asks for from the
# one another built.
#
# So an image changed by the repository alone says the same second as
# the one before it. mycelium tells kits made the same second apart by
# when its node first heard each, as it does kits that say nothing.
#
# Known, and not cured here:
#
# - A source moved back says an earlier date, so the machines of the
#   image withdrawn say the later one and are placed on ahead of the
#   image that replaced it, for as long as they stand. Go back by a new
#   commit of the source, which says a new date, or end the withdrawn
#   image's machines.
# - No date is too late to be taken: evaluation reads no clock, so a
#   source whose commit says a year to come lays a kit ranked over
#   every honest one. The sources are locked by hash, so it takes a
#   commit of one saying so.
# - The date is one for every evaluator only under the lock. Where a
#   source is overridden by a path, it is what that evaluator's Nix
#   says of the path, and the image's name moves with it.
#
# Refused at evaluation where the newest is before 2020 began. The
# value of refusing: every source a kit is built from is younger than
# that, so such a date is a build's clock or no date at all, and a kit
# laid with it would be ranked by a date nobody meant.
{
  # The sources, each a flake input or anything else that says when it
  # was last changed by `lastModified`; one that says nothing counts
  # as older than any.
  sources,
}:
let
  floor = 1577836800;
  newest = builtins.foldl' (latest: one: if one > latest then one else latest) 0 (
    map (source: source.lastModified or 0) sources
  );
in
if newest >= floor then
  newest
else
  throw "modules/gcp-node/kit-made.nix: the newest date among the kit's sources is ${toString newest}, before 2020 began, so it is a build's clock or none and the kit would say a date nobody meant; build from the flake's lock, or from inputs that say when they were last changed"
