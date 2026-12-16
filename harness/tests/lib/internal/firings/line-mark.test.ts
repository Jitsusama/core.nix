/**
 * The count of what a machine's node said of a line the person typed:
 * said on the session's bus as the judge's and the need's are, heard by
 * the same keeper, and raising no notice of its own.
 */

import { describe, expect, it } from "vitest";
import { silenceNotice } from "../../../../extensions/firings-workflow/notice.ts";
import type { Held } from "../../../../lib/internal/firings/kept.ts";
import {
	LINE_MARK,
	onLineCounted,
	sayLineCounted,
} from "../../../../lib/internal/firings/line-need.ts";
import { fakePi } from "../../../support/fake-pi.ts";

describe("the count of a node's word of a line", () => {
	it("is heard as it was said, marked and not", () => {
		const bus = fakePi().events;
		const heard: Held[] = [];
		onLineCounted(bus, async (held) => {
			heard.push(held);
		});
		const marked: Held = {
			at: "2026-12-16T18:00:01.000Z",
			mechanism: LINE_MARK,
			fired: 1,
			session: "session-a",
			ref: "ab".repeat(32),
		};
		const unmarked = {
			...marked,
			fired: 0,
			why: "the node holds no mark of it",
		};

		sayLineCounted(bus, marked);
		sayLineCounted(bus, unmarked);

		expect(heard).toEqual([marked, unmarked]);
	});

	it("rings nobody while nodes that keep no marks still run: its silence has no notice", () => {
		expect(
			silenceNotice({
				mechanism: LINE_MARK,
				held: 3,
				since: "2026-12-16T18:00:00.000Z",
			}),
		).toBeUndefined();
	});
});
