#!/usr/bin/env python3
"""Is the gate as hard whichever model judges it? Every read's judging, asked again of each
of the three models.

  xjudge.py ask <p3>      ask what is not yet asked (p3/xjudge.jsonl, taken up where it stopped)
  xjudge.py table <p3>    count and print

A build's cold read runs on the builder's own model: Fable alone's readers and judges are
Fable, the Astra layout's are Astra, the Opus layout's Opus. So an arm that passes the gate
less often may have the worse page or the harder judge. This holds the readers' answers
still and changes only the judge: each read's ask to its judges, as the builder wrote it (it
carries the message, the reader's line and every reader's answer whole, and names no file),
is put three times to each of Fable 5.2, Astra 6.3 and Opus 5.5 at high, bare through the
relay, and counted by the skill's own rule (cold.py's count). The builder's own model is
asked again too: where its bare answers count as its subagents' did, the bare ask stands in
for a subagent's.

It does not change the readers, who are the builder's model too: a reader that says less
is marked short by any judge.
"""
import json
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "rig"))
import cold  # noqa: E402
import llm  # noqa: E402

MODELS = ("fable", "astra", "opus")
OWN = {"fable": "fable", "astraL": "astra", "astraLB": "astra", "opusL": "opus", "astraLG": "fable"}
ARMS = ("fable", "astraL", "opusL", "astraLB", "astraLG")
SYSTEM = ("You are one judge of a web page's cold read. Everything you need is in the message: "
          "you have no tools and nothing more will be sent. Answer now, exactly in the form the message asks for.")


def reads_of(p3):
    """(run, arm, read number, line number, the judges' ask, the builder's judges' answers)."""
    for folder in sorted((p3 / "runs").iterdir()):
        arm = folder.name.split("-")[1]
        if arm not in OWN or not (folder / "done").exists():
            continue
        got = cold.gather(folder)
        if not got:
            continue
        for r, group in enumerate(got[2]):
            for l, judges in enumerate(group.values()):
                yield folder.name, arm, r, l, judges[0]["prompt"], [j["answer"] for j in judges]


def rows(path):
    out = {}
    if path.exists():
        for line in path.read_text().splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("text"):
                out[row["key"]] = row
    return out


def ask(p3):
    path = p3 / "xjudge.jsonl"
    have = rows(path)
    jobs = [(f"{run}|{r}|{l}|{model}|{k}", model, prompt)
            for run, arm, r, l, prompt, _ in reads_of(p3) if prompt.strip()
            for model in MODELS for k in range(3)]
    jobs = [job for job in jobs if job[0] not in have]
    print(f"{len(jobs)} to ask", flush=True)

    def one(job):
        key, model, prompt = job
        got = llm.ask(model, SYSTEM, prompt, effort="high", max_tokens=12000)
        return {"key": key, "model": model, "text": got["text"], "usd": got["usd"], "seconds": got["seconds"],
                "usage": got["usage"], "error": got["error"]}

    with ThreadPoolExecutor(int(sys.argv[3]) if len(sys.argv) > 3 else 12) as pool, open(path, "a") as out:
        for row in pool.map(one, jobs):
            out.write(json.dumps(row) + "\n")
            out.flush()
    have = rows(path)
    print(f"asked {len(have)} in all, ${sum(r['usd'] or 0 for r in have.values()):.2f}")


def table(p3):
    have = rows(p3 / "xjudge.jsonl")
    # run -> read -> judge model (or "own": the builder's subagents) -> passes on every line
    said = defaultdict(lambda: defaultdict(dict))
    arms = {}
    for run, arm, r, l, prompt, own in reads_of(p3):
        arms[run] = arm
        verdicts = {"own": cold.count(own)["pass"]}
        for model in MODELS:
            answers = [have[f"{run}|{r}|{l}|{model}|{k}"]["text"] for k in range(3) if f"{run}|{r}|{l}|{model}|{k}" in have]
            verdicts[model] = cold.count(answers)["pass"] if len(answers) == 3 else None
        for who, verdict in verdicts.items():
            before = said[run][r].get(who, True)
            said[run][r][who] = None if verdict is None or before is None else (before and verdict)
    out = {"runs": {run: {str(r): v for r, v in reads.items()} for run, reads in said.items()}, "by_arm": {}}
    lines = ["Reads that pass, by who judges them (the readers' answers held still; three judges a model, counted by the skill's rule):", "",
             "| arm (its own model) | reads | its own subagents | Fable | Astra | Opus | bare own model agrees with its subagents |",
             "| --- | --- | --- | --- | --- | --- | --- |"]
    for arm in ARMS:
        reads = [v for run, rs in said.items() if arms[run] == arm for v in rs.values()]
        if not reads:
            continue
        share = lambda who: (lambda got: f"{sum(got)} of {len(got)}" if got else "-")([v[who] for v in reads if v.get(who) is not None])
        both = [(v["own"], v[OWN[arm]]) for v in reads if v.get(OWN[arm]) is not None]
        lines.append(f"| {arm} ({OWN[arm]}) | {len(reads)} | {share('own')} | {share('fable')} | {share('astra')} | {share('opus')} | "
                     f"{sum(a == b for a, b in both)} of {len(both)} |")
        out["by_arm"][arm] = {who: [v.get(who) for v in reads] for who in ("own", *MODELS)}
    lines += ["", "Pages whose first read passes, and pages with any read that passes, by who judges:", "",
              "| arm | pages | first read: own / Fable / Astra / Opus | any read: own / Fable / Astra / Opus |", "| --- | --- | --- | --- |"]
    for arm in ARMS:
        pages = [rs for run, rs in said.items() if arms[run] == arm]
        if not pages:
            continue
        first = lambda who: str(sum(bool(rs[min(rs)].get(who)) for rs in pages))
        anyone = lambda who: str(sum(any(v.get(who) for v in rs.values()) for rs in pages))
        lines.append(f"| {arm} | {len(pages)} | " + " / ".join(first(w) for w in ("own", *MODELS)) + " | "
                     + " / ".join(anyone(w) for w in ("own", *MODELS)) + " |")
    lines += ["", f"Asked: {len(have)} judgings, ${sum(r['usd'] or 0 for r in have.values()):.2f}."]
    (p3 / "xjudge.json").write_text(json.dumps(out, indent=1))
    (p3 / "table-xjudge.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    {"ask": ask, "table": table}[sys.argv[1]](Path(sys.argv[2]))
