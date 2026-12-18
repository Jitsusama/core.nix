/**
 * mesh_sense says how to wait for a change to land and still hear a
 * merge queue refuse it.
 *
 * Twice on 17 December a writer sat idle for over half an hour while
 * the queue had refused its change, each having asked to be told when
 * the change's `state` moved: a refusal leaves a change open, so its
 * state never moves, and only its `queue` does. The tool listed the
 * field with none of its words, and showed no want that names it, so
 * a cell waiting on a merge wrote `on=state` alone.
 */
import { describe, expect, it } from "vitest";
import { SENSE_SAYS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { senseRefusal } from "../../../lib/mesh/sense.ts";

describe("what mesh_sense says of waiting for a change to land", () => {
	const says = SENSE_SAYS.description;

	it("says the words a change's queue is told in", () => {
		expect(says).toContain("queue (none|queued|running|ejected)");
	});

	it("shows a want for a landing that names the queue beside the state", () => {
		const landing = /`(changes\/HOST\/OWNER\/NAME\/12 on=state,queue)`/u;
		const shown = landing.exec(says)?.[1] ?? "";

		expect(shown, "the want is shown").not.toBe("");
		expect(senseRefusal(shown)).toBeUndefined();
	});

	it("says why the state alone misses a refusal", () => {
		expect(says).toMatch(/a queue that refuses or drops it leaves it open/u);
	});
});
