# The check of the doors a machine lays into pi's agent fence, which
# checks.nix gathers with every other folder's; its opening comment says
# what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  self,
  ...
}:
{
  # Two modules that each name a door are written as one file the harness
  # takes, a copy only root writes, a machine that names none has no file,
  # a name or a folder of a shape the harness would refuse the whole file
  # for is refused at the build, and so is a second writer of the file.
  # With each module writing the file itself, a second door was a machine
  # that didn't build.
  pi-fence-doors-are-written-once =
    let
      machineOf = modules: (bareNixos ([ self.nixosModules.pi-fence-doors ] ++ modules)).config;
      machine = named: machineOf (map (doors: { jitsusama.pi.fenceDoors = doors; }) named);
      etc = named: (machine named).environment.etc;
      # The file where something else writes it too, as text of its own.
      twice =
        (machineOf [
          { jitsusama.pi.fenceDoors.one = "/run/one-door"; }
          { environment.etc."pi-sandbox/fence-doors.json".text = builtins.toJSON { doors = { }; }; }
        ]).environment.etc."pi-sandbox/fence-doors.json";
      refused = named: lib.any (check: !check.assertion) (machine named).assertions;
      both = etc [
        { one = "/run/one-door"; }
        { two = "/run/two/door"; }
      ];
    in
    holds "pi-fence-doors-are-written-once"
      (
        "two modules' doors aren't written as the one copied file the harness reads, a machine "
        + "with no door has the file, a name or folder of a shape the harness refuses is built, "
        + "or a second writer of the file is."
      )
      (
        !(etc [ ] ? "pi-sandbox/fence-doors.json")
        &&
          builtins.fromJSON both."pi-sandbox/fence-doors.json".source.text == {
            doors = {
              one = "/run/one-door";
              two = "/run/two/door";
            };
          }
        && both."pi-sandbox/fence-doors.json".mode == "0644"
        && !(builtins.tryEval twice.source.outPath).success
        && !refused [ { one = "/run/one-door"; } ]
        && lib.all (doors: refused [ doors ]) [
          { "a/b" = "/run/one-door"; }
          { ".hidden" = "/run/one-door"; }
          { one = "/var/run/one-door"; }
          { one = "/run/user/1000/one-door"; }
          { one = "/run/one-door/"; }
          { one = "/run/../etc"; }
          { one = "/run/a,b"; }
          { one = "/run"; }
        ]
      );

  # The runtime folder's names each module lets through are written as
  # one copied file the harness takes, once each and in one order, a
  # machine that names none has no file, a name of a shape the harness
  # would refuse the whole file for is refused at the build, and net's
  # module names its socket alone. With the file laid by hand, a name
  # could come ahead of the daemon that judges its callers.
  pi-fence-through-is-written-once =
    let
      machineOf = modules: (bareNixos ([ self.nixosModules.pi-fence-doors ] ++ modules)).config;
      machine = named: machineOf (map (through: { jitsusama.pi.fenceThrough = through; }) named);
      file = config: config.environment.etc."pi-sandbox/fence-through.json";
      refused = named: lib.any (check: !check.assertion) (machine named).assertions;
      both = file (machine [
        [ "two/sock" ]
        [
          "one.sock"
          "two/sock"
        ]
      ]);
      net = file (machineOf [ self.nixosModules.net ]);
    in
    holds "pi-fence-through-is-written-once"
      (
        "two modules' names aren't written once each as the one copied file the harness reads, "
        + "a machine with none has the file, a name of a shape the harness refuses is built, "
        + "or net's module doesn't name its socket alone."
      )
      (
        !((machine [ ]).environment.etc ? "pi-sandbox/fence-through.json")
        &&
          builtins.fromJSON both.source.text == {
            through = [
              "one.sock"
              "two/sock"
            ];
          }
        && both.mode == "0644"
        &&
          builtins.fromJSON net.source.text == {
            through = [ "daemons/net.sock" ];
          }
        && !refused [ [ "daemons/net.sock" ] ]
        && lib.all (name: refused [ [ name ] ]) [
          ""
          "/daemons/net.sock"
          "daemons//net.sock"
          "daemons/../net.sock"
          ".hidden"
          "daemons/"
          "a,b/c d"
        ]
      );
}
