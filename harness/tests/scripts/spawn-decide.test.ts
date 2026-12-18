/**
 * spawn-decide run as the launcher runs it, by node in an environment of
 * its own, before it opens a window for a fresh spawn: what isn't a spawn
 * stays, saying nothing, and a spawn spawnHost sends to a host that isn't
 * listening stays, saying why, with its words left for its window's pi.
 * The launcher's own start stays, saying nothing, while startHost is
 * off, and saying why when its host isn't listening.
 * Where a host takes it is handToHost's, in the extension's own tests, and
 * E14's on a real host.
 * A start on a hypha a session holds opens nothing and says who holds
 * it, whatever startHost says, and `--holder` says only that; with no
 * session holding it, both go on as they did.
 */

import { execFile } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { SPAWN_STAYS } from "../../extensions/quest-workflow/starts/launched-spawn.ts";
import { ownerNow } from "../../lib/core/process/index.ts";
import { leaveFirstWords } from "../../lib/internal/quest/sessions/first-words.ts";
import { currentProcessIdentity } from "../../lib/internal/quest/sessions/process-liveness.ts";
import { createPresences, type Presence } from "../../lib/mesh/presence.ts";
import { socketNamesEnv } from "../host/service/support/socket-names-env.ts";
import {
	type MarkingNode,
	markingNode,
} from "../lib/mesh/support/marking-node.ts";

const SCRIPT = join(
	import.meta.dirname,
	"..",
	"..",
	"scripts",
	"spawn-decide.ts",
);
const QUEST = "QEST-20261112-DECIDE";
/** Generous for a loaded machine; the launcher itself gives it 3 s. */
const PATIENCE_MS = 30_000;

let root: string;
let runtime: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "spawn-decide-"));
	// Short, since a host's socket path has to fit a Unix socket's limit.
	runtime = mkdtempSync(join(tmpdir(), "k7d-"));
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	rmSync(runtime, { recursive: true, force: true });
});

/** The package's own folder under an XDG root of the sealed environment. */
function packageDir(kind: "config" | "state"): string {
	return join(root, kind, "pi", "agentic-harness.pi");
}

/** Run the decider on a spawn as the launcher does; answers its exit status and output. */
function decide(
	sessionId: string,
	env: Record<string, string>,
): Promise<{ code: number; out: string }> {
	return decideWith(["--session-id", sessionId], env);
}

/** Run the decider with `args` as the launcher does; answers its exit status and output. */
function decideWith(
	args: readonly string[],
	env: Record<string, string>,
): Promise<{ code: number; out: string }> {
	return new Promise((done) => {
		execFile(
			process.execPath,
			["--no-warnings", SCRIPT, ...args],
			{
				cwd: root,
				timeout: PATIENCE_MS,
				env: {
					PATH: process.env.PATH ?? "",
					HOME: root,
					XDG_CONFIG_HOME: join(root, "config"),
					XDG_STATE_HOME: join(root, "state"),
					XDG_RUNTIME_DIR: runtime,
					PI_QUESTS_ROOT: join(root, "quests"),
					MYCELIUM_REALM: "work",
					PI_HOME_REALM: "work",
					...socketNamesEnv(),
					...env,
				},
			},
			(error, stdout) =>
				done({
					code:
						error === null
							? 0
							: typeof error.code === "number"
								? error.code
								: -1,
					out: stdout,
				}),
		);
	});
}

it("stays, saying nothing, for a pi that isn't a spawn", async () => {
	expect(await decide(randomUUID(), {})).toEqual({
		code: SPAWN_STAYS,
		out: "",
	});
});

/** Write quest-workflow's config section as `section` says. */
function configure(section: Record<string, string>): void {
	mkdirSync(packageDir("config"), { recursive: true });
	writeFileSync(
		join(packageDir("config"), "config.json"),
		JSON.stringify({ version: 1, sections: { "quest-workflow": section } }),
	);
}

it("stays, saying nothing, for the launcher's own start while startHost is off", async () => {
	configure({ spawnHost: "attended" });

	expect(
		await decideWith(["--start", "--orchestrate"], {
			QUEST_WORKFLOW_AUTOLOAD_ID: QUEST,
		}),
	).toEqual({ code: SPAWN_STAYS, out: "" });
});

it("stays, saying why, for the launcher's own start when startHost's host isn't listening", async () => {
	configure({ startHost: "attended" });

	const { code, out } = await decideWith(["--start"], {
		QUEST_WORKFLOW_AUTOLOAD_ID: QUEST,
	});

	expect(code).toBe(SPAWN_STAYS);
	expect(out).toMatch(
		/^quest-workflow\.startHost is attended, but no work-attended host is listening[^\n]*\n$/,
	);
});

// The launcher's Orchestrate entry passes the flag until its holder takes
// the entry out, so it is never a usage error; it changes nothing.
it("takes --orchestrate and decides the start as it does without it", async () => {
	configure({ startHost: "attended" });
	const env = { QUEST_WORKFLOW_AUTOLOAD_ID: QUEST };

	const plain = await decideWith(["--start"], env);
	const asked = await decideWith(["--start", "--orchestrate"], env);

	expect(asked).toEqual(plain);
	expect(asked.code).toBe(SPAWN_STAYS);
	expect(asked.out).toContain("no work-attended host is listening");
	expect(
		readFileSync(
			join(packageDir("state"), "quest-workflow", "launched-spawns.log"),
			"utf8",
		),
		"its record says a start, and no role",
	).not.toMatch(/orchestrat/i);
});

it("stays, saying why, with its words still waiting, when spawnHost's host isn't listening", async () => {
	const sessionId = randomUUID();
	mkdirSync(packageDir("config"), { recursive: true });
	writeFileSync(
		join(packageDir("config"), "config.json"),
		JSON.stringify({
			version: 1,
			sections: { "quest-workflow": { spawnHost: "background" } },
		}),
	);
	const words = join(packageDir("state"), "quest-workflow", "first-words");
	leaveFirstWords(sessionId, `Carry on with ${QUEST}.`, words);

	const { code, out } = await decide(sessionId, {
		QUEST_WORKFLOW_AUTOLOAD_ID: QUEST,
	});

	expect(code).toBe(SPAWN_STAYS);
	expect(out).toMatch(/^[^\n]*no work-background host is listening[^\n]*\n$/);
	expect(
		existsSync(join(words, `${sessionId}.json`)),
		"the words wait for the window's pi",
	).toBe(true);
	expect(
		readFileSync(
			join(packageDir("state"), "quest-workflow", "launched-spawns.log"),
			"utf8",
		),
	).toMatch(/stayed in its window: .* \(headless, \d+ ms\)/);
});

describe("a hypha a session holds", () => {
	/** This machine, as the decider names it where no node recorded a name. */
	const HERE = hostname().split(".")[0];
	/** What the start says while startHost's host isn't listening. */
	const NOBODY_LISTENS =
		/^quest-workflow\.startHost is attended, but no work-attended host is listening[^\n]*\n$/;
	const env = { QUEST_WORKFLOW_AUTOLOAD_ID: QUEST };
	let node: MarkingNode | undefined;

	afterEach(async () => {
		await node?.close();
		node = undefined;
	});

	/** Record `session` at the hypha's tip, run by the process `start` names. */
	function recorded(session: string, startToken?: string): void {
		const own = currentProcessIdentity();
		if (!own) throw new Error("this process can't be probed");
		const process = { ...own, ...(startToken ? { startToken } : {}) };
		// A start no process has names no boot or ticks to tell it by either.
		if (startToken) {
			delete process.bootToken;
			delete process.startTicks;
		}
		mkdirSync(join(root, "quests", QUEST), { recursive: true });
		writeFileSync(
			join(root, "quests", QUEST, "README.md"),
			[
				"---",
				`id: ${QUEST}`,
				"kind: quest",
				"parent: null",
				"status: active",
				"priority: driving",
				"rank: 1",
				"started: 2026-11-12",
				"updated: 2026-11-12",
				"sessions:",
				`  - id: ${session}`,
				"    status: active",
				"    process:",
				`      hostId: ${process.hostId}`,
				`      pid: ${process.pid}`,
				`      startToken: ${process.startToken}`,
				...(process.bootToken ? [`      bootToken: ${process.bootToken}`] : []),
				...(process.startTicks === undefined
					? []
					: [`      startTicks: ${process.startTicks}`]),
				"---",
				"# Decide",
				"",
			].join("\n"),
		);
	}

	/** Lay `session`'s presence on the hypha where the decider reads presences. */
	function present(session: string, over: Partial<Presence>): void {
		const presences = createPresences(
			join(packageDir("state"), "mesh-workflow", "presence"),
		);
		presences.publish({
			session,
			addresses: ["DECIDE"],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			at: new Date().toISOString(),
			quest: QUEST,
			...over,
		});
		presences.settle();
	}

	/**
	 * A node that holds each session in the state `held` names, answering
	 * each ask of its daemon interface under the ask's own id.
	 */
	async function nodeHolding(held: Record<string, string>): Promise<void> {
		mkdirSync(join(runtime, "mycelium"), { recursive: true });
		node = await markingNode(join(runtime, "mycelium", "work.sock"), (asked) =>
			JSON.stringify({
				id: asked.id,
				records: Object.entries(held).map(([id, state]) => ({ id, state })),
			}),
		);
	}

	it("opens nothing and says the live session its record names here, whatever startHost says", async () => {
		recorded("sess-there");
		const held = { code: 0, out: `held - ${HERE} sess-there live\n` };

		expect(await decideWith(["--start"], env), "startHost off").toEqual(held);
		configure({ startHost: "attended" });
		expect(await decideWith(["--start"], env), "startHost attended").toEqual(
			held,
		);
		expect(await decideWith(["--holder"], env), "asked only who").toEqual(held);
	});

	it("never names the session that asks as the one holding its hypha", async () => {
		recorded("sess-there");
		const held = { code: 0, out: `held - ${HERE} sess-there live\n` };

		expect(
			await decideWith(["--holder"], { ...env, PI_MESH_SESSION: "sess-there" }),
			"asked by the holder itself",
		).toEqual({ code: SPAWN_STAYS, out: "" });
		expect(
			await decideWith(["--holder"], { ...env, PI_MESH_SESSION: "sess-other" }),
			"asked by another session",
		).toEqual(held);
	});

	it("says a session running here by the address its presence signs with", async () => {
		present("sess-there", { owner: await ownerNow() });

		expect(await decideWith(["--holder"], env)).toEqual({
			code: 0,
			out: `held DECIDE ${HERE} sess-there live\n`,
		});
	});

	it("says a session on another machine by its presence, running or parked", async () => {
		configure({ startHost: "attended" });
		await nodeHolding({ "sess-far": "idle", "sess-rests": "ended" });

		present("sess-far", { machine: "kestrel" });
		expect(await decideWith(["--start"], env)).toEqual({
			code: 0,
			out: "held DECIDE kestrel sess-far live\n",
		});

		present("sess-far", { machine: "kestrel", ended: "2026-11-12T00:00:00Z" });
		present("sess-rests", { machine: "osprey", state: "parked" });
		expect(await decideWith(["--start"], env)).toEqual({
			code: 0,
			out: "held DECIDE osprey sess-rests parked\n",
		});
	});

	it("goes on as it did where the only session ended or can't be told", async () => {
		// A record whose process is gone, a presence that says it ended, and
		// one on a machine no node here answers for.
		recorded("sess-ended", "a start no process here has");
		present("sess-ended", { ended: "2026-11-12T00:00:00Z" });
		present("sess-far", { machine: "kestrel" });

		expect(await decideWith(["--holder"], env)).toEqual({
			code: SPAWN_STAYS,
			out: "",
		});
		expect(await decideWith(["--start"], env)).toEqual({
			code: SPAWN_STAYS,
			out: "",
		});
		configure({ startHost: "attended" });
		const { code, out } = await decideWith(["--start"], env);
		expect(code).toBe(SPAWN_STAYS);
		expect(out).toMatch(NOBODY_LISTENS);
	});

	it("says nothing and stays for --holder where no hypha is named or none holds it", async () => {
		const nothing = { code: SPAWN_STAYS, out: "" };

		expect(await decideWith(["--holder"], {})).toEqual(nothing);
		expect(await decideWith(["--holder"], env)).toEqual(nothing);
	});
});
