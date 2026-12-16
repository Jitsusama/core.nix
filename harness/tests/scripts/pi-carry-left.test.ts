/**
 * pi-carry left: whether each session this machine holds left it by a
 * carry, a JSON line a session, for whoever would stop the machine. A
 * machine stopped while a carry from it is under way, or before the
 * machine it went to holds the session, loses that session, and what
 * says which is so lies in the carry's own records here, which only
 * this harness reads.
 */

import { chmodSync, mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { handoverOf } from "../../lib/internal/carry/handover.ts";
import { staged } from "../../lib/internal/carry/stage.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { linesOf, machineIn, piCarrySaid } from "./support/carry-machines.ts";

const QUEST = "QEST-20261107-CARRY7";
const STAYED = "01a19111-left-stayed";
const WENT = "01a19111-left-went";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine with a session store, and the scratch root its quests share. */
function machine() {
	const cache = folder(made, "cache");
	const one = machineIn(made, "skiff", cache);
	const workspaces = join(cache, "pi", "agentic-harness.pi", "quest-workspace");
	mkdirSync(join(workspaces, QUEST), { recursive: true });
	const into = handoverOf(workspaces, QUEST, thisMachine(one.env));
	return { ...one, workspaces, into };
}

/** The log pi keeps of `session` on the machine whose home is `home`. */
function logOf(home: string, session: string): string {
	const lies = join(home, ".pi", "agent", "sessions", "--src-app--");
	mkdirSync(lies, { recursive: true });
	const log = join(lies, `2026-11-07T20-00-00-000Z_${session}.jsonl`);
	writeFileSync(log, `${JSON.stringify({ type: "session", id: session })}\n`);
	// Older than any carry of it, as a log a carry closed is.
	utimesSync(log, 1, 1);
	return log;
}

/** The done file a carry of `session` from this machine wrote into `into`. */
function done(into: string, session: string): { file: string; at: string } {
	mkdirSync(into, { recursive: true });
	const file = join(into, `${session}.done.json`);
	const at = new Date().toISOString();
	writeFileSync(
		file,
		JSON.stringify({ session, quest: QUEST, cwd: "~", trees: [], at }),
	);
	return { file, at };
}

/** What the worker `worker` said home of `session`'s arrival there. */
function saidHome(
	workspaces: string,
	worker: string,
	session: string,
	word: Record<string, unknown>,
): void {
	const outbox = join(workspaces, QUEST, `outbox.from-${worker}`);
	mkdirSync(outbox, { recursive: true });
	writeFileSync(
		join(outbox, `${session}.arrival.json`),
		JSON.stringify({ session, at: new Date().toISOString(), ...word }),
	);
}

describe("pi-carry left", () => {
	it("says no of a session that never left, and flight of one whose done file stands", async () => {
		const one = machine();
		logOf(one.home, STAYED);
		logOf(one.home, WENT);
		done(one.into, WENT);

		const said = await piCarrySaid(one.env, "left");

		expect(said.stderr).toBe("");
		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{ session: STAYED, left: "no", why: "it was never carried from here" },
			{
				session: WENT,
				left: "flight",
				quests: [QUEST],
				at: expect.stringMatching(/^\d{4}-\d\d-\d\dT[\d:.]+Z$/),
			},
		]);
	});

	it("says yes, and where, once a machine's word here says it arrived whole", async () => {
		const one = machine();
		logOf(one.home, WENT);
		done(one.into, WENT);
		saidHome(one.workspaces, "tern", WENT, { whole: true });

		const said = await piCarrySaid(one.env, "left", "--session", WENT);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{
				session: WENT,
				left: "yes",
				quests: [QUEST],
				at: expect.any(String),
				to: "tern",
			},
		]);
	});

	it("stays in flight where a machine's word says its arrival didn't come whole", async () => {
		const one = machine();
		logOf(one.home, WENT);
		done(one.into, WENT);
		saidHome(one.workspaces, "tern", WENT, { whole: false, why: "no room" });

		const said = await piCarrySaid(one.env, "left", "--session", WENT);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{
				session: WENT,
				left: "flight",
				quests: [QUEST],
				at: expect.any(String),
			},
		]);
	});

	// Its arrival is still pulling its files across from here.
	it("stays in flight, and says where, while a machine's word says its arrival is under way", async () => {
		const one = machine();
		logOf(one.home, WENT);
		done(one.into, WENT);
		saidHome(one.workspaces, "tern", WENT, { arriving: true });

		const said = await piCarrySaid(one.env, "left", "--session", WENT);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{
				session: WENT,
				left: "flight",
				quests: [QUEST],
				at: expect.any(String),
				to: "tern",
			},
		]);
	});

	// The machine it went to has closed it and carried it back: until
	// its arrival here is recorded, this machine holds the copy on its way.
	it("stays in flight where a newer done file of it from another machine lies here", async () => {
		const one = machine();
		logOf(one.home, WENT);
		const went = done(one.into, WENT);
		saidHome(one.workspaces, "tern", WENT, { whole: true });
		const back = done(handoverOf(one.workspaces, QUEST, "tern"), WENT);
		const later = Date.parse(went.at) / 1000 + 5;
		utimesSync(back.file, later, later);

		const said = await piCarrySaid(one.env, "left", "--session", WENT);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{
				session: WENT,
				left: "flight",
				quests: [QUEST],
				at: expect.any(String),
			},
		]);
	});

	it("says carrying of a session whose carry is staged here and has written no done file", async () => {
		const one = machine();
		logOf(one.home, WENT);
		mkdirSync(one.into, { recursive: true });

		const said = await staged(one.into, WENT, () =>
			piCarrySaid(one.env, "left"),
		);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{ session: WENT, left: "carrying", quests: [QUEST] },
		]);
	});

	it("says no of a session nothing here names, when asked of it alone", async () => {
		const one = machine();

		const said = await piCarrySaid(one.env, "left", "--session", STAYED);

		expect(said.code).toBe(0);
		expect(linesOf(said.stdout)).toEqual([
			{ session: STAYED, left: "no", why: "nothing of it is here" },
		]);
	});

	// Read as not there, its done file would have the session read as
	// never carried, and a machine stopped on that word loses nothing
	// it knows of; so it gets no line, and the others stand.
	it("gives no line for a session whose done file can't be read, says why, and fails", async () => {
		const one = machine();
		logOf(one.home, STAYED);
		logOf(one.home, WENT);
		chmodSync(done(one.into, WENT).file, 0o000);

		const said = await piCarrySaid(one.env, "left");

		expect(said.code).toBe(1);
		expect(linesOf(said.stdout)).toEqual([
			{ session: STAYED, left: "no", why: "it was never carried from here" },
		]);
		expect(said.stderr).toContain(`pi-carry: ${WENT}: `);
		expect(said.stderr).toContain("can't be read");
	});

	it.each([
		["a quest", [QUEST]],
		["a machine", ["--to", "tern"]],
		["a session that is no id", ["--session", "../elsewhere"]],
	])("is asked wrongly with %s, saying how to ask", async (_what, words) => {
		const one = machine();

		const said = await piCarrySaid(one.env, "left", ...words);

		expect(said.code).toBe(64);
		expect(linesOf(said.stdout)).toEqual([
			{
				kind: "failed",
				why: "Say it alone, or of one session: pi-carry left [--session <id>].",
			},
		]);
	});
});
