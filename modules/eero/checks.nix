# The checks of eero, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# eero seals its session with systemd's credential service, and builds only
# on Linux.
onLinux {
  # eero's tests run as it builds: the contract's answers and a short
  # history read into exactly the model home-network.json holds, a read not
  # yet made reads as unknown, eero failing, refusing and a session aged
  # past refreshing are told apart, each part of the home network is read
  # at its own pace and faster while someone listens, an outage keeps the
  # last figures and says since when and why, a listener on the socket is
  # written the model on joining and on every change, the history keeps
  # and draws what moves in a database of its own in memory or a temporary
  # folder, the look at the internet is timed against listeners on this
  # machine and its outages drawn from sequences of looks, the status line says what eero said and nothing it didn't,
  # each change worth a notice between two models is told once in its words, from the internet
  # out and back to an event no other notice says, and nothing before eero's first answer,
  # what each notice said is kept and the last 30 days of it drawn into the model, at most
  # 50 and one a notice, a history from before the words were kept keeping its rows,
  # and the conferencing setting is sent as eero takes it and counted only
  # once read back. A device's address is kept or freed only as asked on
  # the socket, refusing to keep one another device or eero holds or one
  # outside the range, or to free one a port forward may reach, each judged
  # by eero's list read back; each ask is logged whole with who asked
  # before it's done and after, and one that can't be logged isn't done; the
  # socket answers its own account alone; and the session is sealed 600 in
  # a folder of 700. Every view's page is held to a golden one drawn from
  # home-network.json (src/views/golden/), its figures lined up by their
  # point with their units beside them, a missing one as a dash; a cloud
  # that isn't answering, a session signed out and a reading grown old are
  # said in the head with what to do; a name two devices share is refused
  # with each one's address; colour comes only on a terminal and changes no
  # character; each view's JSON is the record's own slice of it; and a
  # watch draws its view again from each model the socket writes.
  eero-reads-what-eero-says = pkgs.callPackage ./package.nix { };
  # net's own golden record (../net/tests/network.json) is heard as net's:
  # read whole, not quiet, its worst the first concern net lists that isn't
  # a ceiling, each device net reads heard by its address as net reads it,
  # and its all-clear read as net's too (src/net/heard_tests.rs). Run here
  # and not as eero's package builds, by the one test the package leaves
  # unrun, so net blessing its record builds this and no new eero
  # (package.nix). The test is asked for by its whole name, and what the
  # tests print is read once they're done: unless that one test passed,
  # this fails, as where it was renamed or cut.
  eero-hears-nets-own-record =
    let
      test = "net::heard::tests::nets_own_golden_record_is_heard_as_nets";
    in
    (pkgs.callPackage ./package.nix { golden = true; }).overrideAttrs {
      pname = "eero-hears-nets-own-record";
      # The case lives in the daemon's own binary, so the integration
      # binaries, which hold none of it, aren't built or run.
      cargoTestFlags = [
        "--bin"
        "eero"
      ];
      checkFlags = [
        "--ignored"
        "--exact"
        test
      ];
      checkPhase = ''
        cargoCheckHook | tee "$NIX_BUILD_TOP/tests-ran"
        if [ "$(grep -cxF "test ${test} ... ok" "$NIX_BUILD_TOP/tests-ran")" != 1 ]; then
          echo "no test named ${test} passed: net's record was held to nothing" >&2
          exit 1
        fi
      '';
      installPhase = ''
        touch $out
      '';
    };
  # clippy finds nothing in eero, its tests included.
  eero-passes-clippy = passesClippy "eero-passes-clippy" (pkgs.callPackage ./package.nix { });
  # eero completes in zsh, typed in a real line editor with the real eero
  # over home-network.json and the completion home.nix installs, down its
  # tree as help lists it: each collection once and no old spelling, each
  # node by its location, each device by its name or, where another shares
  # it, its address, each profile, what a node or profile holds after its
  # name, an act's own words, the old spellings as they were, and --json
  # after a view (tests/eero-completion.zsh). One profile's name is given
  # a backslash, which zsh takes off unless the kit's script escapes it.
  eero-completes-in-zsh =
    pkgs.runCommandLocal "eero-completes-in-zsh"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./package.nix { })
          pkgs.jq
          pkgs.zsh
        ];
      }
      ''
        export HOME=$PWD XDG_RUNTIME_DIR=$PWD/run
        mkdir -m 700 run
        mkdir run/eero
        jq '.profiles[2].name = "profile\\3"' ${./home-network.json} \
          > run/eero/home-network.json
        zsh -f ${./tests/eero-completion.zsh} \
          ${pkgs.callPackage ./completion.nix { }}/share/zsh/site-functions/_eero
        touch $out
      '';
}
