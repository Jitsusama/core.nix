/**
 * A tray record of a want refused for now: the node says `shut` where
 * the want's unit is shut to its cell as things stand, so the refusal
 * can pass, and a cell is shown which of its refusals stand.
 */
import { describe, expect, it } from "vitest";
import {
	READ_CHARS,
	type Sensed,
	sensedFrom,
	sensedText,
} from "../../../lib/mesh/sensed.ts";

const UNIT = "mail/tern/inbox";
const WANT = {
	id: "sense@2026-12-18T04:00:00.000Z",
	said: `${UNIT} on=latest`,
};

/** A tray record of the want as the node prints it, with `over` laid on. */
const line = (over: Record<string, unknown>): string =>
	JSON.stringify({ cell: "7M6JKG", want: WANT.id, said: "", seq: 4, ...over });

/** What a cell is shown of the want where its record is `record`. */
const shown = (record: Sensed | undefined): string =>
	sensedText([WANT], record ? [record] : [], READ_CHARS);

describe("a refusal the node says can pass", () => {
	it("is read as shut where the node says so of a refused want", () => {
		const refused = { state: "refused", why: "not open here", told: [] };

		expect(sensedFrom(line({ ...refused, shut: true }))).toMatchObject({
			shut: true,
		});
		expect(sensedFrom(line(refused))).not.toHaveProperty("shut");
		expect(
			sensedFrom(line({ ...refused, shut: "yes" })),
			"a word that is no yes",
		).not.toHaveProperty("shut");
	});

	it("is read on no record but a refusal", () => {
		const taken = sensedFrom(line({ state: "taken", told: [], shut: true }));

		expect(taken?.state).toBe("taken");
		expect(taken).not.toHaveProperty("shut");
	});

	it("is shown as refused for now, and one that can't pass as refused", () => {
		const refused = { state: "refused", why: "not open here", told: [] };

		expect(shown(sensedFrom(line({ ...refused, shut: true })))).toContain(
			`${WANT.id}: ${WANT.said}: refused for now, and stands until its unit is open: not open here`,
		);
		expect(shown(sensedFrom(line(refused)))).toContain(
			`${WANT.said}: refused: not open here`,
		);
	});

	it("is shown as taken now where its reader marks it opened", () => {
		const taken = sensedFrom(line({ state: "taken", told: [] }));

		expect(shown(taken && { ...taken, opened: true })).toContain(
			`${WANT.said}: taken now that its unit is open (the node refused it before), nothing told yet`,
		);
		expect(shown(taken)).toContain(`${WANT.said}: taken, nothing told yet`);
	});
});
