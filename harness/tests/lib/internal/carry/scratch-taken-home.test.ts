/**
 * What a room says home once the archive a scratch came in was held
 * against the scratch and taken away: the machine its session left
 * lets go of the scratch it kept by that word alone
 * (settle-scratch.ts), so it names where the session came from and
 * the archive by its bytes and sum, once, and never over the word of
 * a later arrival.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
	wordHome,
} from "../../../../lib/internal/carry/arrival-home.ts";
import type { ArrivalRecord } from "../../../../lib/internal/carry/arrival-record.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	takenSaidHome,
	takesLaid,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { restsOn } from "../../../../lib/internal/carry/settle-scratch-rests.ts";
import { SESSION } from "./support/arriving.ts";
import {
	AFTER,
	ARCHIVE,
	CAME,
	iso,
	laidFrom,
	recorded,
	recordedAnew,
} from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** How long the arrival's steps took, as its own word home says it. */
const TIMED = { arrive: { ms: 1200, steps: { trees: 800 } } };

/**
 * A session on a room whose scratch was laid from its archive, the
 * word home saying so as the arrival said it, with how long its
 * steps took, and a taking as that room's `pi-carry lays` asks it.
 */
async function laidOnRoom() {
	const one = await laidFrom(made);
	const { workspaces, scratch } = one;
	const record = recorded(scratch) as unknown as ArrivalRecord;
	sayArrivalHome(scratch, SESSION, record, []);
	const file = arrivalHomeOf(scratch, SESSION);
	const said = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify({ ...said, timed: TIMED }));
	return {
		...one,
		file,
		word: () => JSON.parse(readFileSync(file, "utf8")),
		takes: (now = AFTER) =>
			takesLaid({ workspaces, session: SESSION, now, room: true }),
	};
}

describe("a room that took the archive a scratch came in", () => {
	it("says home where the session came from and which archive it took, by its bytes and sum", async () => {
		const one = await laidOnRoom();
		expect(one.word().scratchTaken, "before it is taken").toBeUndefined();

		const took = one.takes();

		expect(took).toMatchObject({ taken: true, unsaid: [] });
		expect(one.word()).toMatchObject({
			session: SESSION,
			at: iso(CAME),
			whole: true,
			from: "kestrel",
			scratch: { laid: true, stayed: [] },
			scratchTaken: {
				file: ARCHIVE,
				bytes: one.bytes,
				sha256: one.sha256,
				at: iso(AFTER),
			},
			timed: TIMED,
		});
	});

	it("says what the machine it left rests a letting-go on, by that machine's own judge of the carry's done file", async () => {
		const one = await laidOnRoom();
		one.takes();
		const done = readHandover(
			doneFileOf(join(one.scratch, "handover", "kestrel"), SESSION),
		);
		if (done === undefined) throw new Error("no done file crossed");

		const rests = restsOn(
			done,
			{ on: "osprey", arrival: one.word() },
			"kestrel",
		);

		expect(rests).toEqual({ on: "osprey", taken: one.word().scratchTaken });
	});

	it("says it once, since a node passes on every writing of the word", async () => {
		const one = await laidOnRoom();
		one.takes();
		utimesSync(one.file, 1_000_000_000, 1_000_000_000);

		one.takes(AFTER + 60_000);

		expect(statSync(one.file).mtimeMs, "the word wasn't written again").toBe(
			1_000_000_000_000,
		);
	});

	it("leaves the word of a later arrival as it is", async () => {
		const one = await laidOnRoom();
		const later = { session: SESSION, at: iso(AFTER), whole: true };
		writeFileSync(one.file, JSON.stringify(later));

		const took = one.takes(AFTER + 60_000);

		expect(took?.taken, "the archive went").toBe(true);
		expect(one.word()).toEqual(later);
	});

	it("writes no word where none was said, on a room or off one", async () => {
		const one = await laidFrom(made);
		const { workspaces } = one;

		const took = takesLaid({
			workspaces,
			session: SESSION,
			now: AFTER,
			room: true,
		});

		expect(took?.taken, "the archive went").toBe(true);
		expect(wordHome(one.scratch, SESSION)).toBeUndefined();
		expect(
			existsSync(arrivalHomeOf(one.scratch, SESSION)),
			"a word's file",
		).toBe(false);
	});

	it("writes no word of an archive the record names taken and not held, as one written by something else does", async () => {
		const one = await laidOnRoom();
		one.takes();
		const { scratchTaken: _taken, ...before } = one.word();
		writeFileSync(one.file, JSON.stringify(before));
		recordedAnew(one.scratch, (record) => ({
			...record,
			scratchArchive: {
				...(record.scratchArchive as object),
				sha256: "0".repeat(64),
			},
		}));

		const unsaid = takenSaidHome(one.scratch, SESSION);

		expect(unsaid).toBeUndefined();
		expect(one.word()).toEqual(before);
	});

	it("answers why, and throws nothing, where the record can't be read", async () => {
		const scratch = folder(made, "scratch");

		expect(takenSaidHome(scratch, SESSION)).toMatch(
			/^The machine it left hasn't been told the archive of its scratch was taken away here, since the same couldn't be said home: /,
		);
	});

	it("says why the word didn't go where it couldn't be put, at every asking it doesn't, and the asking after says it", async () => {
		const one = await laidOnRoom();
		const outbox = dirname(one.file);
		const before = one.word();
		const aside = folder(made, "aside");
		rmSync(one.file);
		rmSync(outbox, { recursive: true });
		writeFileSync(`${aside}/${SESSION}.arrival.json`, JSON.stringify(before));
		symlinkSync(aside, outbox);

		const took = one.takes();
		const again = one.takes(AFTER + 30_000);
		rmSync(outbox);
		mkdirSync(outbox);
		writeFileSync(one.file, JSON.stringify(before));
		const after = one.takes(AFTER + 60_000);

		const unsaid = [
			expect.stringMatching(
				/^The machine it left hasn't been told the archive of its scratch was taken away here, since the same couldn't be said home: /,
			),
		];
		expect(took?.taken, "the archive went all the same").toBe(true);
		expect(took?.unsaid).toEqual(unsaid);
		expect(again, "with no archive left to take").toEqual({ unsaid });
		expect(after, "no archive stands to take").toBeUndefined();
		expect(one.word().scratchTaken).toMatchObject({ sha256: one.sha256 });
	});
});

describe("the word home of an arrival that came whole", () => {
	it("names the machine it came from and the archive taken, where its record does", () => {
		const scratch = folder(made, "scratch");
		const at = iso(CAME);
		const taken = { file: ARCHIVE, bytes: 4096, sha256: "a".repeat(64), at };

		sayArrivalHome(
			scratch,
			SESSION,
			{ at, whole: true, said: [], from: "kestrel", scratchTaken: taken },
			[],
		);

		expect(wordHome(scratch, SESSION)).toEqual({
			session: SESSION,
			at,
			whole: true,
			from: "kestrel",
			scratchTaken: taken,
		});
	});
});
