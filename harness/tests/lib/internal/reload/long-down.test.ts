/**
 * What a session that came up long after it quit to be started again
 * is told of the time it was down.
 */

import { describe, expect, it } from "vitest";
import {
	type CameUp,
	LONG_DOWN_MS,
} from "../../../../lib/internal/reload/came-up.ts";
import { longDownSaid } from "../../../../lib/internal/reload/long-down.ts";

const ASKED = "/store/abc-harness-0.1.0-9afb0919";
const RUNS = "/store/def-harness-0.1.0-c71658d4";

/** The mark of a pi that came up `downMs` after its session went. */
const mark = (downMs: number | undefined, runs = RUNS): CameUp => ({
	laid: ASKED,
	runs,
	asked: "2026-12-18T08:50:11.824Z",
	at: "2026-12-18T11:27:16.815Z",
	...(downMs === undefined ? {} : { downMs }),
});

describe("what a session long down is told", () => {
	it("says when it went, when it came up, how long between and on what", () => {
		expect(longDownSaid(mark(9_424_991))).toBe(
			[
				"This session was down 2 h 37 min.",
				`It quit at 2026-12-18T08:50:11.824Z to be started again on the harness at ${ASKED}, and this pi came up at 2026-12-18T11:27:16.815Z, running the harness at ${RUNS}.`,
				"A start asked for comes up in seconds. What started this one, and what kept it, is not known to this pi: nothing it can read says.",
				"Whatever a peer sent meanwhile waited until now, up to 2 h 37 min. Tell each peer you answer that its message waited because this session was down, and how long.",
			].join(" "),
		);
	});

	it("names the harness once where the pi runs the one asked for", () => {
		expect(longDownSaid(mark(LONG_DOWN_MS, ASKED))).toContain(
			`to be started again on the harness at ${ASKED}, and this pi came up at 2026-12-18T11:27:16.815Z, running it.`,
		);
	});

	it.each<[number, string]>([
		[LONG_DOWN_MS, "2 min"],
		[59 * 60_000 + 59_999, "59 min"],
		[60 * 60_000, "1 h"],
		[25 * 60 * 60_000 + 60_000, "25 h 1 min"],
	])("says %d ms as %s", (downMs, said) => {
		expect(longDownSaid(mark(downMs))).toContain(
			`This session was down ${said}. `,
		);
	});

	it("says nothing of a start whose mark keeps no time down", () => {
		expect(longDownSaid(mark(undefined))).toBeUndefined();
	});
});
