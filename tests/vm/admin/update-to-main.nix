# A machine updates itself to its repository's main when one of its askers
# asks, from a real NixOS switch, and nothing else moves it
# (modules/update-to-main). The repository is a bare one on the machine,
# whose flake gives one of the machine's specialisations as its system, so a
# commit chooses which system main is. machine trusts main by its signature;
# hosted trusts what its repository names, reading its objects from
# someone's checkout and asking for a token as someone, the flake in a
# folder of the repository, and builds only light pieces itself, having no
# builders; following's flake has an input, core, that follows its own
# signed main, whose file names the system; booting boots through a boot
# loader, main may give it another kernel, and its boot check fails while
# a test says so. The tests are update-to-main-vm-test.py, which
# pytest runs inside the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  # The key the tests sign main with, made for them and trusted nowhere
  # else, kept as its base64 alone (update-to-main-signer.base64) and made
  # whole here as ssh-keygen wrote it (tests/stand-ins/armoured.nix says why).
  signerKey = pkgs.writeText "update-to-main-signer" (
    import ../../stand-ins/armoured.nix "OPENSSH PRIVATE KEY" (
      builtins.readFile ./update-to-main-signer.base64
    )
  );
  signer = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAID4JfIRFzk0AAx0rVEpD5mF9Vt+mlZd6CtKZowiuoF4C";
  values = pkgs.writeText "update-to-main-values.json" (
    builtins.toJSON {
      key = signerKey;
    }
  );
  # booting's boot check, which fails while /run/boot-check-fails is there,
  # so a test can leave a system unchecked.
  bootCheck = pkgs.writeShellScript "boot-check" ''
    [ ! -e /run/boot-check-fails ]
  '';
  # Says in its home who asked for the token, and their groups, and gives
  # none while /etc/no-token is there.
  token = pkgs.writeShellScript "token" ''
    if [ -e /etc/no-token ]; then echo "no login" >&2; exit 3; fi
    echo "$(${pkgs.coreutils}/bin/id -un) $(${pkgs.coreutils}/bin/id -Gn)" > "$HOME/token-asker"
    echo a-token
  '';
  # What both machines are: whole only while not marked broken, which one
  # of the specialisations does, and building main's system in the sandbox.
  machine = extra: {
    imports = [
      self.nixosModules.update-to-main
      extra
    ];

    jitsusama.update-to-main = {
      output = "system";
      askers = [ "someone" ];
      health = [
        [
          "${pkgs.coreutils}/bin/test"
          "!"
          "-e"
          "/etc/unhealthy"
        ]
      ];
      healthWithin = 5;
    };

    nix.settings = {
      experimental-features = [
        "nix-command"
        "flakes"
      ];
      # Nothing is fetched: the systems are on the machine already.
      substituters = pkgs.lib.mkForce [ ];
      # main's system is a link made in the sandbox, as a real system is
      # built, by a busybox needing nothing else there.
      extra-sandbox-paths = [ "/bin/busybox=${pkgs.pkgsStatic.busybox}/bin/busybox" ];
    };

    users.users.someone.isNormalUser = true;
    users.users.other.isNormalUser = true;
    # The tests' own commands need git. It's on the system's path then, so
    # Nix would find it there; a machine with none is the unit tests'.
    environment.systemPackages = [ pkgs.git ];

    # A test machine's disk was never made to boot from, so GRUB can't be
    # installed on it; a switch with no boot loader still switches.
    boot.loader.grub.enable = false;
    # The systems main may be: one that adds a file, and one that marks the
    # machine unwhole.
    specialisation.switched.configuration.environment.etc.switched.text = "switched\n";
    specialisation.unhealthy.configuration.environment.etc.unhealthy.text = "unhealthy\n";
    # One a switch by hand goes to, whose update-to-main on the system's
    # path is a copy of the first's at another path, as a newer one would be.
    specialisation.moved.configuration.environment.systemPackages = [
      (pkgs.lib.hiPrio (
        pkgs.runCommand "update-to-main-moved" { } ''
          mkdir -p $out/bin
          cp ${pkgs.callPackage ../../../modules/update-to-main/package.nix { }}/bin/update-to-main $out/bin/
        ''
      ))
    ];
  };
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "update-to-main";

  nodes.machine = machine {
    jitsusama.update-to-main = {
      repository = "file:///srv/machines.git";
      signers.ssh = [ ''tester namespaces="git" ${signer}'' ];
    };
  };

  nodes.hosted = machine {
    jitsusama.update-to-main = {
      repository = "file:///srv/machines.git";
      hosted = {
        user = "someone";
        checkout = "/home/someone/machines";
        directory = "machine";
        token = [ "${token}" ];
      };
      elsewhere = true;
    };
  };

  nodes.following = machine {
    jitsusama.update-to-main = {
      repository = "file:///srv/machines.git";
      signers.ssh = [ ''tester namespaces="git" ${signer}'' ];
      follows.core = {
        repository = "file:///srv/core.git";
        signers.ssh = [ ''tester namespaces="git" ${signer}'' ];
      };
    };
  };

  # Boots from its own disk through its boot loader, so what a switch left
  # for the next boot is what it boots. main may be a system with another
  # kernel, whose service the first one runs is changed.
  nodes.booting = {
    imports = [
      (machine {
        jitsusama.update-to-main = {
          repository = "file:///srv/machines.git";
          signers.ssh = [ ''tester namespaces="git" ${signer}'' ];
          bootCheck = [ "${bootCheck}" ];
        };
      })
    ];
    virtualisation = {
      useBootLoader = true;
      useEFIBoot = true;
      diskSize = 4096;
    };
    boot.loader.systemd-boot.enable = true;
    boot.loader.efi.canTouchEfiVariables = true;
    # Its store is on its own disk rather than the host's, so the key the
    # tests sign main with is put there.
    system.extraDependencies = [ signerKey ];
    # Kept across the reboot, as a machine's is.
    environment.etc.machine-id.text = "1234567890abcdef1234567890abcdef\n";
    systemd.services.userland = {
      wantedBy = [ "multi-user.target" ];
      environment.SYSTEM = "first";
      serviceConfig.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
    };
    specialisation.kernel.configuration = {
      boot.kernelPackages = pkgs.linuxPackages_6_12;
      # Not /etc/kernel, which bootctl reads as kernel-install's folder: a
      # file there fails every boot loader install while this system runs.
      environment.etc.other-kernel.text = "kernel\n";
      systemd.services.userland.environment.SYSTEM = pkgs.lib.mkForce "kernel";
    };
  };

  tests = ./update-to-main-vm-test.py;
  inherit values;
}
