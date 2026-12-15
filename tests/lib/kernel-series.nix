# The kernel a VM check runs on where what it proves is one kernel's
# answers: the series modules/kernel's kernel is of, as nixpkgs builds
# it. That kernel itself is built for one CPU with another scheduler, and
# is too dear to build for a check. When it moves series this moves with
# it. Gives `series`, which a check holds the kernel it runs on to, and
# `kernelPackages`, which its machine boots.
pkgs:
let
  inherit (pkgs) lib;
  # Reading the built kernel's version builds nothing. A model with a
  # kernel of its own (hardware/apple-*) may run another series, which
  # nothing here asks.
  built = lib.versions.majorMinor machines.version;
  machines = import ../../modules/kernel/package.nix pkgs {
    cpu = null;
    profile = null;
  };
  # While that kernel is built ahead of nixpkgs's packages, by
  # package.nix's `stable` set to a series nixpkgs has no package of,
  # the series the checks stand on instead, named by hand under the
  # built series it stands in for, with the day it was named. An entry
  # is read only for its own built series, and only while nixpkgs has no
  # package of it, so it may stay: the checks move on by themselves with
  # the input update that brings the package, go back if that update
  # is taken back, and ask again at the next series built ahead.
  behind = { };
  packages = of: "linuxPackages_${lib.replaceStrings [ "." ] [ "_" ] of}";
  # Whether nixpkgs has a package of the series: a series it removed
  # may be left as a name that only throws, which is none.
  packaged = builtins.tryEval (pkgs.${packages built} or null);
  # The series the checks' kernel is of: the built one wherever nixpkgs
  # packages it.
  series =
    if packaged.success && packaged.value != null then
      built
    else
      behind.${built} or (throw ''
        modules/kernel builds ${built}, and nixpkgs has no ${packages built} for the checks of
        what the kernel answers an ask for idle cache to run on: name the series they stand on
        meanwhile under "${built}" in `behind` in tests/lib/kernel-series.nix
      '');
in
{
  inherit series;
  kernelPackages = pkgs.${packages series};
}
