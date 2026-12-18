/**
 * The approvals of a session that stand on its person's list as a
 * reply of its ends on an ask, read so the send-back can say them.
 *
 * On 17 December 2026 a guarded call stood as an approval on his
 * list, the session's next reply asked only that he let that call
 * through, and it reached him as a second row and a second bell.
 */

import { describe, expect, it } from "vitest";
import {
	approvalsStanding,
	beforeAskingBeside,
} from "../../../extensions/away-workflow/approval-stands.ts";
import { freshSettleFirst } from "../../../extensions/away-workflow/settle-first.ts";

const HELD_AT = Date.parse("2026-12-17T21:10:02Z");
const ASKED_AT = Date.parse("2026-12-17T21:12:40Z");

const row = (what: string, more: object = {}) => ({
	key: what,
	what,
	at: HELD_AT,
	typed: false,
	yes: "Do It",
	...more,
});

describe("the approvals of a session that stand on their list", () => {
	it("are the acts it holds for their word, from when each was first held", () => {
		const stands = approvalsStanding("sess-1", {
			rows: () => [row("conclude QEST-1")],
			panels: () => [],
		});

		expect(stands).toEqual([{ what: "conclude QEST-1", since: HELD_AT }]);
	});

	it("leave out an act they left on its row, unless its row stands again", () => {
		const stands = approvalsStanding("sess-1", {
			rows: () => [
				row("push it", { left: true }),
				row("delete it", { left: true, back: true }),
			],
			panels: () => [],
		});

		expect(stands.map((one) => one.what)).toEqual(["delete it"]);
	});

	it("are its panels too, each from when it was asked", () => {
		const stands = approvalsStanding("sess-1", {
			rows: () => [],
			panels: () => [{ title: "Push to trunk", since: ASKED_AT }],
		});

		expect(stands).toEqual([{ what: "Push to trunk", since: ASKED_AT }]);
	});

	it("are none where the session has no name yet or its file can't be read", () => {
		const unread = () => {
			throw new Error("no such file");
		};

		expect(approvalsStanding(undefined, { panels: () => [] })).toEqual([]);
		expect(
			approvalsStanding("sess-1", { rows: unread, panels: () => [] }),
		).toEqual([]);
	});
});

describe("an ask sent back while an approval stands", () => {
	const stands = () => [{ what: "Push to trunk", since: HELD_AT }];

	it("says the approval that stands", () => {
		const text = beforeAskingBeside(
			stands,
			"let the push through.",
			freshSettleFirst(),
		);

		expect(text).toContain(
			'An approval of yours already stands on their list, since 2026-12-17T21:10:02Z: "Push to trunk".',
		);
	});

	it("is said in the caller's own words where it gives some, with no approval read", () => {
		const text = beforeAskingBeside(
			() => {
				throw new Error("read though nobody is asked");
			},
			"let the push through.",
			freshSettleFirst(),
			(asked) => `Nobody reads "${asked}".`,
		);

		expect(text).toBe('Nobody reads "let the push through.".');
	});

	it("reads no approval for a run that asks nothing new, nor for the one that answers", () => {
		const memory = freshSettleFirst();
		const unread = () => {
			throw new Error("read with nothing to send back");
		};

		expect(beforeAskingBeside(unread, undefined, memory)).toBe(undefined);
		beforeAskingBeside(stands, "let the push through.", memory);
		expect(beforeAskingBeside(unread, "let it through.", memory)).toBe(
			undefined,
		);
	});
});
