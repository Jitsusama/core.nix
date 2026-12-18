# The checks of pi as a windowed session runs it, which pi's checks.nix
# gathers beside its own, kept apart since they change with the patches
# beside them alone. Each runs the patched pi.
{
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # pi as a windowed session runs it, every windowed patch applied exactly.
  windowedPi = import ./. { inherit pkgs; };
  # pi 1.10.0 with the windowed patches as on-1-10 keeps them, for a
  # repository built on core whose pi is ahead of core's own.
  windowedPiOn110 = import ./on-1-10 { inherit pkgs; };
  # Every windowed patch, in its form for core's own pi at the top and its
  # form for pi 1.10 under on-1-10.
  forms = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.fileFilter (file: file.hasExt "patch") ./.;
  };
  # The three tests of how a windowed pi starts, the helper beside them
  # that makes their starts, which each imports, and the one that holds
  # what the test of a start held at a gate is made of.
  starts = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./pi-windowed-starts.mjs
      ./pi-windowed-forks-nothing-unattended.mjs
      ./pi-windowed-begins-only-where-named.mjs
      ./pi-windowed-held.mjs
      ./pi-windowed-starts-at-a-go.mjs
    ];
  };
  # The harness built whole, for no commit, as its own check builds it.
  harness = self.lib.harnessAt {
    commit = null;
    committed = null;
  };
  # pi as a session on a machine that takes the harness as a path runs it:
  # the windowed build of the pi the harness was made ahead with, on the
  # harness's node.
  sessionPi = import ./. {
    pkgs = pkgs // {
      pi-coding-agent = harness.pi;
    };
  };
in
{
  # A windowed pi begun where its launcher says nobody watches asks its
  # terminal neither whether to fork a session named to it nor where to go
  # on with one: one made in another folder opens there as the same session,
  # which an extension it loads is asked to say, one whose folder can't be
  # entered ends the start with 65 and a line before any extension loads,
  # neither forks, a fork asked for by name is still made, nothing pi starts
  # inherits the word, and without the word pi asks as before. The test
  # starts pi itself, its terminal a pipe held open.
  pi-windowed-forks-nothing-unattended =
    pkgs.runCommandLocal "pi-windowed-forks-nothing-unattended" { }
      ''
        HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
          ${starts}/pi-windowed-forks-nothing-unattended.mjs \
          ${windowedPi}/lib/node_modules/pi-monorepo
        touch $out
      '';

  # A windowed pi told the one folder its start may begin in works in no
  # other: where the session it would go on with works elsewhere, by its
  # record or, for a start that names no session, by the folder pi was
  # begun in, it ends with 65 and one line before any extension loads, with
  # or without the word that nobody watches, and so it ends when sent over
  # to such a session later. A word that names no absolute folder that
  # stands lets it begin nowhere, the word may name its folder by a link
  # and a record may not, and nothing pi starts inherits the word. The test
  # starts pi itself.
  pi-windowed-begins-only-where-named =
    pkgs.runCommandLocal "pi-windowed-begins-only-where-named" { }
      ''
        HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
          ${starts}/pi-windowed-begins-only-where-named.mjs \
          ${windowedPi}/lib/node_modules/pi-monorepo
        touch $out
      '';

  # A windowed pi started with a gate named waits at it for its launcher's
  # go: held, it loads the module of an extension of a keyed package named
  # outright, calls no factory, loads nothing of a package that isn't
  # keyed, opens no session and writes nothing in its home; told to go, it
  # begins in the folder the go names with the go's words, the module not
  # loaded again, and holds the go's word that it may begin nowhere else,
  # under the launcher's own where both are said. A gate closed with no
  # line, or one that said anything but a whole go, ends it with 70 and
  # one line, a go to a folder that doesn't stand or is named through a
  # link with 65, and a go that says only how to end with that code and
  # no word; a name that is no
  # pipe pi holds, a socket and a file among them, ends it before it
  # loads a module, and nothing pi loads or starts sees the name, nor a
  # module loaded ahead the launcher's other words. The test starts pi
  # itself, the gate a pipe by a name, as a launcher's shell makes one.
  pi-windowed-starts-at-a-go = pkgs.runCommandLocal "pi-windowed-starts-at-a-go" { } ''
    HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
      ${starts}/pi-windowed-starts-at-a-go.mjs \
      ${windowedPi}/lib/node_modules/pi-monorepo
    touch $out
  '';

  # A windowed pi reads light what its log's kept view leaves out, every
  # reader seeing what a whole read sees: a move to a left-out entry holds
  # its context whole, a later compaction lets go of what it leaves out
  # where pi knows the entry's place, a rewrite holds all whole first, and a
  # log pi migrates or with an unfinished last line is read whole.
  pi-windowed-reads-left-out-entries-light =
    pkgs.runCommandLocal "pi-windowed-reads-left-out-entries-light" { }
      ''
        HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
          ${./pi-windowed-reads-left-out-entries-light.mjs} \
          ${windowedPi}/lib/node_modules/pi-monorepo
        touch $out
      '';

  # Each windowed patch's form for pi 1.10 says at its top what the patch
  # for core's own pi says, and adds and removes the same text in the same
  # files, and every patch has both forms, each applied by its build. The
  # tests run on both builds see a form left behind only where one asserts
  # what changed; this sees a comment, a message or a guard no test
  # reaches, in a second and with no pi built. Its second step plants each
  # such difference in a copy and has the first fail on it.
  pi-windowed-forms-make-the-same-change =
    pkgs.runCommandLocal "pi-windowed-forms-make-the-same-change" { }
      ''
        ${lib.getExe pkgs.bash} ${./pi-windowed-forms-make-the-same-change.sh} \
          ${forms} ${forms}/on-1-10 ${toString (map baseNameOf windowedPiOn110.patches)}
        ${lib.getExe pkgs.bash} ${./pi-windowed-forms-make-the-same-change-tells.sh} \
          ${./pi-windowed-forms-make-the-same-change.sh} ${forms} ${forms}/on-1-10
        touch $out
      '';

  # A windowed pi evaluates each module a keyed package's extensions reach
  # once for the package, as a host's does, and a reload reads every file
  # afresh: the host's loader patches, which the windowed build takes as
  # they stand, hold over the windowed patches too. The host's own two
  # tests of them, run on the windowed build, with the helper they import
  # beside them.
  pi-windowed-shares-keyed-modules =
    let
      tests = lib.fileset.toSource {
        root = ../tests;
        fileset = lib.fileset.unions [
          ../tests/hosted-keyed-packages.mjs
          ../tests/pi-hosted-keyed-late-imports.mjs
          ../tests/pi-hosted-shares-keyed-modules.mjs
        ];
      };
    in
    pkgs.runCommandLocal "pi-windowed-shares-keyed-modules" { } ''
      HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
        ${tests}/pi-hosted-shares-keyed-modules.mjs ${windowedPi}/lib/node_modules/pi-monorepo
      HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
        ${tests}/pi-hosted-keyed-late-imports.mjs ${windowedPi}/lib/node_modules/pi-monorepo
      touch $out
    '';

  # A windowed pi takes a provider's handoff to another model after output
  # began as a host's does: the host's patch, which the windowed build
  # takes as it stands, holds over the windowed patches too. The host's
  # own test of it, run on the windowed build.
  pi-windowed-takes-a-mid-output-handoff =
    let
      tests = lib.fileset.toSource {
        root = ../tests;
        fileset = lib.fileset.unions [
          ../tests/mid-output-handoff-streams.mjs
          ../tests/pi-hosted-takes-a-mid-output-handoff.mjs
        ];
      };
    in
    pkgs.runCommandLocal "pi-windowed-takes-a-mid-output-handoff" { } ''
      HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
        ${tests}/pi-hosted-takes-a-mid-output-handoff.mjs \
        ${windowedPi}/lib/node_modules/pi-monorepo
      touch $out
    '';
}
// onLinux {
  # The windowed patches as on-1-10 keeps them apply to pi 1.10.0
  # exactly, and do there what they do on core's own pi: the five tests
  # of them, the same files, run on that build. A repository built
  # on core whose pi is 1.10 takes the patches from that folder by name,
  # and no check of core's own pi would say they had stopped applying
  # there. On Linux alone, since pi 1.10.0 was never built on a Mac and
  # what the patches change is the same script on both.
  pi-windowed-patches-hold-on-pi-1-10 =
    pkgs.runCommandLocal "pi-windowed-patches-hold-on-pi-1-10" { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        for test in ${starts}/pi-windowed-forks-nothing-unattended.mjs \
          ${starts}/pi-windowed-begins-only-where-named.mjs \
          ${./pi-windowed-reads-left-out-entries-light.mjs} \
          ${./pi-windowed-lets-go-of-its-first-session.mjs} \
          ${./pi-windowed-stale-context-holds-no-session.mjs}; do
          HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
            $test ${windowedPiOn110}/lib/node_modules/pi-monorepo
        done
        touch $out
      '';

  # A windowed pi switched to another session in its own process, as a
  # rollover with work still running switches it, lets go of the session
  # it started on: a collection after the switch finds the first log's
  # manager gone. The test starts pi interactively on a pty python makes,
  # since only that mode keeps pi's main reachable while it waits. On
  # Linux alone, as a build sandbox there gives a pty and what the patch
  # changes is the same script on a Mac.
  pi-windowed-lets-go-of-its-first-session =
    pkgs.runCommandLocal "pi-windowed-lets-go-of-its-first-session"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
          ${./pi-windowed-lets-go-of-its-first-session.mjs} \
          ${windowedPi}/lib/node_modules/pi-monorepo
        touch $out
      '';

  # A windowed pi lets go of a session it switched away from in its own
  # process though work still running keeps that session's extension
  # context, API and bus, as a background command keeps its call's: a
  # collection after the switch finds the left log's manager gone, and the
  # kept context still throws when read. On a pty and on Linux alone, as
  # the test of the first session is.
  pi-windowed-stale-context-holds-no-session =
    pkgs.runCommandLocal "pi-windowed-stale-context-holds-no-session"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        HOME=$TMPDIR ${lib.getExe pkgs.nodejs} --no-warnings \
          ${./pi-windowed-stale-context-holds-no-session.mjs} \
          ${windowedPi}/lib/node_modules/pi-monorepo
        touch $out
      '';

  # A session's pi takes what the harness's build made ahead for its
  # loader: started on a copy of it dated long ago, it loads every
  # extension and writes nothing there. The harness's build holds this of
  # plain pi alone, and the loader a session runs is the host's patched
  # one, so a patch that came to keep what it turns under another name
  # would have every start turn the whole harness again, unsaid.
  pi-windowed-takes-what-was-made-ahead =
    pkgs.runCommandLocal "pi-windowed-takes-what-was-made-ahead" { }
      ''
        ${lib.getExe pkgs.bash} ${./pi-windowed-takes-what-was-made-ahead.sh} \
          ${sessionPi}/bin/pi ${harness}
        touch $out
      '';

  # A session's pi reads the harness's extensions as its build built
  # them, a few files in place of thousands, and has them register what
  # their source registers. The harness's build holds this of plain pi
  # alone, whose loader runs each extension's modules apart; a session's
  # runs a keyed package's modules once for all of its extensions, in its
  # own order and over its own cache, so a built file it ran other than
  # the source would lose a session a tool or a handler on every machine
  # while every other check passed. The `.sh` of its name here holds it
  # by the harness's own script, given the session's pi, once it has held
  # that this pi's loads of the harness go the keyed way.
  pi-windowed-loads-the-built-harness-as-its-source =
    pkgs.runCommandLocal "pi-windowed-loads-the-built-harness-as-its-source" { }
      ''
        ${lib.getExe pkgs.bash} ${./pi-windowed-loads-the-built-harness-as-its-source.sh} \
          ${lib.getExe pkgs.jq} ${sessionPi}/lib/node_modules/pi-monorepo ${harness} \
          ${harness.sourceManifest} ${lib.getExe harness.nodejs} \
          ${../harness-whole/registered.mjs} ${../harness-whole/built-registers-as-source.sh}
        touch $out
      '';
}
