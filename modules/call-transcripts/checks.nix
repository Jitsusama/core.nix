# The checks of call-transcripts' shell half, which checks.nix gathers with
# every other folder's; its opening comment says what each kind of check
# proves. The program itself is dictation's, checked with it; its people
# source, transcripts-people, is this folder's crate.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  shellFolderLint,
  ...
}:
# The transcripts serve the Linux desktop's shell, and build only on Linux.
onLinux {
  # transcripts-people's tests run as it builds: each call with someone is
  # said as the thing they met at, named by the meeting, by who Tuple said
  # was on it, by their address or by when it began; its note says when
  # and how long, or that it's being written down; its acts open its
  # transcript or folder and copy a path; and its drawer sets its summary
  # or its opening from markdown, nothing it said read as markup. An
  # address is answered at once, in any case, and again as a call with it
  # changes or goes, over a stand-in of call-transcripts' socket.
  transcripts-people-says-each-call = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in transcripts-people, its tests included.
  transcripts-people-passes-clippy = passesClippy "transcripts-people-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # Only a machine whose hardware names a device for the summarizer sums
  # calls up, on that device; any other graphical machine is given no
  # summarizer, so never fetches its 6 GB model.
  calls-are-summed-up-only-where-the-model-runs =
    let
      service = machine: (account machine).systemd.user.services.call-transcripts.Service;
      xps = bareNixos [
        self.nixosModules.graphical
        self.nixosModules.dell-xps-14-da14260
      ];
      # Home Manager keeps ExecStart as a list of its lines.
      sums = machine: lib.hasInfix "call-summarizer" (toString (service machine).ExecStart);
    in
    holds "calls-are-summed-up-only-where-the-model-runs"
      "call-transcripts is given a summarizer on a machine whose hardware names no device for it, or none on the XPS 14."
      (sums xps && lib.elem "SUMMARIZER_DEVICE=GPU" (service xps).Environment && !sums graphical);

  # The summarizer the XPS 14's service is given is barred.nix's own, the
  # model's command inside it: the VM test of a call shows what that
  # program does around a stand-in, and this that the service runs the
  # model through it. Read as the program's name in the store, which is
  # made of its every word, so nothing of the model is fetched. That
  # model is Gemma 4 E4B and the service is given no second program:
  # the 26B it was first given died every time it loaded there
  # (nixos.nix), so nothing may name it to the XPS 14 by default.
  # Where a machine names a larger model and a smaller beside it, the
  # smaller's program follows the larger's, as the daemon takes the
  # two, and is barred-smaller.nix's around that model's command, which
  # the VM test of calls summed up runs around a stand-in; it ends
  # where it's named no cache folder, and a load lets go of whatever
  # else its folder holds, so the service must name each model its own.
  the-model-is-run-held-to-its-bar =
    let
      xps = [
        self.nixosModules.graphical
        self.nixosModules.dell-xps-14-da14260
      ];
      larger = pkgs.callPackage ./summarizer.nix { };
      smallerModel = pkgs.callPackage ./summarizer-smaller.nix { };
      both = {
        jitsusama.call-transcripts.summarizerModel = larger;
        jitsusama.call-transcripts.summarizerSmallerModel = smallerModel;
      };
      serviceOf = modules: (account (bareNixos modules)).systemd.user.services.call-transcripts.Service;
      service = serviceOf xps;
      given = modules: toString (serviceOf modules).ExecStart;
      # The room root makes is sized by the model its unit names, so
      # that one follows the model the account's service asks.
      room =
        modules: (bareNixos modules).config.systemd.services."summarizer-room@".serviceConfig.ExecStart;
      asks = model: "${pkgs.callPackage ../dictation/package.nix { }}/bin/call-transcripts ask ${model}";
      barred = model: pkgs.callPackage ./barred.nix { } (asks model);
      smaller = pkgs.callPackage ./barred-smaller.nix { } (asks smallerModel);
      has = words: lib.hasInfix (builtins.unsafeDiscardStringContext words);
    in
    holds "the-model-is-run-held-to-its-bar"
      "The XPS 14's call-transcripts isn't given barred.nix's program around Gemma 4 E4B's command and no other, or a machine that names a larger model and a smaller isn't given the larger's and then barred-smaller.nix's around the smaller's, or the service doesn't name each a cache folder of its own, or the room the machine makes isn't sized by the model the service asks first."
      (
        has "${barred smallerModel} %h/" (given xps)
        && has "${barred larger} ${smaller} %h/" (given (xps ++ [ both ]))
        && has " room ${smallerModel} " (room xps)
        && has " room ${larger} " (room (xps ++ [ both ]))
        && lib.elem "SUMMARIZER_CACHE=%C/call-transcripts/gemma" service.Environment
        && lib.elem "SUMMARIZER_SMALLER_CACHE=%C/call-transcripts/gemma-smaller" service.Environment
      );

  # How the shell says each call written down, when it was and for how
  # long, its drawer's words set from the markdown they're written in, and
  # which calls are with someone or of a meeting (tests/transcripts.qml,
  # over Transcripts.js and the When.js it reads).
  the-desktop-reads-the-transcripts =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-desktop-reads-the-transcripts" { } ''
      cp ${./tests/transcripts.qml} transcripts.qml
      cp ${./Transcripts.js} Transcripts.js
      cp ${../quickshell/When.js} When.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml transcripts.qml
      touch $out
    '';
}
