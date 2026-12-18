#!/usr/bin/env bash
# Arm b with the gate on Fable: Astra at high lays out, runs the cold read and mends as
# arm-astraL (--ask layout), but this run's harness settings name Fable 5.2 for subagents,
# so the skill's checkers, readers and judges are Fable, as they are when Fable builds
# alone. The run's config home is its own: links to the account's, and a copy of the
# harness's config.json with subagent.defaults.model put in (a machine's settings may name
# the model fleets run on; a session may not name another itself).
set -o errexit -o nounset -o pipefail
here=$(dirname "$(realpath "$0")")
state=$1
python3 - "${state}/xc" <<'PY'
import json, sys
from pathlib import Path
xc, real, harness = Path(sys.argv[1]), Path.home() / ".config", "agentic-harness.pi"
(xc / "pi" / harness).mkdir(parents=True, exist_ok=True)
def link(src, dst):
    if not dst.exists() and not dst.is_symlink():
        dst.symlink_to(src)
for entry in real.iterdir():
    if entry.name not in ("pi", "gh"):
        link(entry, xc / entry.name)
for entry in (real / "pi").iterdir():
    if entry.name != harness:
        link(entry, xc / "pi" / entry.name)
for entry in (real / "pi" / harness).iterdir():
    if entry.name != "config.json":
        link(entry, xc / "pi" / harness / entry.name)
config = json.loads((real / "pi" / harness / "config.json").read_text())
config.setdefault("sections", {})["subagent"] = {"defaults": {"model": "anthropic/claude-fable-5-2"}}
(xc / "pi" / harness / "config.json").write_text(json.dumps(config, indent=2))
PY
MODEL=openai/gpt-6.3-astra THINKING=high RUN_CONFIG_HOME="${state}/xc" exec bash "${here}/model-dressed.sh" "$@"
