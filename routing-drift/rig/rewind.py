#!/usr/bin/env python3
"""Inside a sealed run, before pi starts: put what git and the hypha's Journey can put back
as it stood at the moment the copy is carried on from.

  rewind.py <moment, ISO UTC> <prepared folder>

Runs only where the one network interface is loopback (the seal), since it resets work
trees: there every write lands in a layer that is thrown away. For each git work tree the
summary or the message after it names that still exists, HEAD and the files go
back to where the tree's own reflog says HEAD was at the moment, and origin/main and the
branch's remote ref likewise where their reflogs reach. Uncommitted work of the moment is
not recoverable and is not there. (The hypha's Journey is cut to the moment outside the
seal, by cont_run.py, and laid over the real one read-only.) Says what it did on stdout.
"""
import glob
import json
import os
import re
import subprocess
import sys

moment, folder = sys.argv[1], sys.argv[2]
nets = [line.split(":")[0].strip() for line in open("/proc/net/dev").read().splitlines()[2:]]
if nets != ["lo"]:
    raise SystemExit(f"not sealed (interfaces {nets}): nothing rewound")
moment = moment.replace(" ", "T")[:19]
stamp = moment.replace("T", " ") + " +0000"
text = json.load(open(os.path.join(folder, "summary.json")))["body"] + open(os.path.join(folder, "prompt.txt")).read()


def git(tree, *args):
    return subprocess.run(["git", "-C", tree, *args], capture_output=True, text=True)


trees = [t for pattern in ("/home/worker/.local/state/pi/agentic-harness.pi/work/trees/*",
                           "/world/src/*/.worktrees/*") for t in glob.glob(pattern)]
for tree in trees:
    if os.path.basename(tree) not in text or not os.path.exists(os.path.join(tree, ".git")):
        continue
    then = git(tree, "rev-parse", "--verify", "-q", f"HEAD@{{{stamp}}}").stdout.strip()
    oldest = git(tree, "log", "-g", "--date=iso-strict", "--format=%gd", "HEAD").stdout.strip().splitlines()
    born = re.search(r"\{(.+)\}", oldest[-1]).group(1) if oldest else None
    if born and re.match(r"\d{4}-", born):
        # The reflog's own offset may not be UTC: compare as instants.
        import datetime
        born = datetime.datetime.fromisoformat(born).astimezone(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
    if not then or (born and born > moment):
        print(f"{tree}: no reflog back to the moment (it begins {born}); left as it is")
        continue
    now = git(tree, "rev-parse", "HEAD").stdout.strip()
    dirty = len(git(tree, "status", "--porcelain").stdout.splitlines())
    done = git(tree, "reset", "--hard", then)
    print(f"{tree}: HEAD {now[:10]} -> {then[:10]} ({'ok' if done.returncode == 0 else done.stderr.strip()[:200]}); "
          f"{dirty} files differed from HEAD before the reset")
    branch = git(tree, "rev-parse", "--abbrev-ref", "HEAD").stdout.strip()
    for ref in ("refs/remotes/origin/main", f"refs/remotes/origin/{branch}"):
        was = git(tree, "rev-parse", "--verify", "-q", f"{ref}@{{{stamp}}}").stdout.strip()
        if was:
            git(tree, "update-ref", ref, was)
            print(f"  {ref} -> {was[:10]}")
