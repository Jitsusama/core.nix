# The checks of swayidle, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  graphical,
  holds,
  lib,
  pkgs,
  ...
}:
{
  # Before sleep the lock is drawn and then the screens go off, even when
  # the lock was late (lock-for-sleep-test.sh), and swayidle runs it before
  # every sleep. Only a niri driving a graphics card turns a screen off, and
  # a VM's niri runs nested, so this holds the order rather than the screen.
  the-screens-go-off-before-sleep =
    let
      beforeSleep = toString (account graphical).services.swayidle.events.before-sleep;
    in
    assert lib.assertMsg (lib.hasSuffix "/bin/lock-for-sleep" beforeSleep)
      "swayidle doesn't turn the screens off before sleep.";
    pkgs.runCommandLocal "the-screens-go-off-before-sleep" { } ''
      ${lib.getExe pkgs.bash} ${./lock-for-sleep-test.sh} ${./lock-for-sleep.sh} $PWD/stand-ins
      touch $out
    '';

  # lock-screen, lock-for-sleep and swayidle-away answer --help and refuse
  # a word they don't know, asking nothing of the shell, niri or swayidle
  # (asked-wrongly-test.sh), since lock-screen once took --help for its
  # reason and locked the screen.
  locking-asked-wrongly-does-nothing =
    pkgs.runCommandLocal "locking-asked-wrongly-does-nothing" { }
      ''
        ${lib.getExe pkgs.bash} ${./asked-wrongly-test.sh} ${./lock-screen.sh} ${./lock-for-sleep.sh} \
          ${./away.sh} $PWD/stand-ins
        touch $out
      '';

  # Once the machine has woken, the screens it went down without come back
  # on, to the lock after a suspend. Only logind can say a sleep ended, so
  # the desktop's VM test runs what comes before it and this holds what
  # comes after.
  the-screens-come-back-after-sleep =
    holds "the-screens-come-back-after-sleep"
      "swayidle doesn't turn the screens back on once the machine wakes."
      (
        lib.hasSuffix " msg action power-on-monitors" (
          toString (account graphical).services.swayidle.events.after-resume
        )
      );

  # logind hears the session is idle as the screens go off, which is all idle
  # sleep waits for. Only a niri driving a graphics card turns a screen off,
  # so this holds the two together, and idle-sleep's VM test what logind
  # does once it hears.
  the-session-goes-idle-as-the-screens-go-off =
    let
      swayidle = (account graphical).services.swayidle;
      service = (account graphical).systemd.user.services.swayidle-away.Service;
      # Home Manager keeps each Exec line as a list.
      away = lib.splitString " " (toString (service.ExecStart or ""));
      hint = lib.lists.findFirstIndex (arg: arg == "idlehint") null swayidle.extraArgs;
      idleAt = lib.elemAt swayidle.extraArgs (hint + 1);
    in
    holds "the-session-goes-idle-as-the-screens-go-off"
      "swayidle doesn't tell logind the session is idle as the screens go off."
      (hint != null && lib.length away == 4 && idleAt == lib.elemAt away 3);

  # A switch the follower asked for waits while someone is at the machine
  # (../update-to-main/nixos.nix), which this marks from any key or touch
  # until two minutes pass without one, and never from swayidle-away's start
  # or its end, which a switch brings while Joel is away: a swayidle ended
  # by SIGTERM touches the mark as it goes, so this one is ended by SIGHUP.
  # The desktop's VM test restarts one that has taken the mark down.
  someone-at-the-machine-is-marked =
    let
      service = (account graphical).systemd.user.services.swayidle-away.Service;
      away = lib.splitString " " (toString (service.ExecStart or ""));
      script = builtins.readFile ./away.sh;
    in
    holds "someone-at-the-machine-is-marked"
      "swayidle doesn't mark someone at the machine for a followed switch to wait on."
      (
        lib.length away == 4
        && lib.elemAt away 1 == "120"
        && lib.hasInfix "timeout 1 true resume \"touch '$here'\"" script
        && lib.hasInfix "timeout \"$mark\" \"rm -f '$here'\"" script
        && !(service ? ExecStartPre)
        && (service.KillSignal or null) == "SIGHUP"
      );

  # Everything that asks whether Joel is away reads the mark, and only
  # swayidle-away hears the keys that keep it. One that died while the mark was down saw no
  # key or touch from then on, so until the next one heard a key Joel read
  # as away at the machine, and for good where none started. So once it
  # has ended the mark is put up unless it ended cleanly, as a switch's
  # restart ends it (watcher-ended-test.sh), and another is started
  # however many have died: after systemd's five starts in ten seconds the
  # unit would stay failed, the mark up and the screen never locking. The
  # script is tried by itself below; this holds too that the unit runs it
  # on the mark once the watcher has ended, and that a watcher which
  # outlasts its stop is ended within ten seconds, which the script then
  # takes as one that died: never in none, which systemd reads as no
  # limit at all. And one that can never start, as with a display gone for
  # good, is started further apart, four times the first pause or more
  # by the fifth start, since systemd keeps its longest pause for the
  # start after its last step: two seconds apart for the life of the
  # session, each start put the mark up and wrote its lines to the
  # journal some forty thousand times a day, where ten apart is under
  # nine thousand. Never over ten seconds apart, though:
  # systemd keeps the longest pause for every later end in the session,
  # each second of it one more with no lock, and past ten a death at
  # night reads to rhythm as Joel awake more than one time in six.
  a-watcher-that-died-leaves-someone-marked =
    let
      unit = (account graphical).systemd.user.services.swayidle-away;
    in
    assert lib.assertMsg (
      (unit.Service.Restart or null) == "always"
      && (unit.Unit.StartLimitIntervalSec or null) == 0
      # With no limit on its starts, the pause between them is all that
      # keeps a watcher that dies as it starts from spinning, and from two
      # seconds up it keeps a sixth start out of systemd's ten seconds.
      # The longest pause below is four times it or more and ten seconds
      # at most, which leaves two the only whole number: a longer first
      # pause wants the ten argued again.
      && lib.isInt (unit.Service.RestartSec or null)
      && unit.Service.RestartSec >= 2
    ) "swayidle-away gives up once a few of its watchers have died, or starts them back to back.";
    assert lib.assertMsg (
      lib.isInt (unit.Service.RestartSteps or null)
      && unit.Service.RestartSteps >= 1
      && unit.Service.RestartSteps <= 4
      && lib.isInt (unit.Service.RestartMaxDelaySec or null)
      && unit.Service.RestartMaxDelaySec >= 4 * unit.Service.RestartSec
    ) "swayidle-away's longest pause is under four times its first, or comes after a fifth start.";
    assert lib.assertMsg (
      unit.Service.RestartMaxDelaySec <= 10
    ) "swayidle-away pauses over ten seconds, which each later end in the session leaves unlocked.";
    assert lib.assertMsg (
      lib.hasSuffix "-swayidle-away-ended %t/someone-at-the-machine" (
        toString (unit.Service.ExecStopPost or "")
      )
      && lib.isInt (unit.Service.TimeoutStopSec or null)
      && unit.Service.TimeoutStopSec >= 1
      && unit.Service.TimeoutStopSec <= 10
    ) "swayidle-away doesn't settle the mark once a watcher has ended, or lets one hold its stop.";
    pkgs.runCommandLocal "a-watcher-that-died-leaves-someone-marked" { } ''
      ${lib.getExe pkgs.bash} ${./watcher-ended-test.sh} ${./watcher-ended.sh} $PWD/stand-ins
      touch $out
    '';

  # A session ended has nobody, so the mark goes with it. swayidle-away
  # can't take it down as it ends, since a session being stopped still
  # reads as running while its units stop, and the mark is up for a
  # session that is over: from Joel's last key, or put up by a watcher
  # that died in the stop or couldn't reach a compositor gone. So a
  # unit of the session's own takes the mark down as the session stops,
  # once swayidle-away has, and a switch leaves that unit be: stopping it
  # would take the mark from under Joel's hands. The desktop's VM test
  # ends a session whose watcher is killed as it stops; this holds the
  # shape that makes the order, on both units: each stops with the
  # session, and the mark's after the watcher.
  the-mark-goes-with-the-session =
    let
      units = (account graphical).systemd.user.services;
      unit = units.mark-goes-with-the-session;
      stops = toString (unit.Service.ExecStop or "");
    in
    holds "the-mark-goes-with-the-session"
      "the mark that someone is at the machine outlives its session, or a switch takes it down."
      (
        lib.elem "graphical-session.target" (unit.Unit.PartOf or [ ])
        && lib.elem "graphical-session.target" (units.swayidle-away.Unit.PartOf or [ ])
        && lib.elem "graphical-session.target" (unit.Install.WantedBy or [ ])
        && lib.elem "swayidle-away.service" (unit.Unit.Before or [ ])
        && (unit.Unit.X-SwitchMethod or null) == "keep-old"
        && (unit.Service.Type or null) == "oneshot"
        && (unit.Service.RemainAfterExit or false)
        && lib.hasSuffix "/bin/rm -f %t/someone-at-the-machine" stops
      );

  # What happens as Joel steps away asks logind nothing, so no hold of
  # logind's lock against going idle stops the lock: the swayidle that hears
  # logind has no timeouts, and swayidle-away is given no logind event, which
  # is all that makes a swayidle ask logind. mycelium's hold stopped the lock
  # while Joel was away for as long as it held work (2026-11-10). The
  # desktop's VM test locks with such a hold up and keeps it off for Keep
  # Awake; this holds the shape that makes it so on every machine.
  stepping-away-asks-logind-nothing =
    let
      # What it runs swayidle with, after its comments and arguments.
      away = lib.last (lib.splitString "exec swayidle" (builtins.readFile ./away.sh));
      events = [
        "before-sleep"
        "after-resume"
        "lock "
        "unlock"
        "idlehint"
      ];
    in
    holds "stepping-away-asks-logind-nothing"
      "something that locks as Joel steps away waits on logind's idle holds."
      (
        (account graphical).services.swayidle.timeouts == [ ]
        && lib.all (event: !lib.hasInfix event away) events
        && lib.hasInfix "screen-kept || lock-screen" away
        && lib.hasInfix "screen-kept || niri msg action power-off-monitors" away
      );

  # The screens go off through the machine's own niri, the one with core's
  # patches, so the account doesn't carry a second one just to ask.
  one-niri =
    let
      niri = lib.getExe graphical.config.programs.niri.package;
      swayidle = (account graphical).services.swayidle;
      commands =
        map (timeout: timeout.command) swayidle.timeouts
        ++ lib.filter lib.isString (lib.attrValues swayidle.events);
    in
    holds "one-niri" "swayidle calls a niri other than the machine's." (
      lib.any (lib.hasInfix "/bin/niri ") commands
      && lib.all (command: !lib.hasInfix "/bin/niri " command || lib.hasPrefix niri command) commands
    );
}
