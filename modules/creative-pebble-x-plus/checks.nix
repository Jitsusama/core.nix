# The checks of creative-pebble-x-plus, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  pkgs,
  ...
}:
onLinux {
  # pebble-lights finds the speakers' control node only on firmware that
  # has the control collection, finds their sound card by its USB device,
  # reads a closed playback device as nothing playing, keeps the lighting on
  # while sound plays and for a while after unless the screen is locked,
  # frames its commands and reads the speakers' answers as they send them,
  # lets a hand on the speakers' own button win, and leaves speakers that
  # don't answer a second, then twice as long each time, five minutes at the
  # most, before it asks them again, with the lighting still going out on
  # time.
  pebble-lights-follow-the-sound =
    pkgs.runCommandCC "pebble-lights-follow-the-sound" { nativeBuildInputs = [ pkgs.rustc ]; }
      ''
        # Its tests sit beside it, where its `#[path]` looks for them.
        cp ${./lights.rs} lights.rs
        cp ${./lights_tests.rs} lights_tests.rs
        rustc --edition 2024 --test -D warnings -o tests lights.rs
        ./tests
        touch $out
      '';
}
