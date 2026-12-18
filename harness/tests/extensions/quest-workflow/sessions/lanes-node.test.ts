/**
 * How this machine's nodes say sessions stand, for the sweep's pass
 * over session folders: a word that lets a folder go is said by the
 * system's own reader, at sockets the runner's check passes, and
 * counts an end only by the rules its node noted it by; anything less
 * is said why, and no node is asked. And whether the nodes answer
 * at all, asked where a pass names no session to ask them of; and
 * which sessions they know, asked the same way, for the folder no
 * record names a session for.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type NodeSight,
	nodeAnswers,
	nodeKnows,
	nodeSays,
	sayTo,
	standingSaid,
} from "../../../../extensions/quest-workflow/sessions/lanes-node.ts";
import type { Exec } from "../../../../lib/core/exec/index.ts";

const ENDED = "01a24551-25de-7528-af05-ab00eba482f1";
const LIVING = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const READER = "/run/current-system/sw/bin/mycelium";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "lanes-node-"));
	mkdirSync(join(root, "mycelium"));
	mkdirSync(join(root, "workers"));
	writeFileSync(join(root, "mycelium", "work.sock"), "");
	writeFileSync(join(root, "workers", "work-worker.sock"), "");
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

/** A sight of the machine whose reader answers `said`, and each call it was run with. */
function sight(said: unknown, over: Partial<NodeSight> = {}) {
	const calls: string[][] = [];
	const exec: Exec = async (command, args) => {
		calls.push([command, ...args]);
		return { code: 0, stdout: JSON.stringify(said), stderr: "" };
	};
	const seen: NodeSight = {
		env: { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: root },
		frees: () => undefined,
		reader: () => READER,
		workers: join(root, "workers"),
		exec,
		...over,
	};
	return { seen, calls };
}

describe("how a node's entry says a session stands", () => {
	it.each([
		{ by: ["own", "seen", "leaving"], is: "ended" },
		{ by: ["seat", "spoke"], is: "ended" },
		{ by: ["own", "seen"], is: "unknown" },
		{ by: ["seat"], is: "unknown" },
		{ by: [], is: "unknown" },
		{ by: undefined, is: "unknown" },
	])("reads an end noted by $by as $is", ({ by, is }) => {
		expect(standingSaid({ is: "ended", by })).toBe(is);
	});

	it("reads a living session as its node says it, whatever rules are noted", () => {
		expect(standingSaid({ is: "runs" })).toBe("runs");
	});

	it("reads none of an entry that stands by no word known here", () => {
		expect(standingSaid({ is: "resting" })).toBeUndefined();
	});
});

describe("the node asked how sessions stand, for a word that lets a folder go", () => {
	it("asks at the worker socket by the system's reader, the ids after a bare --", async () => {
		const { seen, calls } = sight({
			[ENDED]: { is: "ended", by: ["own", "seen", "leaving"] },
			[LIVING]: { is: "runs" },
		});

		const said = await nodeSays(seen, [ENDED, LIVING]);

		expect(typeof said === "string" ? said : [...said]).toEqual([
			[ENDED, "ended"],
			[LIVING, "runs"],
		]);
		expect(calls).toEqual([
			[
				READER,
				"stands",
				"--socket",
				join(root, "workers", "work-worker.sock"),
				"-o",
				"json",
				"--",
				ENDED,
				LIVING,
			],
		]);
	});

	it("hands its runner's check the reader, the sockets asked and the nodes' own", async () => {
		const asked: unknown[] = [];
		const { seen } = sight(
			{ [LIVING]: { is: "runs" } },
			{
				frees: (one) => {
					asked.push(one);
					return undefined;
				},
			},
		);

		await nodeSays(seen, [LIVING]);

		expect(asked).toEqual([
			{
				reader: READER,
				sockets: [join(root, "workers", "work-worker.sock")],
				own: [join(root, "mycelium", "work.sock")],
			},
		]);
	});

	it("reads an end its node noted by no rule as unknown, so the records decide", async () => {
		const { seen } = sight({ [ENDED]: { is: "ended" } });

		const said = await nodeSays(seen, [ENDED]);

		expect(typeof said === "string" ? said : said.get(ENDED)).toBe("unknown");
	});

	it("asks no node where the system's profile holds no reader", async () => {
		const { seen, calls } = sight({}, { reader: () => undefined });

		expect(await nodeSays(seen, [ENDED])).toContain(
			"one on the search path isn't asked whether a session ended",
		);
		expect(calls).toEqual([]);
	});

	it("asks no node where its runner's check says the word frees nothing", async () => {
		const { seen, calls } = sight(
			{},
			{ frees: () => "the node serving /run/other-worker.sock wasn't asked" },
		);

		expect(await nodeSays(seen, [ENDED])).toBe(
			"the node's word lets nothing go here: the node serving /run/other-worker.sock wasn't asked",
		);
		expect(calls).toEqual([]);
	});

	it("asks no node where its runner handed in no check", async () => {
		const { frees: _, ...unchecked } = sight({}).seen;

		expect(await nodeSays(unchecked, [ENDED])).toContain(
			"its runner handed in no check of how the node is asked",
		);
	});

	it("asks no node of a session a record names by what is no session's id", async () => {
		const { seen, calls } = sight({});

		expect(await nodeSays(seen, [ENDED, "--socket=/tmp/mine.sock"])).toContain(
			'a record names a session by "--socket=/tmp/mine.sock", which is no session\'s id',
		);
		expect(calls).toEqual([]);
	});

	it("reads nothing of an answer that leaves out a session asked of", async () => {
		const { seen } = sight({ [LIVING]: { is: "runs" } });

		expect(await nodeSays(seen, [LIVING, ENDED])).toContain(
			`says session ${ENDED} stands by no word known here`,
		);
	});

	// A cloud machine's timed sweep of 18 December 2026 was given no
	// realm and no runtime folder, and read every session's folder as
	// not known beside a worker socket that stood.
	it("asks the laid worker socket, telling the reader its realm, where the environment names neither realm nor runtime folder", async () => {
		const asked: unknown[] = [];
		const { seen, calls } = sight(
			{ [ENDED]: { is: "ended", by: ["seat", "spoke"] } },
			{
				// No realm is kept under this state folder either.
				env: { XDG_STATE_HOME: join(root, "state") },
				frees: (one) => {
					asked.push(one);
					return undefined;
				},
			},
		);
		const worker = join(root, "workers", "work-worker.sock");

		const said = await nodeSays(seen, [ENDED]);

		expect(typeof said === "string" ? said : [...said]).toEqual([
			[ENDED, "ended"],
		]);
		expect(calls).toEqual([
			[
				READER,
				"stands",
				"--socket",
				worker,
				"--realm=work",
				"-o",
				"json",
				"--",
				ENDED,
			],
		]);
		expect(asked).toEqual([{ reader: READER, sockets: [worker], own: [] }]);
	});

	it("says so where no node's socket stands on the machine", async () => {
		rmSync(join(root, "workers"), { recursive: true });
		rmSync(join(root, "mycelium"), { recursive: true });
		const { seen } = sight({});

		expect(await nodeSays(seen, [ENDED])).toContain(
			"no node's socket stands on this machine",
		);
	});
});

describe("whether this machine's nodes answer, asked of no session of theirs", () => {
	const NOBODY = "00000000-0000-7000-8000-000000000000";

	it("they do where each says how a session nobody bears stands, asked as any word that lets a folder go", async () => {
		const { seen, calls } = sight({ [NOBODY]: { is: "unknown" } });

		expect(await nodeAnswers(seen)).toBeUndefined();
		expect(calls).toEqual([
			[
				READER,
				"stands",
				"--socket",
				join(root, "workers", "work-worker.sock"),
				"-o",
				"json",
				"--",
				NOBODY,
			],
		]);
	});

	it("they don't where no node's socket stands on the machine", async () => {
		rmSync(join(root, "workers"), { recursive: true });
		rmSync(join(root, "mycelium"), { recursive: true });
		const { seen, calls } = sight({});

		expect(await nodeAnswers(seen)).toContain(
			"no node's socket stands on this machine",
		);
		expect(calls).toEqual([]);
	});

	it("they don't where the reader fails at a socket", async () => {
		const { seen } = sight(
			{},
			{
				exec: async () => ({ code: 64, stdout: "", stderr: "say which realm" }),
			},
		);

		expect(await nodeAnswers(seen)).toContain(
			"didn't say how sessions stand (exit 64): say which realm",
		);
	});

	it("they don't where the answer says nothing of the session asked of", async () => {
		const { seen } = sight({});

		expect(await nodeAnswers(seen)).toContain("stands by no word known here");
	});

	it("they don't where the runner's check says the word lets nothing go", async () => {
		const { seen, calls } = sight(
			{ [NOBODY]: { is: "unknown" } },
			{ frees: () => "a socket asked is no worker socket the machine laid" },
		);

		expect(await nodeAnswers(seen)).toContain("no worker socket the machine");
		expect(calls).toEqual([]);
	});
});

describe("the sessions this machine's nodes know, for a folder no record names one for", () => {
	const listing = (...ids: unknown[]) => ({
		Ok: { Sessions: ids.map((id) => ({ id, state: "idle" })) },
	});

	it("are those of a session's shape each node lists, as ended only where it lists them so, asked by the system's reader at the worker socket", async () => {
		const { seen, calls } = sight({
			Ok: {
				Sessions: [
					{ id: ENDED, state: "ended" },
					{ id: "steward", state: "idle" },
					{ id: LIVING, state: "unreachable" },
					{ id: ENDED, state: "ended" },
				],
			},
		});

		expect(await nodeKnows(seen)).toEqual([
			{ id: ENDED, ended: true },
			{ id: LIVING, ended: false },
		]);
		expect(calls).toEqual([
			[
				READER,
				"sessions",
				"--socket",
				join(root, "workers", "work-worker.sock"),
				"-o",
				"json",
			],
		]);
	});

	it("are no ended ones where a listing of the same session says anything else, or says no state at all", async () => {
		const NOBODY = "00000000-0000-7000-8000-000000000000";
		const { seen } = sight({
			Ok: {
				Sessions: [
					{ id: ENDED, state: "ended" },
					{ id: ENDED, state: "idle" },
					{ id: LIVING, state: "idle" },
					{ id: LIVING, state: "ended" },
					{ id: NOBODY },
				],
			},
		});

		expect(await nodeKnows(seen)).toEqual([
			{ id: ENDED, ended: false },
			{ id: LIVING, ended: false },
			{ id: NOBODY, ended: false },
		]);
	});

	it("are no ended ones where the node holds a session ended and its presence says parked, as it does one parked on any machine", async () => {
		const { seen } = sight({
			Ok: {
				Sessions: [
					{ id: LIVING, state: "ended", presence: { state: "parked" } },
					{ id: ENDED, state: "ended", presence: { state: "listening" } },
				],
			},
		});

		expect(await nodeKnows(seen)).toEqual([
			{ id: LIVING, ended: false },
			{ id: ENDED, ended: true },
		]);
	});

	it.each([
		["lists a session by no id", listing(ENDED, 7)],
		["lists no sessions", { Ok: {} }],
		["says it failed", { Err: "no such realm" }],
	])("aren't read where a node's answer %s", async (_, said) => {
		const { seen } = sight(said);

		expect(await nodeKnows(seen)).toContain(
			"answered what isn't read here of which sessions it knows",
		);
	});

	it("aren't read where the reader fails at a socket", async () => {
		const { seen } = sight(
			{},
			{
				exec: async () => ({ code: 64, stdout: "", stderr: "say which realm" }),
			},
		);

		expect(await nodeKnows(seen)).toContain(
			"didn't say which sessions it knows (exit 64): say which realm",
		);
	});

	it("aren't asked for where the system's profile holds no reader", async () => {
		const { seen, calls } = sight(listing(ENDED), { reader: () => undefined });

		expect(await nodeKnows(seen)).toContain("holds no node's reader");
		expect(calls).toEqual([]);
	});

	it("aren't asked for where no node's socket stands on the machine", async () => {
		rmSync(join(root, "workers"), { recursive: true });
		rmSync(join(root, "mycelium"), { recursive: true });
		const { seen, calls } = sight(listing(ENDED));

		expect(await nodeKnows(seen)).toContain(
			"no node's socket stands on this machine",
		);
		expect(calls).toEqual([]);
	});

	it("aren't asked for where the runner's check says the word lets nothing go", async () => {
		const { seen, calls } = sight(listing(ENDED), {
			frees: () => "a socket asked is no worker socket the machine laid",
		});

		expect(await nodeKnows(seen)).toContain(
			"no worker socket the machine laid",
		);
		expect(calls).toEqual([]);
	});

	it("aren't asked for where the runner handed in no check", async () => {
		const { seen, calls } = sight(listing(ENDED));
		const { frees: _, ...unchecked } = seen;

		expect(await nodeKnows(unchecked)).toContain(
			"its runner handed in no check of how the node is asked",
		);
		expect(calls).toEqual([]);
	});
});

describe("a line said to a living session through its node", () => {
	it("is sent at the worker socket, the realm left to the reader where the environment names it", async () => {
		const { seen, calls } = sight({});

		expect(await sayTo(seen, "KESTRL", "a folder of yours stands")).toBe(
			undefined,
		);
		expect(calls).toEqual([
			[
				READER,
				"send",
				"--socket",
				join(root, "workers", "work-worker.sock"),
				"--program",
				"tree-sweep",
				"--intent",
				"fyi",
				"--text",
				"a folder of yours stands",
				"@KESTRL",
			],
		]);
	});

	it("tells the reader the socket's realm where the environment names none", async () => {
		const { seen, calls } = sight(
			{},
			{ env: { XDG_STATE_HOME: join(root, "state") } },
		);

		expect(await sayTo(seen, "KESTRL", "a folder of yours stands")).toBe(
			undefined,
		);
		expect(calls[0]?.slice(0, 5)).toEqual([
			READER,
			"send",
			"--socket",
			join(root, "workers", "work-worker.sock"),
			"--realm=work",
		]);
	});
});
