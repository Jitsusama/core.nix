# The checks of the repositories a machine lays commits of, which
# checks.nix gathers with every other folder's; its opening comment says
# what each kind of check proves. The first reads a machine's evaluation
# and runs nothing; the second runs the program the declared words name
# against a repository made up in its own build, with no network and no
# node (lays-a-commit-test.sh): that a node hands those words a commit's id and a folder, and
# fences what runs there, is mycelium's own to hold, in its node's
# tests.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  inherit (pkgs) lib;
  # Two repositories of a machine that declares itself, one fetched over
  # the network and named in small letters and a dash, which says
  # nothing of which commits are laid nor of who pushes there, the
  # other from a folder and named in every kind of letter a name
  # takes, which says any branch's and that nobody else pushes there;
  # both made up.
  repositories = {
    some-work = {
      source = "https://example.org/someone/some-work.git";
      says = "the work this machine builds and tests";
    };
    Other_1 = {
      source = "/srv/git/other";
      held = "branch";
      othersPush = false;
      says = "another";
    };
  };
  declaring = {
    home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
  };
  naming = more: {
    home-manager.users.someone.jitsusama.mycelium.repositories = more;
  };
  linux =
    more:
    bareNixos [
      self.nixosModules.workstation
      declaring
      (naming more)
    ];
  mac = bareDarwin [
    self.darwinModules.workstation
    declaring
    (naming repositories)
  ];
  # What a machine's declaration says, read as mycelium reads it: the
  # text may name programs of the store, which fromJSON refuses unless
  # it forgets it was built from them, and the words are the same.
  said =
    machine:
    builtins.fromJSON (
      builtins.unsafeDiscardStringContext (account machine).xdg.configFile."mycelium/declared.json".text
    );
  # Where a system links the account's packages, which the declared
  # words name rather than the store, so a new git moves no declared
  # file and starts no node again.
  linked = "/etc/profiles/per-user/someone/bin/mycelium-lays-a-commit";
  # What a machine naming those two declares of them, and no word more:
  # one that says nothing of which commits are laid lays its trunk's,
  # and one that says nothing of who pushes there says others do, where
  # one that says nobody else does writes no such key.
  declared = lib.mapAttrs (
    _: repository:
    {
      lays = [
        linked
        (repository.held or "trunk")
        repository.source
      ];
      inherit (repository) says;
    }
    // lib.optionalAttrs (repository.othersPush or true) { others_push = true; }
  ) repositories;
  program = machine: (account machine).jitsusama.mycelium.laysACommit;
  # Whether a machine declares those two as the node reads them and
  # links the program their words name.
  declares =
    machine:
    (said machine).repositories == declared
    && lib.elem (program machine) (account machine).home.packages
    && (program machine).meta.mainProgram == "mycelium-lays-a-commit";
  # What a machine naming repositories wrongly is refused with, of this
  # module's own refusals.
  refused =
    wrongly:
    map (refusal: refusal.message) (
      lib.filter (
        refusal: !refusal.assertion && lib.hasInfix "jitsusama.mycelium.repositories" refusal.message
      ) (account (bareNixos ([ self.nixosModules.workstation ] ++ wrongly))).assertions
    );
  refusedOnly = wrongly: saying: map (lib.hasInfix saying) (refused wrongly) == [ true ];
  one =
    name: source:
    naming {
      ${name} = {
        inherit source;
        says = "one";
      };
    };
  none = linux { };
  laying = program (linux repositories);
in
onLinux {
  # A machine's declaration says each repository it names as the node
  # reads one, the words that lay a commit of it and what it is: one
  # program, named where the system links the account's packages,
  # which commits it lays, the trunk's where the machine says nothing
  # and any branch's only where it says so, and the source, on NixOS
  # and on a Mac alike, with that program among the account's packages.
  # It says others push to each but one it says nobody else pushes to,
  # which writes no such key. A machine that names none says no
  # repositories at all and is handed no program. One named with a
  # letter mycelium wouldn't take, one whose source git would read as an
  # option or as two words, and one on a machine that declares nothing
  # of itself are each refused in this module's words.
  mycelium-declares-the-repositories-a-machine-names =
    holds "mycelium-declares-the-repositories-a-machine-names"
      "A machine naming two repositories doesn't declare each as the words that lay a commit of it, one program its system links, then trunk where it says nothing of which commits are laid and branch only where it says so, and then the source, with what it is, that others push there unless it says nobody else does, and no word more, on NixOS or on a Mac, or doesn't hold that program among the account's packages; one naming none declares repositories or holds the program; or a name mycelium wouldn't take, a source that opens with a dash or holds a space, or a machine that declares nothing of itself is refused nothing, or more than its own line."
      (
        declares (linux repositories)
        && declares mac
        && !((said none) ? repositories)
        && !(lib.elem (program none) (account none).home.packages)
        &&
          refused [
            declaring
            (naming repositories)
          ] == [ ]
        && refusedOnly [ declaring (one "some.work" "/srv/git/other") ] "Each name in"
        && refusedOnly [ declaring (one "some-work" "--upload-pack=/bin/true") ] "Each source in"
        && refusedOnly [ declaring (one "some-work" "/srv/git/an other") ] "Each source in"
        && refusedOnly [ (naming repositories) ] "needs a machine that declares itself"
      );

  # The program, told trunk, lays the one commit it is asked for, an
  # older one as readily as the newest, in a folder that wasn't there,
  # open to the account's group and closed to everyone else, leaving
  # nothing beside it, started as a node starts it: in the root folder
  # with an empty environment; and a commit only another branch holds
  # ends it 77, which told branch it lays. Told either, a commit its
  # source holds on no branch, as a forge holds the head of a change a
  # stranger proposes, ends it 77 and lays nothing; one its source
  # doesn't hold ends it other than 0; and other than its four words,
  # or a first that is neither, ends it 64 and lays nothing
  # (lays-a-commit-test.sh).
  mycelium-lays-the-commit-it-is-asked =
    pkgs.runCommandLocal "mycelium-lays-the-commit-it-is-asked" { nativeBuildInputs = [ pkgs.git ]; }
      ''
        bash ${./lays-a-commit-test.sh} ${lib.getExe laying}
        touch "$out"
      '';
}
