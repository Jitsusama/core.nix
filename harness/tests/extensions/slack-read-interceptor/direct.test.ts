/**
 * A watch for word of a Slack conversation the node tells only that it
 * is a direct message: no node reads one, so nothing is promised and it
 * lets go as a watch the node tells nothing of does.
 */
import { describe, expect, it } from "vitest";
import type { Sensed } from "../../../lib/mesh/sensed.ts";
import { SETTLE_MS } from "../../../lib/mesh/unit-word.ts";
import { begun, UNIT, watching } from "./stand-ins.ts";

/** What the node tells of a unit whose conversation Slack says is direct. */
const DIRECT: Sensed = {
	want: "sense@2026-12-05T17:00:00.000Z",
	state: "taken",
	seq: 1,
	told: [
		{
			unit: UNIT,
			at: "2026-12-05T17:00:00Z",
			changed: [],
			fields: { sort: ["direct"] },
		},
	],
	unread: 0,
};

describe("a watch the node tells only that its conversation is direct", () => {
	it("promises nothing, starts no job, and lets go in silence", async () => {
		const stage = watching();
		const { word, watched } = begun(stage);

		watched.heard.word(DIRECT);
		await Promise.resolve();
		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.started, "jobs started").toEqual([]);
		expect(word.note(), "the note said").toBeUndefined();
		expect(stage.ends, "why it ended").toEqual(["untold"]);
	});
});
