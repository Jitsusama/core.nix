# What Checks Share

The pieces more than one check is built from, so a check's own files say
only what it checks. Most are for VM tests, and those are proven by checks
of their own in `checks.nix`, against stand-ins, without booting a machine.
The rest are proven by the checks that use them.

For VM tests:

| File                         | Holds                                                          |
| ---------------------------- | -------------------------------------------------------------- |
| `pytest-vm-test.nix`         | a VM test whose checks are pytest tests, as each test calls it |
| `vm_pytest.py`               | the plugin that runs those tests inside the NixOS test driver  |
| `vm_helpers.py`              | the helpers a test's script calls on its machines              |
| `vm-helpers.nix`             | both Python files, as a package the driver's Python takes      |
| `driver_names.pyi`           | what the driver gives a test's script, for type checkers only  |
| `qemu-after-its-sockets.nix` | the qemu tests run, which waits for the sockets it connects to |
| `qemu-after-its-sockets.sh`  | the wait itself, run before each qemu-system program           |
| `kernel-series.nix`          | nixpkgs's kernel of the series modules/kernel builds           |
| `*-test.py`                  | the tests of the files above, by the name of what they test    |

For other checks:

| File                         | Holds                                                             |
| ---------------------------- | ----------------------------------------------------------------- |
| `Beside.js`                  | a file a check wrote beside a QML test, read as text or JSON      |
| `Expect.js`                  | a QML test's cases, by `expect`, `same`, `fail` and `run`         |
| `expect-test.qml` and `.sh`  | each way Expect.run's cases can end, and what qml exits with      |
| `Frames.js`                  | a stand-in launcher's afterFrame, run as a test says a frame is   |
| `HeardWindows.js`            | a stand-in niri's windows, told as the windows daemon tells them  |
| `Watch.js`                   | a change a stand-in daemon tells the watch the shell holds on it  |
| `Memory.js`                  | a QML test's own anonymous memory, read from /proc               |
| `PlaceCase.qml`              | a QML test's root over a place, with a stand-in for the launcher  |
| `Until.qml`                  | a QML test's wait for what a daemon it runs has yet to do         |
| `Written.js`                 | a file a QML test writes whole before it goes on                  |
| `qml-in-time.sh`             | a QML test that times itself, judged by its fastest of five runs  |
| `qmllint-counted.{nix,sh}`   | qmllint, printing every message it counted                        |
| `shell-folder-lint.{nix,sh}` | qmllint over a check's laid-out shell, against Quickshell's types |
| `says-what-it-has-open.sh`   | a program opened on a file, asked what it has open                |
| `shell-says.sh`              | a check's wait for what the shell it started says, or says again  |
| `nested-niri.sh`             | a command run on a real niri, nested in a headless sway           |
| `page.nix`                   | the smallest PDF a viewer opens, for checks that open documents   |
| `as-stored.nix`              | the tree a check reads whole, as the copy its flake made of it    |
| `bare-nixos.nix`             | the least NixOS machine, as a module a check adds others to       |
| `bare-darwin.nix`            | the least nix-darwin machine, as a module a check adds others to  |
| `evaluates.nix`              | the check that a machine evaluates and no module warns            |
| `macos-tools.nix`            | a check run with macOS's own tools, not stdenv's GNU ones         |
| `macos-tools-test.sh`        | that check's own: tr, sed and find are macOS's; tac isn't there  |

Those three are also core's exports `core.lib.bareNixosModule`,
`core.lib.bareDarwinModule` and `core.lib.evaluates`, so a repository built
on core checks its own modules on the same machines. `checks.nix` here holds
the checks these exports have of their own: that a machine that warns fails
`evaluates` and one whose assertion fails does too, and that a module's own
defaults win over the bare machine's. It also holds, on a Mac alone, that
`macosTools` runs macOS's own tools (`a-mac-check-runs-macos-own-tools`).
The rest are proven by every machine core's checks evaluate.

What belongs here is shared by more than one check. A helper one check needs
stays in that check's own files.
