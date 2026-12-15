# net, built from this directory, its tests run as it builds. Its command
# line takes the shape every command's does (../terminal-kit), and its
# daemon serves as every daemon does (../daemon-serve) and reads who asked
# each of Home's acts as the ostioles read who asked a show (../who-asked),
# and its tests time
# their steps by the test pace (../test-pace), so the source is cut from
# the modules folder holding them all, and built from this one. The test
# pace is taken as its library alone, not its own tests, since net's tests
# run as it builds: a change to how the pace times a step makes a new net,
# which a machine builds again and restarts at its next switch, but a
# change to the pace's own tests doesn't.
#
# With `house`, the source holds the made-up house the network page is
# tried on (site/tests/net.json), for the one test that holds it to what
# net serves, which the-network-pages-house-is-one-net-serves (checks.nix)
# runs in the package's place. Without, it holds no house and that test is
# left unrun: a change to the page's house alone then makes no new net,
# which a machine would build again and restart at its next switch.
{
  lib,
  rustPlatform,
  house ? false,
}:
rustPlatform.buildRustPackage rec {
  pname = "net";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions (
      [
        ./Cargo.toml
        ./Cargo.lock
        ./src
        # The record every view's tests draw from, and what it's collected
        # from: a real modem's pages and eero's golden record.
        ./tests/network.json
        # The rates the page says, which net is held to saying alike.
        ./site/tests/rates.json
        # The app ids the house page takes and refuses, which net is held to
        # taking alike.
        ./home-site/tests/app-ids.json
        # The house page's made-up house, which net is held to telling alike.
        ./home-site/tests/house.json
        # The launcher's words Home's rows are said in, as its tests read
        # them.
        ./tests/words.json
        ./contract
        ../eero/home-network.json
        ../daemon-serve/Cargo.toml
        ../daemon-serve/src
        ../ready-rows/Cargo.toml
        ../ready-rows/src
        ../terminal-kit/Cargo.toml
        ../terminal-kit/src
        ../test-pace/Cargo.toml
        ../test-pace/src/lib.rs
        ../who-asked/Cargo.toml
        ../who-asked/src
      ]
      ++ lib.optionals house [ ./site/tests/net.json ]
    );
  };
  sourceRoot = "${src.name}/net";
  cargoLock.lockFile = ./Cargo.lock;
  # Home's commands, `net home`, answer by the name `home` too, so a
  # device in the house is reached by what it is rather than through the
  # network (src/home/).
  postInstall = ''
    ln -s net $out/bin/home
  '';
  meta = {
    description = "Reads the whole home network, every device and how they link";
    license = lib.licenses.mit;
    mainProgram = "net";
  };
}
