/**
 * A quest made by a session a cell started says which cell it split
 * from, on its node's word.
 *
 * A lane a cell sprouts from a cloud machine is told who asked for it
 * in its first words and makes its quest by calling create, so nothing
 * wrote the split: on 16 December none of the four quests one cell
 * started that morning named the cell they came from, and the count of
 * cells started by cells could be read from no quest.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	splitAtBirth,
	splitWasSaid,
	toldBefore,
} from "../../../../extensions/quest-workflow/sessions/split-at-birth.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { installHost } from "../../../../lib/core/session/index.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	type Presence,
	presenceFileName,
} from "../../../../lib/mesh/presence.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { fakeCtx } from "../_helpers.ts";
import { buildState, fixture } from "../support/verbs.ts";

/** When the stand-in node counted the start. */
const COUNTED = Date.parse("2026-12-16T05:52:09.928Z");
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** What a node answers of a kept start its book counted toward `by`. */
const countedToward = (by: unknown, more: object = {}) =>
	JSON.stringify({
		Ok: { StartedOwn: { held: "hold-7", by, at: COUNTED, ...more } },
	});

/** When the node that relayed a start counted it, before the one that took it. */
const ASKED = COUNTED - 900;

/** An ask a cell made on osprey, as the node that took its start says it. */
const OVER = {
	by: { cell: "CELL77" },
	at: ASKED,
	words: "a".repeat(64),
	from: "osprey",
};

/**
 * What a node answers of a start it took over a relay from osprey and
 * counted toward nobody: the ask it was handed, `asked`, with `more`
 * over the answer.
 */
const relayed = (asked: unknown = OVER, more: object = {}) =>
	countedToward("unknown", { asked, relayed_from: "osprey", ...more });

/** What a quest's README says under the front matter key `key`, or nothing. */
const saidIn = (path: string, key: string) =>
	new RegExp(`^${key}: "?([^"\\n]+)"?$`, "mu").exec(
		readFileSync(path, "utf8"),
	)?.[1];

/** Where this machine keeps the presences its mesh holds. */
const presenceDir = () => join(stateDir("mesh-workflow"), "presence");

/** A time `ms` before the start was counted, as a presence keeps one. */
const ago = (ms: number) => new Date(COUNTED - ms).toISOString();

/**
 * Lay the presence of a session that signs as `cell`, last told the
 * signs at `toldAt`, where this machine's mesh keeps presences.
 */
function present(session: string, cell: string, toldAt?: string): void {
	mkdirSync(presenceDir(), { recursive: true });
	writeFileSync(
		join(presenceDir(), presenceFileName(session)),
		JSON.stringify({
			session,
			addresses: [cell],
			groups: [],
			machine: "kestrel",
			at: ago(MINUTE),
			...(toldAt ? { outgrown: { toldAt, signs: ["summarizing"] } } : {}),
		}),
	);
}

/** The cell a quest's README says it split from, or nothing. */
const splitFromIn = (path: string) =>
	/^split-from: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** A session's pi and the context its calls get, whose branch is its log. */
const session = () => {
	const pi = fakePi();
	const ctx = fakeCtx(fixture.root);
	Object.assign(ctx.sessionManager, {
		getBranch: () =>
			pi.recorded.entries.map((entry) => ({ type: "custom", ...entry })),
	});
	return { pi, ctx };
};

/**
 * Make a quest titled `title` in `state`, answering its README's path:
 * in the session `in`, or in one that has done nothing yet.
 */
const made = async (
	state: ReturnType<typeof buildState>,
	title: string,
	{ pi, ctx } = session(),
) => {
	const result = await handle(state, pi, ctx, { action: "create", title });
	if (!result.ok) throw new Error(result.guidance);
	return (result.details as { path: string }).path;
};

describe("a quest made by a session a cell started", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
		rmSync(presenceDir(), { recursive: true, force: true });
	});
	/** Name the stand-in node as this session's own. */
	const onARoom = () =>
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));

	it("says the cell its node counted the start toward as the one it split from", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBe("CELL42");
		// Asked twice, each on a connection of its own: of the cell it
		// split from, and of who asked for it (cell-asked-at-birth.ts).
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
			[{ StartedOwn: {} }],
		]);
	});

	// The first quest a started session makes is the start's work. One
	// it makes with that quest loaded is its own work's, and splits
	// from no cell by this.
	it("says none for a quest made with another loaded, and doesn't ask", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const state = buildState();
		await made(state, "Calm Water");
		const asked = heard.connections.length;

		const second = await made(state, "Still Water");

		expect(splitFromIn(second)).toBeUndefined();
		expect(heard.connections.length, "asked for the first alone").toBe(asked);
	});

	// A start is one start: a quest made once the first was let go
	// would count it again, for as long as its hold stands.
	it("says none for a quest made after the first was let go, and doesn't ask", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const state = buildState();
		const mine = session();
		await made(state, "Calm Water", mine);
		await handle(state, mine.pi, mine.ctx, { action: "unload" });
		const asked = heard.connections.length;

		const second = await made(state, "Still Water", mine);

		expect(splitFromIn(second)).toBeUndefined();
		expect(saidIn(second, "split-at"), "one start, said once").toBeUndefined();
		// Who asked for a quest is asked of the node at each making with
		// none loaded (verbs/seal-asked.ts); the split is asked no more.
		expect(
			heard.connections.length - asked,
			"asked who asked for it, and of the split no more",
		).toBe(1);
	});

	// That it was said is kept once the quest is written: a create
	// refused after the node answered said nothing to anybody.
	it("says it again where the quest it was first said for was never written", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const { pi, ctx } = session();
		const first = await splitAtBirth(undefined, ctx);

		const again = await splitAtBirth(undefined, ctx);
		splitWasSaid(pi, again);
		const after = await splitAtBirth(undefined, ctx);

		expect([first, again, after]).toEqual([
			{ "split-from": "CELL42", "split-at": "2026-12-16T05:52:09.928Z" },
			{ "split-from": "CELL42", "split-at": "2026-12-16T05:52:09.928Z" },
			{},
		]);
		expect(heard.connections.length, "asked until it was kept").toBe(2);
	});

	it("keeps nothing said where the quest says no cell it split from", async () => {
		const { pi } = session();

		splitWasSaid(pi, { budget: "calm" });

		expect(pi.recorded.entries).toEqual([]);
	});

	it("says it for a later quest where the node named no cell for the first", async () => {
		onARoom();
		// The node is asked more than once as a quest is made, so what it
		// answers turns on which quest is being made, not on a count.
		let by: unknown = "unknown";
		await node(() => [countedToward(by)]);
		const state = buildState();
		const mine = session();
		await made(state, "Calm Water", mine);
		await handle(state, mine.pi, mine.ctx, { action: "unload" });
		by = { cell: "CELL42" };

		expect(splitFromIn(await made(state, "Still Water", mine))).toBe("CELL42");
	});

	it.each([
		["counted the start toward nobody it may name", countedToward("unknown")],
		[
			"names a cell whose address could be none",
			countedToward({ cell: "A B" }),
		],
		["refuses the ask", '{"Err":"not an ask of the worker socket"}'],
	])(
		"says none where its node %s, and is made all the same",
		async (_why, answer) => {
			onARoom();
			await node(() => [answer]);

			const readme = await made(buildState(), "Calm Water");

			expect(splitFromIn(readme)).toBeUndefined();
			expect(readFileSync(readme, "utf8")).toContain("# Calm Water");
		},
	);

	// A cell that starts a lane on another machine is counted toward
	// nobody where the lane lands: on 17 December ten of ten such
	// hyphae on one machine named their asker and no cell they split
	// from, so the day's count of splits missed each of them.
	it("says the cell a relayed ask names, where its node counted the start toward nobody", async () => {
		onARoom();
		await node(() => [relayed()]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBe("CELL77");
		expect(saidIn(readme, "asker"), "the one cell in both").toBe("CELL77");
		expect(saidIn(readme, "split-at"), "as the node that counted it").toBe(
			new Date(ASKED).toISOString(),
		);
		expect(saidIn(readme, "split-told"), "no telling here").toBeUndefined();
	});

	it("keeps that a relayed start's split was said, and says it once", async () => {
		onARoom();
		await node(() => [relayed()]);
		const state = buildState();
		const mine = session();
		await made(state, "Calm Water", mine);
		await handle(state, mine.pi, mine.ctx, { action: "unload" });

		const second = await made(state, "Still Water", mine);

		expect(splitFromIn(second)).toBeUndefined();
	});

	it("says the cell the start was counted toward before one a relayed ask names", async () => {
		onARoom();
		await node(() => [
			countedToward(
				{ cell: "CELL42" },
				{ asked: OVER, relayed_from: "osprey" },
			),
		]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBe("CELL42");
		expect(saidIn(readme, "split-at")).toBe("2026-12-16T05:52:09.928Z");
	});

	// The same reading the hypha's asker is named by, so the two
	// records never name different cells, and none where it names none.
	it.each([
		["names no machine that relayed the start", { relayed_from: undefined }],
		[
			"names another machine as the one that relayed it",
			{ relayed_from: "tern" },
		],
		[
			"names no machine its ask came from",
			{ asked: { ...OVER, from: undefined } },
		],
		[
			"names the asking cell by what is no session's address",
			{ asked: { ...OVER, by: { cell: "ABC" } } },
		],
		[
			"names the asking cell by the person's own name",
			{ asked: { ...OVER, by: { cell: "person" } } },
		],
		[
			"says the person asked over that relay",
			{ asked: { ...OVER, by: "person" } },
		],
	])(
		"says none, and no asker, where a node that counted the start toward nobody %s",
		async (_why, more) => {
			onARoom();
			await node(() => [relayed(OVER, more)]);

			const readme = await made(buildState(), "Calm Water");

			expect(splitFromIn(readme)).toBeUndefined();
			expect(saidIn(readme, "split-at")).toBeUndefined();
			expect(saidIn(readme, "asker")).toBeUndefined();
		},
	);

	it.each([
		["says none", undefined],
		["says a word", "now"],
		["says one before any clock", 0],
		["says one no date holds", 9e15],
	])(
		"says the relayed cell and no time where the ask %s for when it was counted",
		async (_why, at) => {
			onARoom();
			await node(() => [relayed({ ...OVER, at })]);
			present("the-maker", "CELL77", ago(MINUTE));

			const readme = await made(buildState(), "Calm Water");

			expect(splitFromIn(readme)).toBe("CELL77");
			expect(saidIn(readme, "split-at")).toBeUndefined();
			expect(saidIn(readme, "split-told")).toBeUndefined();
		},
	);

	// The presence of a cell on another machine is mostly not held
	// where its lane lands; where it is, the telling is read as for a
	// start counted here, and no further.
	it("says the telling a relayed start came after, where this machine holds the cell's presence", async () => {
		onARoom();
		await node(() => [relayed()]);
		present("the-maker", "CELL77", ago(12 * MINUTE));

		const readme = await made(buildState(), "Calm Water");

		expect(saidIn(readme, "split-told")).toBe(ago(12 * MINUTE));
	});

	it.each([
		["the asking session said the person is behind it", { behind: true }],
		["the cell said the person typed a line", { typed: { at: ASKED } }],
	])(
		"says no telling of a relayed start where %s, and the cell and the time all the same",
		async (_why, more) => {
			onARoom();
			await node(() => [relayed(OVER, more)]);
			present("the-maker", "CELL77", ago(12 * MINUTE));

			const readme = await made(buildState(), "Calm Water");

			expect(saidIn(readme, "split-told")).toBeUndefined();
			expect(splitFromIn(readme)).toBe("CELL77");
			expect(saidIn(readme, "split-at")).toBe(new Date(ASKED).toISOString());
		},
	);

	it("says none where no node answers, and is made all the same", async () => {
		onARoom();

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBeUndefined();
		expect(readFileSync(readme, "utf8")).toContain("# Calm Water");
	});

	it("asks nothing on a machine that names no worker socket", async () => {
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBeUndefined();
		expect(heard.connections).toEqual([]);
	});

	// Home keeps every hypha, so the day's count of cells a cell started
	// is read from when each start was counted, as its node says.
	it("says when its node counted the start, as a time with its zone", async () => {
		onARoom();
		await node(() => [countedToward({ cell: "CELL42" })]);

		const readme = await made(buildState(), "Calm Water");

		expect(saidIn(readme, "split-at")).toBe("2026-12-16T05:52:09.928Z");
		expect(saidIn(readme, "split-told"), "no telling here").toBeUndefined();
	});

	it("says no time where its node counted the start at none, and the cell all the same", async () => {
		onARoom();
		await node(() => [countedToward({ cell: "CELL42" }, { at: "now" })]);
		present("the-maker", "CELL42", ago(MINUTE));

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBe("CELL42");
		expect(saidIn(readme, "split-at")).toBeUndefined();
		expect(saidIn(readme, "split-told")).toBeUndefined();
	});

	// The telling is kept on the machine of the cell that was told. Its
	// presence crosses every link whole, so the cell it starts reads it
	// where it runs and its hypha carries it home.
	it("says the telling the start came after, as the presence of the cell it split from says it here", async () => {
		onARoom();
		await node(() => [countedToward({ cell: "CELL42" })]);
		present("the-maker", "CELL42", ago(12 * MINUTE));
		present("another", "CELL77", ago(MINUTE));

		const readme = await made(buildState(), "Calm Water");

		expect(saidIn(readme, "split-told")).toBe(ago(12 * MINUTE));
		expect(saidIn(readme, "split-at")).toBe("2026-12-16T05:52:09.928Z");
		expect(splitFromIn(readme)).toBe("CELL42");
	});

	it.each([
		["the cell it split from was never told", () => present("m", "CELL42")],
		["only another cell was told", () => present("m", "CELL77", ago(HOUR))],
		[
			"the cell was told only after the start",
			() => present("m", "CELL42", ago(-MINUTE)),
		],
		[
			"the telling is more than a day before the start",
			() => present("m", "CELL42", ago(24 * HOUR + 1)),
		],
		["this machine holds no presence at all", () => {}],
	])("says no telling where %s", async (_why, laid) => {
		onARoom();
		await node(() => [countedToward({ cell: "CELL42" })]);
		laid();

		const readme = await made(buildState(), "Calm Water");

		expect(saidIn(readme, "split-told")).toBeUndefined();
		expect(saidIn(readme, "split-at")).toBe("2026-12-16T05:52:09.928Z");
	});

	// The count is of cells started with nobody's word: one the person
	// asked, or stands behind, came after a telling only by chance.
	it.each([
		[
			"the node says the person asked the start",
			{ asked: { by: "person", at: COUNTED, words: "a".repeat(64) } },
		],
		["the asking session said the person is behind it", { behind: true }],
		["the cell said the person typed a line", { typed: { at: COUNTED } }],
	])(
		"says no telling where %s, and the cell and the time all the same",
		async (_why, more) => {
			onARoom();
			await node(() => [countedToward({ cell: "CELL42" }, more)]);
			present("the-maker", "CELL42", ago(MINUTE));

			const readme = await made(buildState(), "Calm Water");

			expect(saidIn(readme, "split-told")).toBeUndefined();
			expect(splitFromIn(readme)).toBe("CELL42");
			expect(saidIn(readme, "split-at")).toBe("2026-12-16T05:52:09.928Z");
		},
	);

	it("is made with what its node said where the presences can't be read", async () => {
		onARoom();
		await node(() => [countedToward({ cell: "CELL42" })]);
		const unread = () => Promise.reject(new Error("no such folder"));

		const { ctx } = session();

		const said = await splitAtBirth(undefined, ctx, process.env, unread);

		expect(said).toEqual({
			"split-from": "CELL42",
			"split-at": "2026-12-16T05:52:09.928Z",
		});
	});

	// A host's node speaks of the host's own start, and of no
	// conversation's it runs.
	it("asks nothing in a conversation a host runs", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const leave = installHost({} as Parameters<typeof installHost>[0]);

		try {
			const { ctx } = session();
			expect(await splitAtBirth(undefined, ctx)).toEqual({});
			expect(heard.connections).toEqual([]);
		} finally {
			leave();
		}
	});
});

describe("the telling a start came after, among the presences a machine holds", () => {
	/** What a presence signing as `addresses`, last told at `toldAt`, says of it. */
	const told = (
		addresses: string[],
		toldAt?: string,
	): Pick<Presence, "addresses" | "outgrown"> => ({
		addresses,
		...(toldAt ? { outgrown: { toldAt, signs: ["waited-on" as const] } } : {}),
	});

	// A cell's address outlives its sessions: an ended session's presence
	// and the one that carried on both sign with it.
	it("is the newest no later than the start, of every session that signs as the cell", () => {
		const presences = [
			told(["CELL42", "AAAA1111"], ago(9 * HOUR)),
			told(["CELL42", "BBBB2222"], ago(2 * HOUR)),
			told(["CELL42", "CCCC3333"], ago(-HOUR)),
			told(["CELL42", "DDDD4444"]),
			told(["CELL77"], ago(MINUTE)),
		];

		expect(toldBefore(presences, "CELL42", COUNTED)).toBe(ago(2 * HOUR));
	});

	it("is one told at the very time of the start, and one a day before it", () => {
		expect(toldBefore([told(["CELL42"], ago(0))], "CELL42", COUNTED)).toBe(
			ago(0),
		);
		expect(
			toldBefore([told(["CELL42"], ago(24 * HOUR))], "CELL42", COUNTED),
		).toBe(ago(24 * HOUR));
	});

	it("is none where no presence signs as the cell", () => {
		expect(
			toldBefore([told(["CELL77"], ago(MINUTE))], "CELL42", COUNTED),
		).toBeUndefined();
	});
});
