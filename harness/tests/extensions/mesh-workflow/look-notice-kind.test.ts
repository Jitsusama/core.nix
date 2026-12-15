/**
 * What show_person makes of the kind of notice a session says a look
 * is: carried on a look that asks nothing back, and left off one with
 * choices, with the session told why.
 */
import { describe, expect, it } from "vitest";
import {
	NOTICE_KIND_LEFT_OFF,
	noticeKindLeftOff,
	pointingSaid,
	type ShowPersonParams,
} from "../../../extensions/mesh-workflow/tools/look-said.ts";

const TARGET = "https://example.test/notices";

/** A look to read, as show_person is called with it. */
const toRead: ShowPersonParams = {
	kind: "page",
	target: TARGET,
	title: "Notices page",
	happened: "Replies that only end on a question no longer ring.",
	matters:
		"Your bell now sounds only when a session is stuck until you answer.",
	act: "Just See",
};

describe("the kind of notice a look is said as", () => {
	it("is carried on a look that asks nothing back", () => {
		const pointing = pointingSaid(
			{ ...toRead, noticeKind: "important" },
			TARGET,
		);

		expect(pointing.noticeKind).toBe("important");
		expect(
			noticeKindLeftOff({ ...toRead, noticeKind: "important" }),
			"a kind on a look to read, left off",
		).toBe(false);
	});

	it("is absent from a look said with none", () => {
		expect(pointingSaid(toRead, TARGET)).not.toHaveProperty("noticeKind");
		expect(noticeKindLeftOff(toRead), "nothing said, left off").toBe(false);
	});

	// A look with choices waits on the person: needs, which is worked
	// out from what the look is so the count they read means one thing.
	it("is left off a look with choices, and the session is told why", () => {
		const asked: ShowPersonParams = {
			...toRead,
			act: "Pick One",
			choices: ["Keep It", "Roll It Back"],
			follows: ["It stays as it is.", "I put the old rule back tonight."],
			noticeKind: "interest",
		};

		expect(pointingSaid(asked, TARGET)).not.toHaveProperty("noticeKind");
		expect(noticeKindLeftOff(asked), "a kind on a look with choices").toBe(
			true,
		);
		expect(NOTICE_KIND_LEFT_OFF).toBe(
			"Its noticeKind was left off: a look with choices needs them, which is worked out from what it is and never said.",
		);
	});
});
