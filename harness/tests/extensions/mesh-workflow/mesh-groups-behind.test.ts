/**
 * A session asked who it works for reads the harness's own answer in
 * what mesh_groups lists: whether a person is behind it, and what says
 * so. With nothing to read it reasoned one from its node's list of
 * sessions or from how it was started, and said no person where the
 * harness, asked the same of a review to post in their name, says
 * there is one.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { steerText } from "../../../extensions/mesh-workflow/steer.ts";
import { steerFrom } from "../../../lib/mesh/steer.ts";
import { steerJudged } from "../../../lib/mesh/steer-vouch.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { TYPED_IN } from "../../support/fake-pi.ts";
import {
	dir,
	type Node,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import { startSession } from "./support/mesh.ts";

const HASH = "a".repeat(64);
const AT = 1_796_763_809_000;

/** How many times `at` was asked who asked this process's start. */
const asks = (at: Node): number =>
	at.connections.filter((on) => JSON.stringify(on.said).includes("StartedOwn"))
		.length;

/** Point this process at a node that says `start` of its start. */
async function nodeSaying(start: object): Promise<Node> {
	const at = await node(() => [
		JSON.stringify({ Ok: { StartedOwn: { held: "hold-7", ...start } } }),
	]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
	return at;
}

/** A start its node counted and kept a line of, saying `more` of it. */
const kept = (more: object = {}) => ({ by: "unknown", at: AT + 40, ...more });

/**
 * What mesh_groups lists last to a session of its own whose log holds
 * `entries`, its node saying `start` of its start where any is given,
 * and how often that node was asked. The node is there only once the
 * session is on the mesh, since it stands in for the one ask.
 */
let sessions = 0;
async function listed(
	entries: readonly unknown[] = [],
	start?: object,
): Promise<{ whole: string; last: string; asked: number }> {
	sessions += 1;
	// What a node said of a start is kept for the process: none here,
	// so no case reads another's.
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const id = `groups-behind-${sessions}`;
	const { tools } = await startSession();
	const at = start === undefined ? undefined : await nodeSaying(start);
	const answer = await tools
		.get("mesh_groups")
		?.execute("call-1", {}, undefined, undefined, {
			sessionManager: { getSessionId: () => id, getEntries: () => entries },
		});
	const whole = answer?.content[0]?.text ?? "";
	return {
		whole,
		last: whole.slice(whole.lastIndexOf("\n") + 1),
		asked: at === undefined ? 0 : asks(at),
	};
}

/** What every yes ends on: what the reading is worth. */
const WORTH =
	" This is the harness's reading, one thing it judges an act in their name by: no proof of who asked, and no word of what they asked for.";

/** What every no opens with: that it is the harness's reading, as of now. */
const NONE = "Person behind: none, as the harness reads it now.";

describe("what mesh_groups lists last, of who is behind its session", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	it("says a person is, where its log holds a line of theirs", async () => {
		const { last, asked } = await listed(TYPED_IN, kept());

		expect(last).toBe(
			`Person behind: yes. This session's log, or the one it rolled from, holds a line of theirs.${WORTH}`,
		);
		expect(asked, "asks of its node").toBe(0);
	});

	// Carried to another machine, a session runs in a hold nobody asked.
	it("says a person is, by the word its log kept of an earlier start, with no node asked", async () => {
		const { last, asked } = await listed(
			[
				{
					type: "custom",
					customType: "session-start-behind",
					data: { at: AT, words: HASH, from: "tern", surface: "launcher" },
				},
			],
			kept(),
		);

		expect(last).toBe(
			`Person behind: yes. This session's log keeps the word of the node of tern, which said they asked this session's start, from their launcher.${WORTH}`,
		);
		expect(asked, "asks of its node").toBe(0);
	});

	it("says a person is, by its node's word that they asked its start", async () => {
		const { last } = await listed(
			[],
			kept({ asked: { by: "person", at: AT, words: HASH, from: "home" } }),
		);

		expect(last).toBe(
			`Person behind: yes. The node of home says they asked this session's start.${WORTH}`,
		);
	});

	it("names the program of theirs that asked, where the node proved one", async () => {
		const { last } = await listed(
			[],
			kept({
				asked: { by: "person", at: AT, words: HASH, surface: "launcher" },
			}),
		);

		expect(last).toBe(
			`Person behind: yes. The node of this machine says they asked this session's start, from their launcher.${WORTH}`,
		);
	});

	// The command is no program they hold in hand as a launcher is,
	// so the line says what asked in the command's own name.
	it("names the sprout command where the node proved it asked", async () => {
		const { last } = await listed(
			[],
			kept({
				asked: {
					by: "person",
					at: AT,
					words: HASH,
					from: "home",
					surface: "command",
				},
			}),
		);

		expect(last).toBe(
			`Person behind: yes. The node of home says they asked this session's start, by the mycelium sprout command.${WORTH}`,
		);
	});

	// The word of the session that asked its start, which goes one
	// start and no further (sprout-hands-on.test.ts).
	it("says a person is by one start alone, where only its starter's word says so", async () => {
		const { last } = await listed(
			[],
			kept({
				asked_of: { address: "CELL42", at: AT, words: HASH, joined: 1 },
				behind: true,
			}),
		);

		expect(last).toBe(
			`Person behind: yes, by one start alone. The node of this machine says the cell CELL42 said they were behind it as it asked this session's start. That word goes no further: a session this one starts is not theirs by it.${WORTH}`,
		);
	});

	it("says no person is, where its log holds no line of theirs and its node names nobody", async () => {
		const { last, asked } = await listed([], kept());

		expect(last).toBe(
			`${NONE} Nobody is behind this session: its log holds no line of the person's, and its node says neither that they asked its start nor that the session that asked it said they were behind it.`,
		);
		expect(asked, "asks of its node").toBe(1);
	});

	// A hold its node keeps no line of answers as a start still going,
	// for good. A session's first reads wait one out; a listing asks
	// once, or each would cost three seconds and some fifteen asks.
	it("asks its node once where the node keeps no line of its start, and says the node has not said", async () => {
		const { last, asked } = await listed([], { by: "unknown" });

		expect(last).toBe(
			`${NONE} Whether a person is behind this session is not read yet: its log holds no line of theirs, and its node says its start is still going, so it has not said who asked it. A later call may read otherwise.`,
		);
		expect(asked, "asks of its node").toBe(1);
	});

	// A page's line starts the session's turn as their words, and is
	// no line of theirs for an act in their name.
	it("says no person is, where all its log holds of theirs is a line a page said", async () => {
		const talk = steerFrom(
			JSON.stringify({ text: "review morgan's change", from: "joel" }),
			"1-a.json",
		);
		if (talk === undefined) throw new Error("not a steer");
		const page = steerJudged(talk, {
			kind: "vouched",
			vouch: { surface: "page", at: AT, typed: false },
		});
		const log = [
			TYPED_IN[0],
			{
				type: "message",
				timestamp: "2026-12-16T04:19:46.000Z",
				message: { role: "user", content: steerText(page, { busy: false }) },
			},
		];

		const { last, asked } = await listed(log, kept());

		expect(last).toBe(
			`${NONE} Nobody is behind this session: its log holds no line of the person's, and its node says neither that they asked its start nor that the session that asked it said they were behind it.`,
		);
		expect(asked, "asks of its node").toBe(1);
	});

	it("says no node was asked, where it has none to ask", async () => {
		const { last } = await listed([]);

		expect(last).toBe(
			`${NONE} Nothing says a person is behind this session: its log holds no line of theirs, and no node was asked who asked its start, since this machine names no worker socket to ask one at.`,
		);
	});

	it("lists the groups above it, as before", async () => {
		const { whole, last } = await listed(TYPED_IN);

		expect(whole.indexOf("#machine"), "the groups").toBeGreaterThan(-1);
		expect(whole.indexOf(last), "below the groups").toBeGreaterThan(
			whole.indexOf("#machine"),
		);
	});
});
