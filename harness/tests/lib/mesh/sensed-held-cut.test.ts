/**
 * Word judged by what a record holds, where some of what it holds is
 * outside the grammar's letters. A field the cell's want doesn't ask
 * of is nothing to its wait, whatever its values are, so a record that
 * moved only such a field, or only whether one could be read here, is
 * no word; one where a field it asks of can't be read as before is.
 */

import { describe, expect, it } from "vitest";
import { news, type Sensed, sensedFrom } from "../../../lib/mesh/sensed.ts";
import { heldOf } from "../../../lib/mesh/sensed-held.ts";

const UNIT = "mail/example/inbox";
const WANT = "sense@2026-12-17T16:00:00.000Z";

/** A record told how its unit stands, naming nothing, with `over` laid on. */
function stands(
	fields: Record<string, readonly string[]>,
	over: Partial<Sensed> = {},
): Sensed {
	return {
		want: WANT,
		said: `${UNIT} on=latest,waiting`,
		state: "taken",
		seq: 9,
		told: [{ unit: UNIT, at: "2026-12-17T16:05:11Z", changed: [], fields }],
		unread: 0,
		...over,
	};
}

const ASKED = { latest: ["2026-12-17T15:05:09Z"], waiting: ["4"] };

const READ = stands(ASKED, { seq: 7 });

/** What the cell last read each unit of its want to hold. */
const stood = { [WANT]: heldOf(READ) };

/** `record` with its one telling marked as holding something of `of` left out. */
function leftOut(record: Sensed, of = ["checks"]): Sensed {
	const [told] = record.told;
	if (told === undefined) throw new Error("a record here tells of one unit");
	return { ...record, told: [{ ...told, cut: true, cutOf: of }] };
}

describe("a record that names nothing, beside what the grammar leaves out", () => {
	it("is no word where only a field its want doesn't ask of was left out", () => {
		const anew = leftOut(stands(ASKED));

		expect(news({}, [anew], stood)).toEqual([]);
	});

	it("is no word where a field its want doesn't ask of is read again", () => {
		const read = { [WANT]: heldOf(leftOut(READ)) };
		const anew = stands(ASKED);

		expect(news({}, [anew], read)).toEqual([]);
	});

	it("is word where a field its want asks of can't be read as before", () => {
		const anew = leftOut(stands({ latest: ASKED.latest }));

		expect(news({}, [anew], stood)).toEqual([anew]);
	});

	it("is word where its want asks of every field and one was left out", () => {
		const said = UNIT;
		const read = { [WANT]: heldOf({ ...READ, said }) };
		const anew = leftOut(stands(ASKED, { said }));

		expect(news({}, [anew], read)).toEqual([anew]);
	});
});

/** The record a node's line holds, told its unit's `fields` as read. */
function readFrom(fields: Record<string, unknown>): Sensed {
	const at = "2026-12-17T16:05:11Z";
	const told = [{ unit: UNIT, at, changed: [], fields }];
	const line = { want: WANT, said: `${UNIT} on=latest`, state: "taken", told };
	const record = sensedFrom(JSON.stringify(line));
	if (record === undefined) throw new Error("the grammar reads this record");
	return record;
}

/** A check's name, a stranger's text outside the grammar's letters. */
const STRANGE = "lint (a stranger's check)";

describe("a field its want asks of, some of whose values can't be read", () => {
	const readable = ["2026-12-17T15:05:09Z"];

	it("is word where it gains a value that can't be read", () => {
		const read = { [WANT]: heldOf(readFrom({ latest: readable })) };
		const anew = readFrom({ latest: [...readable, STRANGE] });

		expect(news({}, [anew], read)).toEqual([anew]);
	});

	it("is word where it loses its one value that couldn't be read", () => {
		const before = readFrom({ latest: [...readable, STRANGE] });
		const read = { [WANT]: heldOf(before) };
		const anew = readFrom({ latest: readable });

		expect(news({}, [anew], read)).toEqual([anew]);
	});

	it("is no word where a field it doesn't ask of gains such a value", () => {
		const read = { [WANT]: heldOf(readFrom({ latest: readable })) };
		const anew = readFrom({ latest: readable, checks: [STRANGE] });

		expect(news({}, [anew], read)).toEqual([]);
	});

	it("is word where more fields were told than are kept", () => {
		const letter = (at: number) => String.fromCharCode("a".charCodeAt(0) + at);
		const other = (at: number) =>
			`f${letter(Math.floor(at / 26))}${letter(at % 26)}`;
		const many = Object.fromEntries(
			Array.from({ length: 40 }, (_, at) => [other(at), ["1"]]),
		);
		const read = { [WANT]: heldOf(readFrom({ latest: readable })) };
		const anew = readFrom({ latest: readable, ...many });

		expect(news({}, [anew], read)).toEqual([anew]);
	});
});
