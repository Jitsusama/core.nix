/**
 * A session carried on a rolled log, through real git: its arrival
 * places the rolled log and lays the whole log that came with it, or
 * names it where it has yet to land, and a later asking lays it once
 * it has, writes the arrival's record anew and says the same home.
 */

import {
	existsSync,
	readdirSync,
	readFileSync,
	realpathSync,
	renameSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalHomeOf } from "../../../../lib/internal/carry/arrival-home.ts";
import {
	type ArrivalRecord,
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { PARENT } from "../../../../lib/internal/carry/log-rolled.ts";
import type { ParentCame } from "../../../../lib/internal/carry/parent-laid.ts";
import {
	awaitsParent,
	lateParents,
	oneAtATime,
	parentLays,
} from "../../../../lib/internal/carry/parent-late.ts";
import { sessionFolderOf } from "../../../../lib/internal/quest/reopening/carried.ts";
import { arrivals, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { RECORD_ID, rolledOf } from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

const LOG = `2026-11-07_${SESSION}.jsonl`;
const CAME = Date.parse("2026-12-17T12:00:00.000Z");
const iso = (at: number) => new Date(at).toISOString();

/** A session carried with its log rolled, whatever its size. */
const carriedRolled = () =>
	carried(undefined, {
		rolls: { past: 0, roll: (parent) => rolledOf(parent, ["b"]) },
	});

/**
 * The session arrived at a home of its own, its parent taken out of
 * the handover first where it is `late`; answers what the arrival
 * said of the parent, where the log was placed, and the arrival's
 * record written as `pi-carry` writes it.
 */
async function arrived(from: string, late: boolean) {
	const parent = join(from, `${LOG}${PARENT}.gz`);
	if (late) renameSync(parent, `${parent}.crossing`);
	let came: ParentCame | undefined;
	const home = folder(made, "arriving");
	const { whole, said, store } = await arriveAt(home, from, undefined, [], {
		parentCame: (one) => {
			came = one;
		},
	});
	const cwd = realpathSync(join(home, "src", "app"));
	const placed = join(sessionFolderOf(store, cwd), LOG);
	const record = {
		at: iso(CAME),
		from: "kestrel",
		whole,
		said,
		...came,
	} as ArrivalRecord;
	recordArrival(scratchOf(from), SESSION, record);
	const lands = () => renameSync(`${parent}.crossing`, parent);
	return { came, placed, store, lands, workspaces: dirname(scratchOf(from)) };
}

/** The record of the session's arrival, as it reads now. */
const recordOf = (from: string) =>
	recordRead(scratchOf(from), SESSION) as Record<string, unknown>;

describe("a session that arrives on a rolled log", () => {
	it("is placed on that log, its record naming where the whole log is laid, with the whole log laid there", async () => {
		const { from } = await carriedRolled();
		const whole = readHandover(doneFileOf(from, SESSION));

		const { came, placed } = await arrived(from, false);

		const lines = readFileSync(placed, "utf8").trimEnd().split("\n");
		expect(lines.map((one) => JSON.parse(one).id).slice(1)).toEqual([
			"b",
			RECORD_ID,
		]);
		expect(JSON.parse(lines[2] ?? "").data.parentSession).toBe(
			`${placed}${PARENT}`,
		);
		expect(came).toEqual({
			parent: {
				...(whole?.sessionParent as object),
				place: `${placed}${PARENT}`,
			},
			parentLaid: expect.any(String),
		});
		expect(
			readFileSync(`${placed}${PARENT}`, "utf8").split("\n"),
			"the log as it stood where it left: its header and 500 lines",
		).toHaveLength(502);
	});

	it("starts without the whole log where that has yet to land, naming it and laying nothing", async () => {
		const { from } = await carriedRolled();

		const { came, placed, store, workspaces } = await arrived(from, true);

		expect(came?.parent.place).toBe(`${placed}${PARENT}`);
		expect(came?.parentLaid, "nothing is said laid").toBeUndefined();
		expect(
			readdirSync(dirname(placed)).filter((name) => name.includes(PARENT)),
			"nothing of a parent lies beside the log",
		).toEqual([]);
		expect(
			await parentLays({
				workspaces,
				session: SESSION,
				now: CAME,
				room: false,
				sessions: store,
			}),
			"an asking before it lands does nothing",
		).toBeUndefined();
	});
});

describe("the whole log that lands after its session started", () => {
	it("is laid by a later asking, which writes the arrival's record anew with when", async () => {
		const { from } = await carriedRolled();
		const { placed, store, lands, workspaces } = await arrived(from, true);
		const at = { workspaces, session: SESSION, room: false, sessions: store };
		const said = recordOf(from).said;
		lands();

		const late = await parentLays({ ...at, now: CAME + 60_000 });

		expect(late).toEqual({
			laid: true,
			bytes: expect.any(Number),
			unsaid: [],
		});
		expect(
			existsSync(`${placed}${PARENT}`),
			"the whole log is laid beside the session's file",
		).toBe(true);
		expect(recordOf(from).parentLaid).toBe(iso(CAME + 60_000));
		expect(recordOf(from).said, "the arrival's lines stay").toEqual(said);
		expect(
			awaitsParent(workspaces, SESSION, CAME + 60_000, store),
			"it is waited on no more",
		).toBeUndefined();
		expect(await parentLays({ ...at, now: CAME + 120_000 })).toBeUndefined();
	});

	it("is said home on a room, with the mark of a word owed gone once it is", async () => {
		const { from } = await carriedRolled();
		const { store, lands, workspaces } = await arrived(from, true);
		lands();

		const late = await parentLays({
			workspaces,
			session: SESSION,
			now: CAME + 60_000,
			room: true,
			sessions: store,
		});

		expect(late?.unsaid).toEqual([]);
		const home = JSON.parse(
			readFileSync(arrivalHomeOf(scratchOf(from), SESSION), "utf8"),
		);
		expect(home.parentLaid).toBe(iso(CAME + 60_000));
		expect(home.at, "when the session arrived stays its own time").toBe(
			iso(CAME),
		);
		expect(home.parent.file).toBe(`${LOG}${PARENT}.gz`);
		expect(recordOf(from).scratchOwed).toBeUndefined();
	});

	it("is not laid by a record that names a place outside pi's store, or a parent its done file doesn't", async () => {
		const { from } = await carriedRolled();
		const { store, lands, workspaces } = await arrived(from, true);
		lands();
		const record = recordOf(from) as unknown as ArrivalRecord;
		const elsewhere = join(folder(made, "elsewhere"), `${LOG}${PARENT}`);
		const naming = (parent: object) =>
			recordArrival(scratchOf(from), SESSION, {
				...record,
				parent: { ...record.parent, ...parent },
			} as ArrivalRecord);

		naming({ place: elsewhere });
		expect(awaitsParent(workspaces, SESSION, CAME, store)).toBeUndefined();
		naming({ sha256: "0".repeat(64) });
		expect(awaitsParent(workspaces, SESSION, CAME, store)).toBeUndefined();

		expect(existsSync(elsewhere), "nothing is written there").toBe(false);
	});
});

describe("a pi's look for its session's late parent", () => {
	it("asks for a laying once the parent has landed, and once", async () => {
		const { from } = await carriedRolled();
		const { store, lands, workspaces } = await arrived(from, true);
		const asked: string[] = [];
		const look = lateParents({
			workspaces: () => workspaces,
			now: () => CAME,
			lays: async (session) => {
				asked.push(session);
			},
			sessions: store,
		});

		look(SESSION);
		expect(asked, "nothing is asked before it lands").toEqual([]);
		lands();
		look(SESSION);
		look(SESSION);

		expect(asked).toEqual([SESSION]);
	});

	it("asks one laying at a time, the next once the one before ended, however it did", async () => {
		const order: string[] = [];
		let fail: (() => void) | undefined;
		const lays = oneAtATime(async (session) => {
			order.push(`began ${session}`);
			if (session === "first") {
				await new Promise<void>((_ended, failed) => {
					fail = () => failed(new Error("stopped"));
				});
			}
			order.push(`ended ${session}`);
		});

		const first = lays("first");
		const second = lays("second");
		await Promise.resolve();
		expect(order, "the second waits on the first").toEqual(["began first"]);
		fail?.();

		await expect(first).rejects.toThrow("stopped");
		await second;
		expect(order).toEqual(["began first", "began second", "ended second"]);
	});
});
