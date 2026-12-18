/**
 * Word judged by what a record holds. A node that takes a sense anew,
 * as after its session's pi began again, writes a record at a new
 * count that tells how each unit stands and names nothing as changed.
 * Whether that is word to a cell is read from what the cell last read
 * each unit to hold, in the fields its want asks of: the same is none,
 * and anything else is, named or not.
 */

import { describe, expect, it } from "vitest";
import { news, type Sensed } from "../../../lib/mesh/sensed.ts";
import { heldOf } from "../../../lib/mesh/sensed-held.ts";

const UNIT = "changes/git.example/jsama/tern/12";
const WANT = "sense@2026-12-04T23:40:00.000Z";

/** A record told how its unit stands, naming nothing, with `over` laid on. */
function stands(
	fields: Record<string, readonly string[]>,
	over: Partial<Sensed> = {},
): Sensed {
	return {
		want: WANT,
		said: `${UNIT} on=checks,state`,
		state: "taken",
		seq: 9,
		told: [{ unit: UNIT, at: "2026-12-05T01:00:00Z", changed: [], fields }],
		unread: 0,
		...over,
	};
}

const READ = stands(
	{ checks: ["passing"], state: ["open"], updated: ["2026-12-04T23:00:00Z"] },
	{ seq: 7 },
);

/** What the cell last read each unit of its want to hold. */
const stood = { [WANT]: heldOf(READ) };

describe("a record of a sense its node took anew, naming nothing as changed", () => {
	it("is no word where each unit holds what the cell last read of it", () => {
		const anew = stands(READ.told[0]?.fields ?? {});

		expect(news({}, [anew], stood)).toEqual([]);
	});

	it("is word where a field its want asks of holds something else", () => {
		const moved = stands({ checks: ["failing"], state: ["open"] });

		expect(news({}, [moved], stood)).toEqual([moved]);
	});

	it("is no word where only a field its want doesn't ask of moved", () => {
		const touched = stands({
			checks: ["passing"],
			state: ["open"],
			updated: ["2026-12-05T00:59:00Z"],
		});

		expect(news({}, [touched], stood)).toEqual([]);
	});

	it("is word where a field moved and its want names none to ask of", () => {
		const said = UNIT;
		const read = { [WANT]: heldOf({ ...READ, said }) };
		const touched = stands(
			{
				checks: ["passing"],
				state: ["open"],
				updated: ["2026-12-05T00:59:00Z"],
			},
			{ said },
		);

		expect(news({}, [touched], read)).toEqual([touched]);
	});

	it("is word where it tells of a unit the cell never read", () => {
		const other = stands(READ.told[0]?.fields ?? {});
		const beside = {
			...other,
			told: [
				...other.told,
				{ ...other.told[0], unit: "changes/git.example/jsama/tern/13" },
			],
		} as Sensed;

		expect(news({}, [beside], stood)).toEqual([beside]);
	});

	it("is word, as before, where nothing is kept of what its want held", () => {
		const anew = stands(READ.told[0]?.fields ?? {});

		expect(news({}, [anew])).toEqual([anew]);
		expect(news({}, [anew], {})).toEqual([anew]);
	});

	// The mark of the node's count is the old one's no longer, and the
	// cell had been told something: only what it holds can say.
	it("is word where it holds something else, though the cell's mark of it said something", () => {
		const seen = { [WANT]: "7/taken/1/0/2026-12-04T23:50:00Z" };
		const moved = stands({ checks: ["failing"], state: ["open"] });
		const same = stands(READ.told[0]?.fields ?? {});

		expect(news(seen, [moved], stood)).toEqual([moved]);
		expect(news(seen, [same], stood)).toEqual([]);
	});
});

describe("a record that names a change, ends its want or couldn't all be read", () => {
	it("is word whatever it holds", () => {
		const fields = READ.told[0]?.fields ?? {};
		const named = stands(fields);
		const changed = {
			...named,
			told: [{ ...named.told[0], changed: ["checks"] }],
		} as Sensed;
		const ended = stands(fields, { state: "ended" });
		const unread = stands(fields, { unread: 1 });

		expect(news({}, [changed, ended, unread], stood)).toEqual([
			changed,
			ended,
			unread,
		]);
	});
});

describe("what a record holds", () => {
	it("is the same whatever its count, the time it was read and what it names as changed", () => {
		const later = {
			...READ,
			seq: 40,
			told: [{ ...READ.told[0], at: "2026-12-06T00:00:00Z", changed: ["x"] }],
		} as Sensed;

		expect(heldOf(later)).toEqual(heldOf(READ));
	});

	it("goes by the latest telling of a unit, and says no value it holds", () => {
		const twice = {
			...READ,
			told: [
				{
					...READ.told[0],
					at: "2026-12-04T22:00:00Z",
					fields: { checks: ["failing"] },
				},
				...READ.told,
			],
		} as Sensed;

		expect(heldOf(twice)).toEqual(heldOf(READ));
		expect(Object.keys(heldOf(READ))).toEqual([UNIT]);
		expect(JSON.stringify(heldOf(READ))).not.toContain("passing");
	});
});
