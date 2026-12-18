#!/usr/bin/env python3
"""Score a tree against a task's own tests, by running them: no model's opinion.

A task is a merged change of core.nix. Its tests are the files the merge
moved that the task's `hidden` pathspecs name. They are laid over the tree
from the task's `solution` checkout (so a cell that changed or deleted one
is judged by the merge's own), and the task's `scope` commands run.

  score.py verify <work> <task>          base, red and green, into expect.json
  score.py tree <work> <task> <tree> <out.json>   one run's tree

Verify runs the scope three times: on the parent as it is (base), on the
parent under the merge's tests (red) and on the merge (green). The tests
that pass at green and not at red are the change's own (fail-to-pass); the
ones that pass at both must still pass (pass-to-pass). Where red does not
compile, base stands in for it.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

# Short, since the tests make Unix sockets under TMPDIR (see run.py).
SHORT = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-KXAU3U/st")
ANSI = re.compile(r"\x1b\[[0-9;]*m")
QML_CASE = re.compile(r"> (\S+\.qml) (?:took|failed|ran past|was killed|never ran)")
CARGO_LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.M)


def sh(args, cwd, env=None, timeout=3600):
    """Run a command, giving its exit code and everything it wrote."""
    started = time.time()
    try:
        ran = subprocess.run(
            args, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout
        )
        code, out = ran.returncode, ran.stdout + ran.stderr
    except subprocess.TimeoutExpired as late:
        code = 124
        out = (late.stdout or b"").decode(errors="replace") + "\n[timed out]"
    return code, out, time.time() - started


def overlay(task_dir, task, tree):
    """Lay the merge's own test files over `tree`, deleting what it deleted."""
    if not task["hidden"]:
        # No pathspec would name every file the merge moved, its implementation too.
        return []
    parent = (task_dir / "parent.sha").read_text().strip()
    merge = (task_dir / "merge.sha").read_text().strip()
    listed = subprocess.run(
        ["git", "-C", str(task_dir / "solution"), "diff", "--name-status",
         "--no-renames", parent, merge, "--", *task["hidden"]],
        capture_output=True, text=True, check=True,
    ).stdout
    laid = []
    for line in listed.splitlines():
        status, path = line.split("\t", 1)
        target = tree / path
        if status == "D":
            target.unlink(missing_ok=True)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(task_dir / "solution" / path, target)
        laid.append(line)
    return laid


def run_scope(task, tree, label):
    """Run each scope command in `tree`, giving every test's outcome by name."""
    tmp = SHORT / "s" / f"{task['id']}{label[0]}{os.getpid()}" / "t"
    tmp.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, TMPDIR=str(tmp), CI="1")
    tests, logs, compiled = {}, [], True
    for index, scope in enumerate(task["scope"]):
        cwd = tree / scope["cwd"]
        if scope["kind"] == "vitest":
            if not (cwd / "node_modules").exists():
                sh(["pnpm", "install", "--frozen-lockfile", "--offline"], cwd, env)
            report = tmp / f"vitest-{index}.json"
            code, out, took = sh(
                ["pnpm", "exec", "vitest", "run", "--reporter=json",
                 f"--outputFile={report}", *scope["paths"]], cwd, env)
            if report.exists():
                for file in json.loads(report.read_text())["testResults"]:
                    name = os.path.relpath(file["name"], cwd)
                    if not file["assertionResults"]:
                        tests[f"{name} > (file)"] = file["status"]
                    for case in file["assertionResults"]:
                        tests[f"{name} > {case['fullName']}"] = case["status"]
            else:
                compiled = False
        elif scope["kind"] == "nixcheck":
            # A flake check of the tree as it stands, uncommitted files and all,
            # built on this machine whatever its load. The check is one test; a
            # check that runs QML cases through the cat's runner also gives each
            # case by name.
            code, out, took = 0, "", 0.0
            for check in scope["checks"]:
                source = cwd
                if check == "formatting":
                    # The formatter's check commits the tree it is given before it
                    # formats, and fails with "nothing to commit" when that tree
                    # comes with a clean .git of its own. So it is built from a copy
                    # of the files git would see (tracked, and untracked but not
                    # ignored), without the .git folder.
                    source = tmp / f"plain-{index}"
                    shutil.rmtree(source, ignore_errors=True)
                    names = subprocess.run(
                        ["git", "-C", str(cwd), "ls-files", "-z", "-co", "--exclude-standard"],
                        capture_output=True, check=True).stdout.decode().split("\0")
                    for name in filter(None, names):
                        origin = cwd / name
                        if origin.is_symlink() or origin.is_file():
                            (source / name).parent.mkdir(parents=True, exist_ok=True)
                            shutil.copy2(origin, source / name, follow_symlinks=False)
                one, said, spent = sh(
                    ["nix", "build", "--no-link", "-L",
                     f"path:{source}#checks.x86_64-linux.{check}"],
                    source, dict(env, ROOM_PLACE="here"), timeout=2400)
                said = ANSI.sub("", said)
                tests[f"check::{check}"] = "passed" if one == 0 else "failed"
                for case in sorted(set(QML_CASE.findall(said))):
                    bad = re.search(rf"{re.escape(case)} (failed|ran past|was killed|never ran)", said)
                    tests[f"{check}::{case}"] = "failed" if bad else "passed"
                code, out, took = code or one, out + said[-4000:], took + spent
        else:
            code, out, took = sh(
                ["cargo", "test", "--offline", "--no-fail-fast", *scope["args"]],
                cwd, env)
            found = CARGO_LINE.findall(ANSI.sub("", out))
            if not found and code != 0:
                compiled = False
            for name, outcome in found:
                tests[f"{scope['name']}::{name}"] = {
                    "ok": "passed", "FAILED": "failed", "ignored": "skipped"}[outcome]
        logs.append({"scope": scope, "code": code, "seconds": round(took, 1),
                     "tail": ANSI.sub("", out)[-6000:]})
    shutil.rmtree(tmp.parent, ignore_errors=True)
    return {"tests": tests, "compiled": compiled, "logs": logs}


def passed(result):
    return {name for name, status in result["tests"].items() if status == "passed"}


def narrowed(task, names):
    """The task, its vitest scopes cut to the files that hold `names`."""
    files = sorted({name.split(" > ", 1)[0] for name in names})
    scopes = [dict(scope, paths=files) if scope["kind"] == "vitest" else scope
              for scope in task["scope"]]
    return dict(task, scope=scopes)


def restore(tree, task):
    """Put a task's template back as its commit has it under the hidden paths."""
    subprocess.run(["git", "-C", str(tree), "checkout", "-q", "--", *task["hidden"]],
                   check=False)
    subprocess.run(["git", "-C", str(tree), "clean", "-q", "-fd", "--", *task["hidden"]],
                   check=False)


def verify(work, task_id):
    task_dir = work / "tasks" / task_id
    task = json.loads((task_dir / "task.json").read_text())
    template, solution = task_dir / "template", task_dir / "solution"
    base = run_scope(task, template, "base")
    laid = overlay(task_dir, task, template)
    red = run_scope(task, template, "red")
    restore(template, task)
    green = run_scope(task, solution, "green")
    before = passed(red) if red["compiled"] else passed(base)
    expect = {
        "laid": laid,
        "red_compiled": red["compiled"],
        "fail_to_pass": sorted(passed(green) - before),
        "pass_to_pass": sorted(passed(green) & before),
        "green_not_passed": sorted(
            name for name, status in green["tests"].items() if status == "failed"),
        "counts": {label: {"passed": len(passed(result)), "all": len(result["tests"])}
                   for label, result in [("base", base), ("red", red), ("green", green)]},
    }
    (task_dir / "expect.json").write_text(json.dumps(expect, indent=1))
    (task_dir / "verify-logs.json").write_text(
        json.dumps({"base": base["logs"], "red": red["logs"], "green": green["logs"]},
                   indent=1))
    print(task_id, "red compiled" if red["compiled"] else "red does not compile",
          "fail-to-pass", len(expect["fail_to_pass"]),
          "pass-to-pass", len(expect["pass_to_pass"]),
          "failing at green", len(expect["green_not_passed"]), expect["counts"])


def score_tree(work, task_id, tree, out):
    task_dir = work / "tasks" / task_id
    task = json.loads((task_dir / "task.json").read_text())
    expect = json.loads((task_dir / "expect.json").read_text())
    laid = overlay(task_dir, task, tree)
    result = run_scope(task, tree, "run")
    got = passed(result)
    wanted = set(expect["fail_to_pass"]) | set(expect["pass_to_pass"])
    again = None
    if result["compiled"] and wanted - got:
        # A test that fails under a loaded machine and passes alone is the
        # machine's, not the cell's: what did not pass is run once more,
        # its files alone, and a pass there counts.
        again = run_scope(narrowed(task, wanted - got), tree, "again")
        got |= passed(again)
    own_missed = [name for name in expect["fail_to_pass"] if name not in got]
    rest_broken = [name for name in expect["pass_to_pass"] if name not in got]
    score = {
        "task": task_id,
        "compiled": result["compiled"],
        "own_tests": len(expect["fail_to_pass"]),
        "own_passed": len(expect["fail_to_pass"]) - len(own_missed),
        "own_missed": own_missed,
        "rest_tests": len(expect["pass_to_pass"]),
        "rest_broken": rest_broken,
        "solved": result["compiled"] and not own_missed and not rest_broken,
        "laid": laid,
        "run_again": sorted(wanted - passed(result)) if again else [],
        "logs": result["logs"] + (again["logs"] if again else []),
    }
    Path(out).write_text(json.dumps(score, indent=1))
    print(task_id, tree.parent.name,
          "SOLVED" if score["solved"] else "not solved",
          f"own {score['own_passed']}/{score['own_tests']}",
          f"rest broken {len(rest_broken)}/{score['rest_tests']}")


if __name__ == "__main__":
    if sys.argv[1] == "verify":
        verify(Path(sys.argv[2]), sys.argv[3])
    else:
        score_tree(Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4]), sys.argv[5])
