/**
 * A pick told to a session reads back as what was picked and on what:
 * the mesh writes the sentence and the review tools read it, and the
 * two are held to each other here.
 */

import { describe, expect, it } from "vitest";
import {
	LOOK_PICKED,
	pickedIn,
	pickedSaid,
} from "../../../../lib/mesh/looks/picked.ts";

/** The entry a session's log keeps of a message `content` under `customType`. */
const entry = (content: unknown, customType = LOOK_PICKED) => ({
	type: "custom_message",
	customType,
	content,
});

describe("a pick told to a session", () => {
	it("reads back as the label picked and what its look opens", () => {
		const said = pickedSaid(
			"Post It",
			"Review of wren/oars#12",
			"/state/shown/draft-1.md",
		);

		expect(said).toBe(
			'The person picked "Post It" on the look "Review of wren/oars#12" (/state/shown/draft-1.md).',
		);
		expect(pickedIn(entry(said))).toEqual({
			label: "Post It",
			target: "/state/shown/draft-1.md",
		});
	});

	it("reads what it opens from the end, whatever its title holds", () => {
		const said = pickedSaid(
			"Post It",
			'Review of "oars" (wren) #12',
			"/state/shown/draft-1.md",
		);

		expect(pickedIn(entry(said))).toEqual({
			label: "Post It",
			target: "/state/shown/draft-1.md",
		});
	});

	it.each([
		[
			"a look they saw",
			entry(
				'The person saw the look "Tide table" (/tmp/tides.md) from the launcher.',
			),
		],
		[
			"an answer in their own words",
			entry(
				'The person answered the look "Tide table" (/tmp/tides.md) in their own words: later',
			),
		],
		[
			"a message of another kind",
			entry(pickedSaid("Post It", "Tide table", "/tmp/tides.md"), "mesh"),
		],
		["a message with no words", entry([{ type: "text", text: "Post It" }])],
		["a line they typed", { type: "message", message: { role: "user" } }],
		["nothing", undefined],
	])("reads no pick in %s", (_what, one) => {
		expect(pickedIn(one)).toBeUndefined();
	});
});
