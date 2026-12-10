#!/usr/bin/env python3
"""What keeps the Nix store's bytes alive, by holder: a read, changing nothing.

Reads the root links Nix's collector reads (gcroots and profiles), what this
account may see of running programs, and Nix's own record of every path's
size and references, then says for each kind of holder how many roots it
has, what they keep in all, what only that kind keeps, and what it keeps
that another kind keeps too. Sizes are Nix's own, unpacked: the disk holds
them compressed and with equal files stored once.

Runs nothing of Nix's and writes nothing but, where Nix's record has changes
not yet folded into its file, a copy of that record under $TMPDIR, removed
as it ends.
"""
import collections
import json
import os
import re
import shutil
import sqlite3
import sys
import tempfile
import time

STATE = "/nix/var/nix"
STORE = "/nix/store/"
HOME = os.path.expanduser("~")
HASH = re.compile(r"[0-9a-df-np-sv-z]{32}")
# The kinds of holder, by the root link's own path: the first that matches.
KINDS = [
    (r"^(/run|/nix/var/nix/gcroots)/(current|booted)-system$", "the system running and booted"),
    (r"^/nix/var/nix/profiles/system(-\d+-link)?$", "the system's generations"),
    (r"^/nix/var/nix/profiles/system-profiles/", "the system's other profiles"),
    (r"/home-manager/gcroots/", "the home now active"),
    (r"/profiles/home-manager(-\d+-link)?$", "home-manager's generations"),
    (r"/profiles/(per-user/[^/]+/)?(profile|channels)(-\d+-link)?$", "accounts' profiles and channels"),
    (r"^/nix/var/nix/profiles/default(-\d+-link)?$", "the machine's default profile"),
    (r"/\.direnv/", "direnv"),
    (r"/result(-[^/]+)?$", "result links"),
    (r"^running: ", "running programs this account may read"),
]
# A machine's own kinds, asked before those: each `--kind 'pattern=name'`.
ASKED = [word.partition("=") for flag, word in zip(sys.argv[1:], sys.argv[2:]) if flag == "--kind"]
KINDS = [(re.compile(pattern), kind) for pattern, _, kind in ASKED] + [
    (re.compile(pattern), kind) for pattern, kind in KINDS
]
# What differs from one link to the next under a folder: each `--fold 'pattern'`
# has what follows it, to the next slash, said as `*`.
FOLDS = [word for flag, word in zip(sys.argv[1:], sys.argv[2:]) if flag == "--fold"]


def shape(link):
    """Give a root link's path with what differs from one to the next taken out."""
    said = link.replace(HOME, "~", 1) if link.startswith(HOME) else link
    said = HASH.sub("H", said)
    for fold in FOLDS:
        said = re.sub(f"({fold})/[^/]+", r"\1/*", said)
    return re.sub(r"\d+", "N", said)


def kind_of(link):
    """Give the kind of holder a root link is, or its shape where none names it."""
    for pattern, kind in KINDS:
        if pattern.search(link):
            return kind
    return "unnamed: " + shape(link)


def store_path(target):
    """Give the store path a target lies in, or None for one outside the store."""
    if not target.startswith(STORE):
        return None
    name = target[len(STORE):].split("/", 1)[0]
    return STORE + name if name else None


def root_links(folder, found, auto):
    """Add to `found` each (link, store path) under `folder`, as Nix's collector reads them."""
    try:
        entries = list(os.scandir(folder))
    except OSError:
        return
    for entry in entries:
        path = entry.path
        try:
            if entry.is_symlink():
                target = os.readlink(path)
                kept = store_path(target)
                if kept:
                    found.append((path, kept))
                    continue
                target = os.path.normpath(os.path.join(os.path.dirname(path), target))
                if os.path.islink(target):
                    kept = store_path(os.readlink(target))
                    if kept:
                        found.append((target, kept))
                elif not os.path.lexists(target) and path.startswith(auto):
                    found.append(("stale: " + target, None))
            elif entry.is_dir(follow_symlinks=False):
                root_links(path, found, auto)
            elif entry.is_file(follow_symlinks=False):
                found.append((path, STORE + entry.name))
        except OSError:
            continue


def running(found):
    """Add to `found` what this account may read of the store paths running programs hold."""
    named = re.compile(rb"/nix/store/[0-9a-df-np-sv-z]{32}-[-+._?=0-9a-zA-Z]+")
    seen = set()
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        held = set()
        for link in ("exe", "cwd"):
            try:
                held.add(os.readlink(f"/proc/{pid}/{link}"))
            except OSError:
                pass
        for file in ("maps", "environ"):
            try:
                with open(f"/proc/{pid}/{file}", "rb") as said:
                    held.update(name.decode() for name in named.findall(said.read()))
            except OSError:
                pass
        for target in held:
            kept = store_path(target)
            if kept and kept not in seen:
                seen.add(kept)
                found.append(("running: a program", kept))


def record():
    """Open Nix's record of the store to read, and give it with a folder to remove after."""
    db = STATE + "/db/db.sqlite"
    wal = db + "-wal"
    pending = os.path.exists(wal) and os.path.getsize(wal) > 0
    if not pending:
        return sqlite3.connect(f"file:{db}?immutable=1", uri=True), None
    try:
        opened = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
        opened.execute("select count(*) from ValidPaths").fetchone()
        return opened, None
    except sqlite3.Error:
        pass
    folder = tempfile.mkdtemp(prefix="store-holders-")
    for end in ("", "-wal"):
        shutil.copyfile(db + end, os.path.join(folder, "db.sqlite" + end))
    return sqlite3.connect(os.path.join(folder, "db.sqlite")), folder


def settings():
    """Give whether Nix keeps the outputs of live derivations, and the derivers of live paths."""
    outputs, derivations = False, True
    for conf in ("/etc/nix/nix.conf", os.path.join(HOME, ".config/nix/nix.conf")):
        try:
            lines = open(conf).read().splitlines()
        except OSError:
            continue
        for line in lines:
            key, _, value = line.partition("=")
            if key.strip() == "keep-outputs":
                outputs = value.strip() == "true"
            if key.strip() == "keep-derivations":
                derivations = value.strip() == "true"
    return outputs, derivations


def reached(starts, keeps):
    """Give the paths the `starts` keep alive, themselves among them."""
    alive = set(starts)
    walking = list(alive)
    while walking:
        for kept in keeps[walking.pop()]:
            if kept not in alive:
                alive.add(kept)
                walking.append(kept)
    return alive


def gb(count):
    """Give a count of bytes in GB, to one place."""
    return f"{count / 1e9:8.1f}"


def main():
    began = time.monotonic()
    found = []
    auto = STATE + "/gcroots/auto"
    root_links(STATE + "/gcroots", found, auto)
    root_links(STATE + "/profiles", found, auto)
    running(found)
    stale = sum(1 for _, kept in found if kept is None)
    found = [(link, kept) for link, kept in found if kept is not None]

    opened, copied = record()
    try:
        ids, sizes, names = {}, [], []
        derivers = []
        for row, path, size, deriver in opened.execute(
            "select id, path, narSize, deriver from ValidPaths"
        ):
            ids[row] = len(sizes)
            sizes.append(size or 0)
            names.append(path)
            derivers.append(deriver)
        at = {path: index for index, path in enumerate(names)}
        keeps = [[] for _ in sizes]
        for referrer, reference in opened.execute("select referrer, reference from Refs"):
            if referrer != reference:
                keeps[ids[referrer]].append(ids[reference])
        keep_outputs, keep_derivations = settings()
        if keep_derivations:
            for index, deriver in enumerate(derivers):
                if deriver in at:
                    keeps[index].append(at[deriver])
        if keep_outputs:
            for drv, path in opened.execute("select drv, path from DerivationOutputs"):
                if path in at and drv in ids:
                    keeps[ids[drv]].append(at[path])
    finally:
        opened.close()
        if copied:
            shutil.rmtree(copied, ignore_errors=True)
    count = len(sizes)

    kinds = collections.defaultdict(lambda: {"links": 0, "starts": set()})
    shapes = collections.Counter()
    taken_as = {}
    invalid = 0
    for link, kept in found:
        if kept not in at:
            invalid += 1
            continue
        kind = kinds[kind_of(link)]
        kind["links"] += 1
        kind["starts"].add(at[kept])
        shapes[shape(link)] += 1
        taken_as.setdefault(shape(link), kind_of(link).split(":")[0])

    order = sorted(kinds)
    holders = [0] * count
    for number, kind in enumerate(order):
        alive = reached(kinds[kind]["starts"], keeps)
        kinds[kind]["alive"] = alive
        for index in alive:
            holders[index] += 1
    said = []
    for number, kind in enumerate(order):
        alive = kinds[kind]["alive"]
        whole = sum(sizes[index] for index in alive)
        own = sum(sizes[index] for index in alive if holders[index] == 1)
        said.append({
            "holder": kind,
            "root_links": kinds[kind]["links"],
            "paths_rooted": len(kinds[kind]["starts"]),
            "keeps_bytes": whole,
            "alone_bytes": own,
            "shared_bytes": whole - own,
        })
    said.sort(key=lambda row: -row["alone_bytes"])
    nothing = sum(sizes[index] for index in range(count) if holders[index] == 0)
    nothing_paths = sum(1 for index in range(count) if holders[index] == 0)
    several = sum(sizes[index] for index in range(count) if holders[index] > 1)

    # What each rooted path alone keeps, over every other root of any kind,
    # for as long as a minute allows: the largest say which roots to look at.
    starts = collections.defaultdict(list)
    for link, kept in found:
        if kept in at:
            starts[at[kept]].append(link)
    reaching = [0] * count
    last = [-1] * count
    whole_of = {}
    cut = False
    for start in starts:
        if time.monotonic() - began > 90:
            cut = True
            break
        alive = reached([start], keeps)
        whole_of[start] = sum(sizes[index] for index in alive)
        for index in alive:
            reaching[index] += 1
            last[index] = start
    alone = collections.Counter()
    if not cut:
        for index in range(count):
            if reaching[index] == 1:
                alone[last[index]] += sizes[index]

    out = {
        "store_paths": count,
        "store_bytes": sum(sizes),
        "keep_outputs": keep_outputs,
        "keep_derivations": keep_derivations,
        "root_links": len(found),
        "stale_links": stale,
        "links_to_paths_not_valid": invalid,
        "held_by_no_root_read_bytes": nothing,
        "held_by_no_root_read_paths": nothing_paths,
        "held_by_more_than_one_kind_bytes": several,
        "holders": said,
        "seconds": round(time.monotonic() - began, 1),
    }
    if "--json" in sys.argv:
        out["shapes"] = [[*each, taken_as[each[0]]] for each in shapes.most_common(80)]
        out["roots_alone"] = [
            {"bytes": size, "keeps_bytes": whole_of[start], "path": names[start], "links": starts[start][:3], "links_count": len(starts[start])}
            for start, size in alone.most_common(40)
        ]
        json.dump(out, sys.stdout, indent=1)
        return
    print(f"store: {count} paths, {gb(sum(sizes))} GB as Nix sizes them unpacked;"
          f" keep-outputs {keep_outputs}, keep-derivations {keep_derivations}")
    print(f"root links: {len(found)} read, {stale} stale, {invalid} to paths not valid;"
          f" took {out['seconds']} s")
    print(f"{'ALONE GB':>9} {'SHARED GB':>9} {'KEEPS GB':>9} {'LINKS':>6} {'PATHS':>6}  HOLDER")
    for row in said:
        print(f"{gb(row['alone_bytes']):>9} {gb(row['shared_bytes']):>9} {gb(row['keeps_bytes']):>9}"
              f" {row['root_links']:>6} {row['paths_rooted']:>6}  {row['holder']}")
    print(f"{gb(nothing):>9} {'':>9} {'':>9} {'':>6} {nothing_paths:>6}"
          "  no root this read found: dead, or held by a program it may not read")
    print(f"{gb(several):>9} GB is kept by more than one kind")
    print("\nSHAPES OF ROOT LINKS (most first)")
    for said_shape, links in shapes.most_common(60):
        print(f"{links:>6}  {said_shape}  [{taken_as[said_shape]}]")
    if cut:
        print("\nwhat each root alone keeps: not said, the minute ran out")
    else:
        print("\nWHAT ONE ROOTED PATH ALONE KEEPS, OVER EVERY OTHER ROOT (largest first)")
        for start, size in alone.most_common(40):
            links = starts[start]
            more = f" (+{len(links) - 1} more links)" if len(links) > 1 else ""
            print(f"{gb(size):>9} of {gb(whole_of[start])}  {shape(links[0])}{more}")
            print(f"{'':>9}     {links[0]}")


if __name__ == "__main__":
    main()
