# The older holder: the `mycelium` command built from this repository
# as it stood at one pinned commit, the oldest build whose holder a
# node is held to (protocol/the-socket.md says what holds). A holder
# is the build that began its hold and outlives the nodes laid after
# it, so what a node of this tree does with such a holder is shown
# only by running one, and the one check that does (the repository's
# `vm-an-older-holder-runs-under-this-node`) takes its holder from
# here: built by nix from the commit, never a command laid by hand.
#
# `rev` is the one place that commit is named. It moves only by a
# head that says so, to a newer commit, once no live hold was begun
# by a build older than the one it moves to: a node is held to every
# holder from here on. One from before it is not refused for its
# age, which a node doesn't read: a node judges a holder by the words
# it runs with alone, so a hold left behind by a pin moved too soon
# is named starts that no check runs. Which build began each live
# hold is read on every machine that holds any, as the account its
# node runs as: a holder's record names the holder's process, whose
# `/proc/<pid>/exe` is its build's store path and whose start is the
# latest its build can be; where a build says no commit, the pin is
# a commit of main from before the oldest of those starts.
#
# The commit is one main's history holds, never a fork's or an
# unmerged head's, which git answers for too: that it is an
# ancestor of origin's main is asked of git (`merge-base`, with
# `--is-ancestor`) for each commit the pin moves to, this one
# among them. Moving it, both hashes move with
# it: `hash` is of the commit's tree and the vendor's of what its
# lock names, each printed by a build given `lib.fakeHash` in its
# place. Each fetch is named for the commit, so one moved with a
# hash left behind is fetched and refused, where under one name the
# store would hand back the commit before. The words
# older-holder-test.sh begins its node-begun holder with are that
# commit's node's, and are read again from the commit it moves to.
# This one is of the crate's own history, where the crate is the
# whole tree; one moved to a commit where the crate is this folder
# names the folder as its `sourceRoot`, here and for the vendor.
# A head that moves it runs `vm-an-older-holder-runs-under-this-node`
# whole before it merges, whether or not `merge-net needs` names it.
#
# It is built as this tree's package is (package.nix), from that
# commit's code and that commit's lock, so what differs from a node's
# own command is the source alone, and it is that commit's code as
# today's compiler builds it, not the very command a hold of its day
# runs. Where a newer compiler or package.nix no longer builds it,
# the pin stays and the source takes a patch here that changes
# nothing a holder does. Its crates are fetched by the lock's hash
# and not read from the lock as this tree's are, since the lock is
# in a fetched source, which nothing may read while the flake is
# evaluated.
{ pkgs, package }:
let
  rev = "d6a3ecc01c23442ca5d0132bbd672ad7bcd5305b";
  src = pkgs.fetchFromGitHub {
    name = "mycelium-older-${rev}";
    owner = "Jitsusama";
    repo = "core.nix";
    inherit rev;
    # By git, which reaches a commit no branch's head is at.
    forceFetchGit = true;
    hash = "sha256-3s6LxAX5zYDyju+e029kMRdbJQ2P8NzeYxqB88rF9UE=";
  };
in
package.overrideAttrs (old: {
  pname = "mycelium-older";
  inherit src;
  cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
    inherit src;
    name = "mycelium-older-${rev}";
    hash = "sha256-ziHfj8ffkBkTdf97MAI1x5K+Yf2yKdE0Q+SlvXmNWs0=";
  };
  passthru = (old.passthru or { }) // {
    # The commit it was built from, for whatever says which holder it
    # ran.
    inherit rev;
  };
  meta = old.meta // {
    description = "The mycelium command as the oldest holder a node is held to was built";
  };
})
