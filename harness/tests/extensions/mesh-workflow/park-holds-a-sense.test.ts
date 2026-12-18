/**
 * The idle clock parks no session on a worker machine that holds a
 * sense that moves while what it watches is open: its node wakes a
 * parked session there at each move, and each such wake is a turn
 * nothing asked for. A sense that moves only as a change ends wakes
 * it once, for the word it rests on, so it holds no park where its
 * node says a build that wakes a session parked by its own ask for
 * what it senses: on an older one the change ended unheard. Its person's own Park, and any park off a worker machine,
 * goes as before.
 */
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PARK_ASK } from "../../../lib/internal/session/park.ts";
import { SENSES_WAKE_SINCE } from "../../../lib/mesh/node-wakes.ts";
import type { Sense } from "../../../lib/mesh/sense.ts";
import { SENSES_KEPT, sensesToKeep } from "../../../lib/mesh/senses-kept.ts";
import { noNode, session, startSession } from "./support/mesh.ts";

/** A sense the session said before this start. */
const SAID: Sense = {
	id: "sense@2026-12-09T17:00:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:00:00.000Z",
	said: "changes/git.example/jsama/tern/12 on=state",
};

/** A sense that moves only as its change is merged or closed. */
const ENDS: Sense = {
	id: "sense@2026-12-09T17:05:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:05:00.000Z",
	said: "changes/git.example/jsama/tern/14 on=state state=merged,closed",
};

/** A log that keeps `senses`, so the session's presence holds them. */
const sensing = (...senses: Sense[]) => [
	{
		type: "custom",
		customType: SENSES_KEPT,
		data: sensesToKeep(senses, "elsewhere"),
	},
];

const SENSING = sensing(SAID);

/** What a park asked now is refused for. */
const refusals = (
	emit: (channel: string, data: unknown) => void,
	more: object = {},
) => {
	const ask = { session, refusals: [] as string[], ...more };
	emit(PARK_ASK, ask);
	return ask.refusals;
};

/**
 * A session started on `branch`, once it has read what it missed: a
 * start counts as hearing, which refuses a park by itself.
 */
async function started(branch: unknown[] = []) {
	const { emit } = await startSession(noNode(), {}, branch);
	await vi.waitFor(() => expect(refusals(emit)).toEqual([]));
	return emit;
}

/** Where the node's program of a case stands, first on the path. */
let programs: string;

/**
 * Have this machine's node say `revision` as its build: the session
 * asks `mycelium` by name, so one that prints the row stands first on
 * the path. With none said it ends 1, as a node that refuses the ask.
 */
function nodeSays(revision?: number): void {
	const row = JSON.stringify({
		Ok: { Machine: { name: "kestrel", revision } },
	});
	const body = revision === undefined ? "exit 1" : `printf '%s' '${row}'`;
	const program = join(programs, "mycelium");
	writeFileSync(program, `#!/bin/sh\n${body}\n`);
	chmodSync(program, 0o755);
}

beforeEach(() => {
	programs = mkdtempSync(join(tmpdir(), "park-holds-a-sense-"));
	vi.stubEnv("PATH", `${programs}${delimiter}${process.env.PATH ?? ""}`);
	nodeSays(SENSES_WAKE_SINCE);
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(programs, { recursive: true, force: true });
});

describe("a park asked of a session that holds a sense", () => {
	it("is refused where the idle clock asks it on a worker machine, naming the sense, and goes where its person asks", async () => {
		const emit = await started(SENSING);

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${SAID.said}), and parked on a worker machine each move of what it senses would wake it for a turn`,
		]);
		expect(refusals(emit), "its person's Park, or off one").toEqual([]);
	});

	it("goes on a worker machine where it holds none", async () => {
		const emit = await started();

		expect(refusals(emit, { clockOnWorker: true })).toEqual([]);
	});

	it("goes on a worker machine where each sense it holds moves only as a change ends and its node wakes a parked session for what it senses", async () => {
		const emit = await started(sensing(ENDS));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([]);
	});

	it("is refused for such a sense where its node is a build from before it woke one for them, and goes where its person asks", async () => {
		nodeSays(SENSES_WAKE_SINCE - 1);
		const emit = await started(sensing(ENDS));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${ENDS.said}), and its worker machine's node is a build from before it woke a parked session for what it senses, so what it rests on would move unheard`,
		]);
		expect(refusals(emit), "its person's Park").toEqual([]);
	});

	it("is refused for such a sense where its node doesn't say its build", async () => {
		nodeSays();
		const emit = await started(sensing(ENDS));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${ENDS.said}), and its node didn't say what build it runs (exit 1), so nothing shows it would wake a parked session for what it senses`,
		]);
	});

	it("is refused for the one sense of several that moves while its change is open", async () => {
		const emit = await started(sensing(ENDS, SAID));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${SAID.said}), and parked on a worker machine each move of what it senses would wake it for a turn`,
		]);
	});
});
