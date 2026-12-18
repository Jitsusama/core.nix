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
  # and a name or a folder the harness would refuse the whole file for is
  # refused at the build. With each module writing the file itself, a
  # second door was a machine that didn't build.
  pi-fence-doors-are-written-once =
    let
      machine =
        named:
        (bareNixos (
          [ self.nixosModules.pi-fence-doors ] ++ map (doors: { jitsusama.pi.fenceDoors = doors; }) named
        )).config;
      etc = named: (machine named).environment.etc;
      refused = named: lib.any (check: !check.assertion) (machine named).assertions;
      both = etc [
        { one = "/run/one-door"; }
        { two = "/run/two/door"; }
      ];
    in
    holds "pi-fence-doors-are-written-once"
      (
        "two modules' doors aren't written as the one copied file the harness reads, a machine "
        + "with no door has the file, or a name or folder the harness refuses is built."
      )
      (
        !(etc [ ] ? "pi-sandbox/fence-doors.json")
        &&
          builtins.fromJSON both."pi-sandbox/fence-doors.json".text == {
            doors = {
              one = "/run/one-door";
              two = "/run/two/door";
            };
          }
        && both."pi-sandbox/fence-doors.json".mode == "0644"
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
}
