/**
 * The mark a cell keeps of a want whose units it holds no digest of.
 *
 * With no digest kept, a record that names nothing as changed is word
 * only to a cell whose mark of the want said nothing yet. A node that
 * starts again takes each sense anew, told nothing, before its readers
 * read again; a wait laid in that moment marked the want as saying
 * nothing, so the telling that came next, holding what the cell had
 * read, ended it. A process that took a newer harness up by a reload
 * held marks and no digest, and the steward's waits ended so three
 * times in five minutes after its laptop's node started again
 * (17 December 2026).
 */

import { describe, expect, it } from "vitest";
import {
	type Reading,
	readNow,
} from "../../../extensions/mesh-workflow/tools/sense-carried.ts";
import { markOf, type Sensed } from "../../../lib/mesh/sensed.ts";

const UNIT = "slack/example/channels/C0EXAMPLE1/1796840136.701459";
const WANT = "sense@2026-12-13T23:45:46.472Z";

/** The want's record at `seq`, telling its unit as it stands, or nothing. */
function record(seq: number, at?: string): Sensed {
	const fields = { latest: ["1797038133.811659"], replies: ["30"] };
	const one = { unit: UNIT, changed: [], fields };
	const told = at === undefined ? [] : [{ ...one, at }];
	return {
		want: WANT,
		said: `${UNIT} on=latest,replies`,
		state: "taken",
		seq,
		told,
		unread: 0,
	};
}

/** A reading that marked the want as `read` stood, keeping no digest of it. */
function markedOnly(read: Sensed): Reading {
	return { own: new Set([WANT]), seen: { [WANT]: markOf(read) } };
}

describe("a want marked as said, with no digest of its units", () => {
	it("is still marked as said when its node takes it anew, telling nothing", () => {
		const reading = markedOnly(record(100, "2026-12-15T22:36:01Z"));

		readNow(reading, [record(3)], true);
		const word = readNow(reading, [record(5, "2026-12-17T16:06:45Z")], false);

		expect(word).toEqual([]);
	});

	it("takes the mark of a record that says something again", () => {
		const reading = markedOnly(record(100, "2026-12-15T22:36:01Z"));
		const anew = record(5, "2026-12-17T16:06:45Z");

		readNow(reading, [record(3)], true);
		readNow(reading, [anew], false);

		expect(reading.seen?.[WANT]).toBe(markOf(anew));
	});

	it("is word on its first telling where nothing said was ever marked", () => {
		const reading: Reading = { own: new Set([WANT]) };
		const told = record(5, "2026-12-17T16:06:45Z");

		readNow(reading, [record(3)], true);
		const word = readNow(reading, [told], false);

		expect(word).toEqual([told]);
	});
});
