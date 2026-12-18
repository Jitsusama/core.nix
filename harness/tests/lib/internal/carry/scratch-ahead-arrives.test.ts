/**
 * A session carried after its scratch was sent ahead, through a
 * real carry and a real arrival: the carry brings only what changed
 * since the pass its order names (lib/internal/carry/carry-away.ts),
 * and the arrival places what was sent ahead with it, counted
 * against its done file (arrival-lays.ts), at once or once its
 * archive lands (scratch-late.ts).
 *
 * On 18 December 2026 a session with a scratch of 7.1 GB took 113
 * seconds to move, 69 of them its scratch packed, sent and laid
 * after the order to carry.
 */

import { cpSync, mkdirSync, readFileSync, renameSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import {
	aheadFileOf,
	aheadNamedIn,
} from "../../../../lib/internal/carry/scratch-ahead.ts";
import { layPass } from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import {
	passAhead,
	passLanded,
} from "../../../../lib/internal/carry/scratch-ahead-packed.ts";
import { laysLate } from "../../../../lib/internal/carry/scratch-late.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, wrote } from "./support/scratch-archive.ts";
import { ARCHIVE, doneIn, leaving } from "./support/scratch-left.ts";

/** The machine the session leaves, and the one it lands on. */
const LEFT = "kestrel";
const LANDS = "osprey";

/** When an arrival ended, and five minutes on, as its archive lands. */
const CAME = Date.parse("2026-12-18T12:00:00.000Z");
const LANDED = CAME + 5 * 60_000;

/** A disk with room for any case's parts. */
const ROOMY = async () => ({ used: 1_000_000, free: 99_000_000 });

/** Every scratch here is worth a pass, whatever it holds. */
const how = { limits: { disk: ROOMY }, worth: () => true };

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, left, arriving } = leaving(made);

/**
 * A session whose scratch was sent ahead in one pass that landed
 * whole, then written to, and carried after that pass: the scratch
 * it left, the one it lands in, and its handover folder there.
 */
async function sentAhead() {
	const scratch = left();
	const landing = join(folder(made, "landing"), QUEST);
	const from = join(landing, "handover", LEFT);
	const passing = {
		scratch,
		quest: QUEST,
		session: SESSION,
		machine: LEFT,
		to: LANDS,
	};
	const wrotePass = await passAhead(passing, how);
	if (!("pass" in wrotePass)) throw new Error(JSON.stringify(wrotePass));
	const file = join(scratch, "handover", LEFT, aheadFileOf(SESSION));
	const said = aheadNamedIn(JSON.parse(readFileSync(file, "utf8")), SESSION);
	if (typeof said === "string") throw new Error(said);
	mkdirSync(join(landing, "bulk"), { recursive: true });
	cpSync(join(scratch, "bulk", LEFT), join(landing, "bulk", LEFT), {
		recursive: true,
	});
	const lands = { scratch: landing, from: LEFT, session: SESSION };
	const laid = layPass({ ...lands, said, now: CAME - 60_000 });
	if (!("pass" in laid) || !laid.whole) throw new Error(JSON.stringify(laid));
	passLanded(passing, laid.pass);
	wrote(scratch, "labs/later.txt", "ran again\n");
	const ahead = { from: LEFT, to: LANDS, pass: laid.pass };
	await carried(undefined, { scratch, ahead, into: from });
	return { scratch, landing, from };
}

/** What an arrival is told of that scratch, placed. */
const PLACED = {
	laid: true,
	files: 2,
	bytes: 14,
	stayed: [],
	counted: { files: 2, bytes: 14 },
};

/** What the scratch `landing` holds of the two files the session left. */
const landedIn = (landing: string) =>
	["labs/out.txt", "labs/later.txt"].map((path) =>
		readFileSync(join(landing, path), "utf8"),
	);

describe("a session carried after its scratch was sent ahead", () => {
	it("brings only what changed since the pass its order names", async () => {
		const { from } = await sentAhead();

		const done = doneIn(from);

		expect(done.scratch).toMatchObject({
			file: ARCHIVE,
			files: 1,
			bytes: 10,
			ahead: { after: 1, gone: [], files: 2, bytes: 14 },
		});
		expect(Object.keys(heldIn(join(from, ARCHIVE)))).toEqual([
			"labs/later.txt",
		]);
	});

	it("arrives with its scratch placed whole, and counted against its done file", async () => {
		const { landing, from } = await sentAhead();

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toMatchObject([PLACED]);
		expect(told[0]).toHaveProperty(
			"counted.sha256",
			doneIn(from).scratch.ahead.sha256,
		);
		expect(landedIn(landing)).toEqual(["ran\n", "ran again\n"]);
	});

	it("is told as not here where its archive hasn't landed, and is placed by `pi-carry lays` once it has", async () => {
		const { landing, from } = await sentAhead();
		const held = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), held);
		const workspaces = dirname(landing);
		const lays = () =>
			laysLate({ workspaces, session: SESSION, now: LANDED, room: false });

		const { whole, told } = await arriving(from);
		const [lacking] = told;
		recordArrival(landing, SESSION, {
			at: new Date(CAME).toISOString(),
			from: LEFT,
			whole,
			said: [],
			...(lacking === undefined ? {} : { scratch: lacking }),
		});
		const before = lays();
		renameSync(held, join(from, ARCHIVE));
		const late = lays();

		expect(lacking).toMatchObject({ laid: false, files: 0 });
		expect(lacking?.stayed[0]).toMatchObject({ path: ARCHIVE, needed: true });
		expect(lacking?.stayed[0]?.why).toMatch(/^the archive isn't here, /);
		expect(before, "before it lands").toEqual({ did: "awaits" });
		expect(late).toMatchObject({ did: "read", late: { laid: PLACED } });
		expect(recordRead(landing, SESSION)).toMatchObject({ scratch: PLACED });
		expect(landedIn(landing)).toEqual(["ran\n", "ran again\n"]);
	});
});
