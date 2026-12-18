/**
 * Decide, headless, whether the launcher's fresh spawn goes to the host
 * quest-workflow's spawnHost names, before any window opens for it, so a
 * hosted spawn never flashes on the screen (OSPHT4 [b00fe454]). The
 * launcher runs it in the spawn's own folder and environment, through a
 * login shell, as it would the spawn's pi:
 *
 *   node --no-warnings scripts/spawn-decide.ts --session-id ID
 *     [--model PROVIDER/ID[:LEVEL]]
 *
 * Or, for the launcher's own Start a Session, in the
 * quest's folder with QUEST_WORKFLOW_AUTOLOAD_ID set, whether the start
 * goes to the attended host quest-workflow's startHost names, opened
 * idle on its quest and told nothing, for the launcher to open its
 * viewer at once (OSPHT4 [27ca7454]):
 *
 *   node --no-warnings scripts/spawn-decide.ts --start
 *     [--model PROVIDER/ID[:LEVEL]]
 *
 * `--orchestrate` is taken beside `--start` and changes nothing: the
 * launcher's Orchestrate entry passes it until that entry is taken out,
 * and until 16 December it asked the host to mark the session's hypha.
 * It goes once the launcher passes it no more.
 *
 * Or, before a start this machine decides nothing of, as one on another
 * machine, with QUEST_WORKFLOW_AUTOLOAD_ID set, only who holds the hypha:
 *
 *   node --no-warnings scripts/spawn-decide.ts --holder
 *
 * It loads no pi. A hypha has one live session, so where a session
 * already holds the hypha a `--start` or a `--holder` names, its last
 * line, and its only one, is
 *
 *   held <address> <machine> <session> <live|parked>
 *
 * and it exits 0, having opened nothing and asked no host, whatever
 * startHost says: go to that session, waking it where it is parked,
 * rather than start a second. The four fields are split by single
 * spaces: the address the session signs with, the machine it is on as
 * the realm names it (another's where its presence says so), each `-`
 * where unknown, its id, and `parked` where it rests until woken. An
 * ended session, one that can't be told and a session asking of itself
 * hold nothing. Where no session holds it, `--holder` prints nothing and
 * exits 3, as it does with no hypha named, and `--start` goes on as
 * below.
 *
 * It prints `opening <host>` once it has sent the open,
 * and then the launcher waits for its answer rather than open a window
 * that would start a second session. It exits 0 (SPAWN_HOSTED) having
 * printed `hosted <host> <session>`: open nothing but, for a start, the
 * session's viewer. It exits 3 (SPAWN_STAYS) having printed why, or
 * nothing when its setting is off or this isn't a spawn or a start: open
 * the window, a spawn's with QUEST_WORKFLOW_SPAWN_STAYED set to what it
 * printed. Any other exit leaves the window's pi to decide.
 */

import { parseArgs } from "node:util";
import { liveHolder } from "../extensions/quest-workflow/starts/held-start.ts";
import {
	decideHolder,
	decideSpawn,
	decideStart,
	launchedStart,
	liveHandFacts,
	liveStartFacts,
	SPAWN_STAYS,
} from "../extensions/quest-workflow/starts/launched-spawn.ts";

const USAGE =
	"Usage: spawn-decide.ts (--session-id ID | --start | --holder) [--model PROVIDER/ID[:LEVEL]]";

const { values } = parseArgs({
	options: {
		"session-id": { type: "string" },
		start: { type: "boolean" },
		holder: { type: "boolean" },
		// Taken and unread, for the launcher's Orchestrate entry (see above).
		orchestrate: { type: "boolean" },
		model: { type: "string" },
	},
});

const say = (line: string) => process.stdout.write(`${line}\n`);
const model = values.model ? ["--model", values.model] : [];
const sessionId = values["session-id"];

if (values.holder) {
	process.exitCode = await decideHolder(
		process.env,
		liveHolder(process.env),
		say,
	);
} else if (values.start) {
	const start = launchedStart(
		["--start", ...model],
		process.env,
		process.cwd(),
	);
	process.exitCode = start
		? await decideStart(start, liveStartFacts(process.env), say)
		: SPAWN_STAYS;
} else if (sessionId === undefined) {
	throw new Error(USAGE);
} else {
	process.exitCode = await decideSpawn(
		["--session-id", sessionId, ...model],
		process.cwd(),
		liveHandFacts(process.env),
		say,
	);
}
