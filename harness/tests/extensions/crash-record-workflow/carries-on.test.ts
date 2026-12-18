/**
 * A held pi naming, while it runs, the command that carries its record
 * on, through the events pi emits and a node's worker socket stood in
 * for: a hold begun again starts what it was named, else what it was
 * first started with.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { namesItsRecord } from "../../../extensions/crash-record-workflow/carries-on.ts";
import crashRecord from "../../../extensions/crash-record-workflow/index.ts";
import { BEGINS_WHERE_HELD_ENV } from "../../../lib/internal/reload/begins-held.ts";
import { KEEPS_SESSIONS_ENV } from "../../../lib/internal/reload/laid.ts";
import { quietFor, until } from "../../support/until.ts";
import {
	node,
	dir as nodeDir,
	useStandInNode,
} from "../../support/worker-node.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const SEED = "say the seed";
/** As a cell is started for a hypha: by an id given it, with its seed. */
const STARTED_AS = ["--session-id", SESSION, SEED];
const CARRIES_ON = ["pi", "--session", SESSION];

// What a pi says in its machine's own log is kept here: said there, a
// run of these cases would be counted on that machine as a first pi
// named no command.
const log = vi.hoisted(() => ({ said: [] as string[] }));
vi.mock("../../../lib/internal/session/journal.ts", async (original) => {
	const real =
		await original<typeof import("../../../lib/internal/session/journal.ts")>();
	const command: typeof real.journalCommand = (level) => ({
		program: "kept-by-the-cases",
		args: [level],
	});
	const keep: typeof real.sayInJournal = (text) => {
		log.said.push(text);
	};
	return {
		...real,
		journalCommand: command,
		sayInJournal: keep,
		writeJournal: keep,
	};
});

let dir: string;
let record: string;
const argv = process.argv;

useStandInNode();

beforeEach(() => {
	log.said.length = 0;
	dir = mkdtempSync(join(tmpdir(), "carries-on-"));
	const sessions = join(dir, "agent", "sessions");
	mkdirSync(sessions, { recursive: true });
	record = join(sessions, `2026-12-16_${SESSION}.jsonl`);
	vi.stubEnv("PI_CODING_AGENT_DIR", join(dir, "agent"));
	// As a worker machine's own pi: held by its node, which keeps its
	// folder of holds to itself, and started by no other pi's command.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(nodeDir, "worker.sock"));
	vi.stubEnv(KEEPS_SESSIONS_ENV, "1");
	vi.stubEnv(BEGINS_WHERE_HELD_ENV, "1");
	for (const unset of [
		"MYCELIUM_WAKE",
		"MYCELIUM_AGAIN",
		"PI_BASH_CALL",
		"PI_SANDBOX",
		"SUBAGENT_SUPERVISOR",
		"SUBAGENT_RUN_ID",
	]) {
		vi.stubEnv(unset, undefined);
	}
});

afterEach(() => {
	process.argv = argv;
	vi.unstubAllEnvs();
	rmSync(dir, { recursive: true, force: true });
});

/**
 * A hold as its node keeps it: what it was started with, and named
 * since. Its node says the hold's own session where `own` is given,
 * as a node from before that word never does.
 */
async function held(first: readonly string[], own?: string) {
	const hold = {
		named: undefined as readonly string[] | undefined,
		asked: [] as string[],
		/** What its holder starts as its program next ends unasked. */
		begins: () => hold.named ?? first,
	};
	await node((asked) => {
		hold.asked.push(...Object.keys(asked));
		if ("HeldOwn" in asked) {
			const record = { id: "h1", command: first };
			const says = own === undefined ? record : { ...record, own_session: own };
			return [JSON.stringify({ Ok: { HeldOwn: says } })];
		}
		if ("UnnameOwn" in asked) {
			hold.named = undefined;
			return ['{"Ok":{"Unnamed":{"held":"h1"}}}'];
		}
		const naming = asked.AgainOwn as { command: string[]; at_once: boolean };
		if (naming.at_once) return ['{"Err":"named to start at once"}'];
		hold.named = naming.command;
		return ['{"Ok":{"Named":{"held":"h1"}}}'];
	});
	return hold;
}

/** The naming alone, loaded as the extension loads it, and no watch of an end. */
const namingAlone = (pi: ExtensionAPI): void =>
	namesItsRecord(pi, process.pid, undefined);

/**
 * One pi of the extension, begun with `words` after its program's name;
 * `loads` is the whole extension unless a case fires what would leave
 * its other watches armed in this process, as a quit does.
 */
function begun(
	words: readonly string[],
	loads: (pi: ExtensionAPI) => void = crashRecord,
) {
	process.argv = ["node", "pi", ...words];
	const handlers = new Map<string, Handler[]>();
	const entries: { type: string; data: Record<string, unknown> }[] = [];
	const pi = {
		events: createEventBus(),
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		appendEntry: (type: string, data: Record<string, unknown>) =>
			entries.push({ type, data }),
	};
	const ctx = {
		cwd: dir,
		hasUI: true,
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionFile: () => record,
		},
	};
	loads(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
	};
	return {
		entries,
		events: pi.events,
		fire,
		/** Its first run, which writes its record, to its end. */
		runs: async () => {
			await fire("session_start", { reason: "startup" });
			writeFileSync(record, "{}\n");
			await fire("agent_end");
		},
		/** Ends its runtime as a reload does, so nothing of it is left armed. */
		ends: () => fire("session_shutdown", { reason: "reload" }),
	};
}

describe("a held pi names the command that carries its record on", () => {
	it("begun again under the same hold, carries on its record and says its seed no second time", async () => {
		const hold = await held(["pi", ...STARTED_AS]);
		const pi = begun(STARTED_AS);

		await pi.runs();

		await until(
			"its hold is named the command that carries its record on",
			() => hold.named !== undefined,
			2_000,
		);
		expect(hold.begins()).toEqual(CARRIES_ON);
		expect(hold.begins()).not.toContain(SEED);
		await pi.ends();
	});

	it("names it at a start on a record, before any run", async () => {
		const hold = await held(["pi", ...STARTED_AS]);
		writeFileSync(record, "{}\n");
		const pi = begun(STARTED_AS);

		await pi.fire("session_start", { reason: "startup" });

		await until("its hold is named", () => hold.named !== undefined, 2_000);
		expect(hold.begins()).toEqual(CARRIES_ON);
		await pi.ends();
	});

	it.each([
		["for another's, which names for itself", "reload", crashRecord],
		["for a quit, with an ask still out", "quit", namingAlone],
	])(
		"names nothing once its runtime ended %s",
		async (_what, reason, loads) => {
			const hold = await held(["pi", ...STARTED_AS]);
			writeFileSync(record, "{}\n");
			const pi = begun(STARTED_AS, loads);

			await pi.fire("session_start", { reason: "startup" });
			await pi.fire("session_shutdown", { reason });

			await quietFor(50);
			expect(hold.begins()).toEqual(["pi", ...STARTED_AS]);
		},
	);

	it("names nothing for a sprout's first pi, whose hold's command names no session", async () => {
		const hold = await held(["pi", SEED]);
		const pi = begun([SEED]);

		await pi.runs();

		await until("its node is asked", () => hold.asked.length > 0, 2_000);
		await quietFor(10);
		expect(hold.asked).toEqual(["HeldOwn"]);
		expect(hold.begins()).toEqual(["pi", SEED]);
		expect(log.said).toHaveLength(1);
		expect(log.said[0]).toContain(
			`pi: session ${SESSION} is named no command to carry its record on, a first pi: `,
		);
		await pi.ends();
	});

	it("names a sprout's first pi where its node says its hold's own session is it", async () => {
		const hold = await held(["pi", SEED], SESSION);
		const pi = begun([SEED]);

		await pi.runs();

		await until("its hold is named", () => hold.named !== undefined, 2_000);
		expect(hold.begins()).toEqual(CARRIES_ON);
		await pi.ends();
	});

	it("names nothing before its record is written", async () => {
		const hold = await held(["pi", ...STARTED_AS]);
		const pi = begun(STARTED_AS);

		await pi.fire("session_start", { reason: "startup" });
		await quietFor(50);

		expect(hold.asked).toEqual([]);
		await pi.ends();
	});
});
