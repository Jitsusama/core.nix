"""Stand-ins run-subtests' tests run it against, and what they use of it.

The tool runs nix, nix-offload, git and a check's driver; each is a small
program here that notes what it was handed and answers as a test tells it,
through the environment, so a test can say what the tool was asked and how
it took the answer. The tool itself is the file RUN_SUBTESTS names, since
it's a program rather than a module; conftest.py loads it.
"""

import json
import os
import shutil
import sys
from typing import TYPE_CHECKING, Protocol, cast

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence
    from pathlib import Path

    import pytest

# The longest folder the tool lays a run under, as its LONGEST_RUNTIME_BASE says.
LONGEST = 40

# A script the driver runs top to bottom, as VM tests were written before
# pytest, which has no tests to pick.
SCRIPT = 'start_all()\nwith subtest("the bar shows"):\n    machine.succeed("true")\n'

# A check's script as a pytest-driven VM test's testScript writes it.
PYTEST_SCRIPT = 'import vm_pytest\nvm_pytest.run(globals(), "/nix/store/x-signing-vm-test.py")\n'

# A stand-in for nix: this machine's system, and the driver it "built".
NIX = """
import os, sys
if sys.argv[1] == "eval":
    print("x86_64-linux")
else:
    print(os.environ["STAND_IN_DRIVER"])
"""

# A stand-in for a check's driver: it notes the script it was handed, the
# options pytest would read, which go with the run's folder, the runtime
# folder it was given, whether it was handed that folder open, as the lock
# on it is held, and how it was run. Asked for a listing, it lists two
# tests as pytest's quiet listing does, past a warning and a byte no text
# reads, or as -v lists them when told; and it fails as told.
DRIVER = """
import json, os, sys
script = open(sys.argv[sys.argv.index("--test-script") + 1]).read()
def opened(path):
    try:
        lock = os.stat(path)
    except OSError:
        return False
    for fd in range(3, 64):
        try:
            found = os.fstat(fd)
        except OSError:
            continue
        if (found.st_dev, found.st_ino) == (lock.st_dev, lock.st_ino):
            return True
    return False
with open(os.environ["STAND_IN_RAN"], "w") as ran:
    json.dump({
        "script": script,
        "pytest": os.environ.get("PYTEST_ADDOPTS"),
        "unbuffered": os.environ.get("PYTHONUNBUFFERED"),
        "interactive": "--interactive" in sys.argv,
        "keeps": "--keep-machine-state" in sys.argv,
        "runtime": os.environ.get("XDG_RUNTIME_DIR"),
        "holds": opened(os.environ.get("XDG_RUNTIME_DIR", "")),
    }, ran)
if "--collect-only" in os.environ.get("PYTEST_ADDOPTS", ""):
    if os.environ.get("STAND_IN_LISTS_VERBOSE"):
        print("<Module signing-vm-test.py>")
        print("  <Function test_terminal>")
    else:
        print("vm_pytest.py:12: UserWarning: a warning before the names", flush=True)
        sys.stdout.buffer.write(b"a byte no text reads: \\xff\\n")
        sys.stdout.buffer.flush()
        print("signing-vm-test.py::test_terminal")
        print("signing-vm-test.py::test_refused[the password]")
    print()
    print("2 tests collected in 0.01s")
sys.exit(int(os.environ.get("STAND_IN_STATUS", "0")))
"""


# A stand-in for nix-offload: it notes what it was asked, puts a picture in
# the folder it was given unless told the run took none, and answers as told.
NIX_OFFLOAD = """
import json, os, sys
with open(os.environ["STAND_IN_ASKED"], "w") as asked:
    json.dump(sys.argv[1:], asked)
out = sys.argv[sys.argv.index("--out") + 1]
if os.environ.get("STAND_IN_OFFLOAD_SAYS"):
    print(os.environ["STAND_IN_OFFLOAD_SAYS"], file=sys.stderr)
if os.environ.get("STAND_IN_OFFLOAD_UNREADABLE"):
    sys.stderr.buffer.write(b"a byte no text reads: \\xff\\n")
    sys.stderr.buffer.flush()
if not os.environ.get("STAND_IN_NO_PICTURES"):
    open(os.path.join(out, "desktop.png"), "w").close()
if os.environ.get("STAND_IN_OFFLOAD_LISTS"):
    with open(os.path.join(out, "subtests"), "w") as listed:
        listed.write(os.environ["STAND_IN_OFFLOAD_LISTS"])
sys.exit(int(os.environ.get("STAND_IN_OFFLOAD_STATUS", "0")))
"""


# A stand-in for git: origin main's quarantine list is the one file
# STAND_IN_QUARANTINE names, and its folder, a file for each test, the one
# STAND_IN_QUARANTINE_FOLDER names; without them main has neither. It lists
# both only asked of the whole tree, as a run from a subfolder must ask, and
# each name ended by a NUL, as `ls-tree -z` ends it.
GIT = """
import os, sys
listed = os.environ.get("STAND_IN_QUARANTINE")
folder = os.environ.get("STAND_IN_QUARANTINE_FOLDER")
main = "refs/remotes/origin/main"
file = "tools/merge-net/quarantine.json"
kept = "tools/merge-net/quarantine/"
asked = sys.argv[3:]
if asked == ["ls-tree", "-z", "--name-only", "--full-tree", main, file, kept]:
    if listed:
        print(file, end="\\0")
    for name in sorted(os.listdir(folder)) if folder else []:
        print(kept + name, end="\\0")
    sys.exit(0)
if len(asked) != 2 or asked[0] != "show" or not asked[1].startswith(main + ":"):
    sys.exit(2)
path = asked[1].split(":", 1)[1]
if path == "tools/merge-net/quarantine.json" and listed:
    print(open(listed).read())
elif path.startswith(kept) and folder and os.path.exists(folder + "/" + path[len(kept):]):
    print(open(folder + "/" + path[len(kept):]).read())
else:
    sys.exit(128)
"""


class Tool(Protocol):
    """What the tests use of run-subtests."""

    def pytest_driven(self, script: str) -> bool:
        """Say whether the script hands its tests to pytest."""

    def selecting(self, words: Sequence[str]) -> str:
        """Give the pytest options that pick the tests the words name."""

    def main(self, argv: Sequence[str]) -> int:
        """List a check's subtests, or run those the words name."""

    def nix_string(self, text: str) -> str:
        """Write text as a Nix string."""

    # Where the tool reads the mounts, and the folder it lays runs under when
    # the cache folder can't hold them, each put in a test's own folder.
    MOUNTS: Path
    ELSEWHERE: Path

    @property
    def USAGE(self) -> int:  # noqa: N802 the module's constant, read through the protocol
        """What a run asked for wrongly is refused with."""

    @property
    def HELD(self) -> int:  # noqa: N802 the module's constant, read through the protocol
        """What a run whose kept machines another run holds ends with."""

    @property
    def NOWHERE(self) -> int:  # noqa: N802 the module's constant, read through the protocol
        """What a run with no folder on a disk to run in ends with."""

    @property
    def LATER(self) -> int:  # noqa: N802 the module's constant, read through the protocol
        """What a run that can't begin now, but may later, ends with."""


def program(path: Path, source: str) -> None:
    """Write a Python program at path, run by this Python wherever it's started."""
    path.write_text(f"#!{sys.executable}\n{source}")
    path.chmod(0o755)


class StandIn:
    """A check's driver and the nix that builds it, first on the path.

    The run is one outside a Nix build, though a build runs these tests: the
    person has a runtime folder, a cache folder on a disk with room, which
    `state` is in, and /var/tmp's stand-in, `elsewhere`, on that disk too.
    """

    def __init__(
        self, folder: Path, short: Path, tool: Tool, monkeypatch: pytest.MonkeyPatch
    ) -> None:
        """Lay the stand-ins out in folder, and put them first on the path.

        The short folder is short enough for what the tool runs a driver
        under, as a test's own folder may not be.
        """
        self.folder = folder
        self.tool = tool
        self.monkeypatch = monkeypatch
        self.runtime = short / "rt"
        self.runtime.mkdir()
        self.state = short / "c" / "run-subtests"
        self.elsewhere = short / "v"
        self.elsewhere.mkdir()
        # What was asked how much room it has, in turn, and a disk's own answer.
        self.measured: list[Path] = []
        self.usage = shutil.disk_usage(folder)
        under = self.elsewhere / f"run-subtests-{os.getuid()}"
        longest = max(self.state, under, key=lambda folder: len(str(folder)))
        if len(str(longest)) > LONGEST:
            msg = f"{longest} is too long for the tool to lay a run under; shorten TMPDIR"
            raise AssertionError(msg)
        monkeypatch.setattr(tool, "ELSEWHERE", self.elsewhere)
        monkeypatch.setattr(tool, "MOUNTS", folder / "mountinfo")
        self.mounted({})
        self.free(100)
        monkeypatch.setenv("XDG_CACHE_HOME", str(short / "c"))
        monkeypatch.delenv("NIX_BUILD_TOP", raising=False)
        monkeypatch.delenv("IN_NIX_SHELL", raising=False)
        driver = folder / "driver"
        (driver / "bin").mkdir(parents=True)
        (folder / "bin").mkdir()
        program(folder / "bin" / "nix", NIX)
        program(folder / "bin" / "nix-offload", NIX_OFFLOAD)
        program(folder / "bin" / "git", GIT)
        program(driver / "bin" / "nixos-test-driver", DRIVER)
        self.driver = driver
        self.script = driver / "test-script"
        monkeypatch.setenv("STAND_IN_ASKED", str(folder / "asked.json"))
        monkeypatch.setenv("PATH", f"{folder / 'bin'}{os.pathsep}{os.environ['PATH']}")
        monkeypatch.setenv("STAND_IN_DRIVER", str(driver))
        monkeypatch.setenv("STAND_IN_RAN", str(folder / "ran.json"))
        monkeypatch.setenv("XDG_RUNTIME_DIR", str(self.runtime))
        monkeypatch.delenv("PYTEST_ADDOPTS", raising=False)
        monkeypatch.delenv("STAND_IN_QUARANTINE", raising=False)
        monkeypatch.delenv("STAND_IN_QUARANTINE_FOLDER", raising=False)
        monkeypatch.delenv("DIRENV_DIR", raising=False)

    def mounted(self, kinds: Mapping[Path, str]) -> None:
        """Have the mounts say / is a disk's, and each folder given a filesystem of that kind."""
        lines = ["22 1 8:2 / / rw,relatime shared:1 - ext4 /dev/sda2 rw"]
        for at, (point, kind) in enumerate(kinds.items(), start=40):
            # As Linux writes a space in a mount point.
            where = os.path.realpath(point).replace(" ", "\\040")
            lines.append(f"{at} 22 0:{at} / {where} rw,nosuid shared:{at} - {kind} {kind} rw")
        (self.folder / "mountinfo").write_text("".join(f"{line}\n" for line in lines))

    def free(self, gigabytes: float) -> None:
        """Have every disk say it has that much free, noting each folder asked of."""
        free = int(gigabytes * 2**30)
        usage = self.usage._replace(free=free)

        def asked(folder: Path) -> object:
            self.measured.append(folder)
            return usage

        self.monkeypatch.setattr(shutil, "disk_usage", asked)

    def ran(self) -> dict[str, object] | None:
        """Give how the driver was run, or None if it wasn't."""
        ran = self.folder / "ran.json"
        return cast("dict[str, object]", json.loads(ran.read_text())) if ran.exists() else None

    def asked(self) -> list[str] | None:
        """Give what nix-offload was asked, or None if it wasn't."""
        asked = self.folder / "asked.json"
        return cast("list[str]", json.loads(asked.read_text())) if asked.exists() else None

    def ran_script(self) -> str:
        """Give the script the driver was handed."""
        ran = self.ran()
        if ran is None:
            msg = "the driver never ran"
            raise AssertionError(msg)
        return cast("str", ran["script"])
