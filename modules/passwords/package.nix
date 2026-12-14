# The passwords daemon and command, built from this directory. Its tests
# run as it builds once it's handed the launcher's vocabulary, `words`,
# which its rows are said in and its tests read whole rather than keep a
# copy of; a machine's own build, handed none, runs none, as
# passwords-holds-no-secret runs them.
{
  git,
  lib,
  openssh,
  rustPlatform,
  words ? null,
}:
rustPlatform.buildRustPackage {
  pname = "passwords";
  version = "0.1.0";
  # The crates it names by path come beside it, secret-asks with the
  # serving side it answers errors in, and terminal-kit with the shape its
  # command line takes, and it builds from its own folder within.
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # The shell's cases beside them are checks.nix's, run in Qt's
      # engine; left out by kind, a change to one doesn't rebuild the
      # daemon, and moving one doesn't stop it evaluating. The zsh case,
      # checks.nix's too, stays in, as it was before they came.
      (lib.fileset.fileFilter (file: !file.hasExt "qml") ./tests)
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../ready-rows/Cargo.toml
      ../ready-rows/src
      ../secret-asks/Cargo.toml
      ../secret-asks/src
      # How a case fills a pipe and reads it without waiting, which
      # this daemon's cases of a standard error that takes no more
      # share with the engine's.
      ../secret-asks/tests/pipes
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "source/passwords";
  cargoLock.lockFile = ./Cargo.lock;
  doCheck = words != null;
  # Only the build that runs the tests lets kitty's socket be held alone
  # on a kernel before 6.5, as the builders' may be (Cargo.toml says why);
  # a machine's own build, handed no words, refuses to type there.
  buildFeatures = lib.optional (words != null) "tests-on-kernels-without-pidfds";
  # The asks' tests make git trees to ask from, and hand the daemon the
  # store's git by its whole path, as a machine hands it.
  nativeCheckInputs = [ git ];
  # `passwords keys` lists 1Password's SSH agent's keys with these, named
  # as it's built so it never runs whichever an account's PATH finds first.
  env = {
    PASSWORDS_SSH_ADD = lib.getExe' openssh "ssh-add";
    PASSWORDS_SSH_KEYGEN = lib.getExe' openssh "ssh-keygen";
  }
  // lib.optionalAttrs (words != null) { LAUNCHER_WORDS = "${words}"; };
  meta = {
    description = "Holds Joel's passwords ready for the shell and the command line, from each password manager";
    license = lib.licenses.mit;
    mainProgram = "passwords";
    platforms = lib.platforms.linux;
  };
}
