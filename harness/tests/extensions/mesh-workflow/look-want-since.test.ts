/**
 * A look's want is dated from when its look was laid, at the run that
 * first raises it as at every start that raises it again: what keeps
 * the person's answer, or the bell's judgement, by the want's since
 * meets the same ask after its session starts again.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
	raiseStanding,
} from "../../../extensions/mesh-workflow/look-want.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import { bound, lookAt } from "./support/looks.ts";

const LAID = "2026-12-02T16:30:00.297Z";
const TARGET = "https://example.test/tour";

afterEach(() => {
	forgetLookTeller();
	forgetLookEnder();
	vi.useRealTimers();
});

/** The since of the newest approval said standing. */
function since(heard: readonly WantEvent[]): string {
	const said = heard.at(-1);
	if (!(said && "since" in said)) throw new Error("none stands");
	return said.since;
}

describe("the since a look's want bears", () => {
	it("is one to the millisecond, raised by a run and raised again by a start", () => {
		const run = bound();
		const start = bound();
		const look = lookAt(TARGET, { at: LAID });

		raiseLook(look, run.tell, run.wants);
		raiseStanding([look], start.tell, start.wants);

		expect(since(run.heard)).toBe(LAID);
		expect(since(start.heard)).toBe(since(run.heard));
	});

	it("is the clock's where the look's own time does not read", () => {
		vi.useFakeTimers({ now: new Date("2026-12-17T09:00:00.000Z") });
		const { heard, wants, tell } = bound();

		raiseLook(lookAt(TARGET, { at: "not a time" }), tell, wants);

		expect(since(heard)).toBe("2026-12-17T09:00:00.000Z");
	});
});
