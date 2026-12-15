/**
 * A quest's scratch going with a carried session, through real git:
 * the carry packs it beside its done file and says so there, and the
 * arrival waits for it as for any file its done file names, and lays
 * it for the session it was asked for.
 */

import {
	existsSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import {
	arrivals,
	fakeClock,
	QUEST,
	SESSION,
	scratchOf,
} from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, wrote } from "./support/scratch-archive.ts";

const ARCHIVE = `${SESSION}.scratch.tar`;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** The scratch a session leaves: a lab's output, and a hidden file. */
function left(): string {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, "labs/out.txt", "ran\n");
	wrote(scratch, ".env", "TOKEN=1\n");
	return scratch;
}

/** What the done file in `from` says, as it was written. */
const doneIn = (from: string) =>
	JSON.parse(readFileSync(doneFileOf(from, SESSION), "utf8"));

/** Arrives from `from`, keeping what it was told of the scratch. */
async function arriving(from: string, clock = fakeClock()) {
	const told: ScratchLaid[] = [];
	const { whole, said } = await arriveAt(
		folder(made, "arriving"),
		from,
		clock,
		[],
		{ scratchLaid: (laid) => told.push(laid) },
	);
	return { whole, told, said };
}

describe("a quest's scratch, going with a carried session", () => {
	it("is packed beside the done file, which says what went and what stayed", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		expect(doneIn(from).scratch).toEqual({
			file: ARCHIVE,
			files: 1,
			bytes: 4,
			stayed: [{ path: ".env", why: "a hidden name" }],
		});
		expect(heldIn(join(from, ARCHIVE))).toEqual({
			labs: "/",
			"labs/out.txt": "ran\n",
		});
		expect(doneIn(from).sizes[ARCHIVE], "its own bytes are said").toBe(2560);
	});

	it("is said nowhere, and no archive written, where the carry names none or it holds nothing", async () => {
		const none = await carried();
		const empty = await carried(undefined, {
			scratch: join(folder(made, "left"), QUEST),
		});

		for (const { from } of [none, empty]) {
			expect(doneIn(from)).not.toHaveProperty("scratch");
			expect(existsSync(join(from, ARCHIVE)), "an archive").toBe(false);
		}
	});

	it("is laid where its session arrives, and the arrival is told what was", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([{ laid: true, files: 1, bytes: 4, stayed: [] }]);
		expect(readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(existsSync(join(scratchOf(from), ".env")), "laid").toBe(false);
	});

	it("is laid where its archive comes after the files its done file names", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		const clock = fakeClock((now) => {
			if (now === 3 * 60_000) renameSync(away, join(from, ARCHIVE));
		});

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([{ laid: true, files: 1, bytes: 4, stayed: [] }]);
	});

	it("is waited for as its done file sizes it, then told as not laid, the arrival still whole, where the archive never comes", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		rmSync(join(from, ARCHIVE));

		const { whole, told, said } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(said[0]).toMatchObject({
			kind: "waiting",
			lacking: [join(from, ARCHIVE)],
			owed: 2560,
		});
		expect(
			said.filter((line) => line.kind === "failed"),
			"no failure is said of an arrival that came whole",
		).toEqual([]);
		expect(told).toEqual([
			{
				laid: false,
				files: 0,
				bytes: 0,
				stayed: [{ path: ARCHIVE, why: "the archive isn't here" }],
			},
		]);
	});

	it("is told nothing of where its done file names no archive, or one under another name", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const { scratch, ...older } = done;

		writeFileSync(doneFileOf(from, SESSION), JSON.stringify(older));
		expect((await arriving(from)).told).toEqual([]);
		writeFileSync(
			doneFileOf(from, SESSION),
			JSON.stringify({ ...done, scratch: { ...scratch, file: "other.tar" } }),
		);
		expect((await arriving(from)).told).toEqual([]);
		expect(existsSync(join(scratchOf(from), "labs")), "laid").toBe(false);
	});
});
