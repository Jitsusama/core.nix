# The hypha backup, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), so the source is
# cut from the folder holding both.
{
  lib,
  stdenv,
  rustPlatform,
  makeWrapper,
  pkg-config,
  sqlite,
  coreutils,
  git,
  gitleaks,
  openssh,
  age,
  age-plugin-fido2-hmac,
  age-plugin-se,
  age-plugin-tpm,
}:
let
  # The plugins that open a chain with an identity this machine holds: the
  # TPM on Linux, the Secure Enclave on a Mac, a YubiKey on either. Sealing
  # needs none of them, since age reads the TPM's age1tag1 recipients itself.
  plugins = [
    age-plugin-fido2-hmac
  ]
  ++ lib.optional stdenv.hostPlatform.isLinux age-plugin-tpm
  ++ lib.optional stdenv.hostPlatform.isDarwin age-plugin-se;
  inherit ((lib.importTOML ./Cargo.toml).package) name version;
in
rustPlatform.buildRustPackage rec {
  pname = name;
  inherit version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # The secret scan's rules, which the program carries in itself.
      ./gitleaks.toml
      # A dump and a chain the Python backup before it made, which the tests
      # hold this one to reading.
      ./tests
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/quest-backup";
  cargoLock.lockFile = ./Cargo.lock;
  # nixpkgs' cargo hook links rusqlite against the system's SQLite, found
  # through pkg-config, rather than the copy its bundled feature builds.
  nativeBuildInputs = [
    makeWrapper
    pkg-config
  ];
  buildInputs = [ sqlite ];
  # The tests run the tools the program does, and ssh-keygen to make a key
  # git could sign with.
  nativeCheckInputs = [
    git
    gitleaks
    openssh
    age
  ];
  postInstall = ''
    wrapProgram $out/bin/quest-backup \
      --prefix PATH : ${
        lib.makeBinPath (
          [
            git
            gitleaks
            age
            coreutils
          ]
          ++ plugins
        )
      }
  '';
  meta = {
    description = "Backs up the hyphae's records as a chain of age-encrypted git bundles";
    license = lib.licenses.mit;
    mainProgram = "quest-backup";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
