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
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
	wordHome,
} from "../../../../lib/internal/carry/arrival-home.ts";
import type { ArrivalRecord } from "../../../../lib/internal/carry/arrival-record.ts";
import { takesLaid } from "../../../../lib/internal/carry/scratch-taken.ts";
import { SESSION } from "./support/arriving.ts";
import {
	AFTER,
	ARCHIVE,
	CAME,
	iso,
	laidFrom,
	recorded,
} from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A session on a room whose scratch was laid from its archive, the
 * word home saying so as the laying said it, and a taking as that
 * room's `pi-carry lays` asks it.
 */
async function laidOnRoom() {
	const one = await laidFrom(made);
	const { workspaces, scratch } = one;
	const record = recorded(scratch) as unknown as ArrivalRecord;
	sayArrivalHome(scratch, SESSION, record, []);
	const file = arrivalHomeOf(scratch, SESSION);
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
		});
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

	it("writes no word where none was said, as on a machine that isn't a room", async () => {
		const one = await laidFrom(made);

		const took = one.takes();

		expect(took?.taken, "the archive went").toBe(true);
		expect(wordHome(one.scratch, SESSION)).toBeUndefined();
		expect(
			existsSync(arrivalHomeOf(one.scratch, SESSION)),
			"a word's file",
		).toBe(false);
	});

	it("says why the word didn't go where it couldn't be put, and the asking after says it", async () => {
		const one = await laidOnRoom();
		const outbox = dirname(one.file);
		const before = one.word();
		const aside = folder(made, "aside");
		rmSync(one.file);
		rmSync(outbox, { recursive: true });
		writeFileSync(`${aside}/${SESSION}.arrival.json`, JSON.stringify(before));
		symlinkSync(aside, outbox);

		const took = one.takes();
		rmSync(outbox);
		mkdirSync(outbox);
		writeFileSync(one.file, JSON.stringify(before));
		const after = one.takes(AFTER + 60_000);

		expect(took?.taken, "the archive went all the same").toBe(true);
		expect(took?.unsaid).toEqual([
			expect.stringMatching(
				/^The machine it left hasn't been told the archive of its scratch was taken away here, since the same couldn't be said home: /,
			),
		]);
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
