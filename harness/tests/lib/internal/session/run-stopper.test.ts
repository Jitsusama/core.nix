/**
 * Which program stops a session's run, said only while the stop is made.
 */

import { describe, expect, it } from "vitest";
import {
	runStopper,
	stopRunAs,
} from "../../../../lib/internal/session/run-stopper.ts";

/** A context whose stop says who it finds stopping it. */
function context(seen: unknown[]) {
	const ctx = {
		sessionManager: { getSessionId: () => "a" },
		abort: () => {
			seen.push(runStopper(ctx));
		},
	};
	return ctx;
}

describe("a program's stop of a run", () => {
	it("names the program and its reason while pi makes the stop, and nobody after", () => {
		const seen: unknown[] = [];
		const ctx = context(seen);

		expect(runStopper(ctx), "nobody before").toBeUndefined();
		stopRunAs(ctx, "mesh-workflow", "a pause from outside");

		expect(seen).toEqual([
			{ by: "mesh-workflow", why: "a pause from outside" },
		]);
		expect(runStopper(ctx), "nobody after").toBeUndefined();
	});

	it("names nobody after a stop that throws, as a context pi replaced does", () => {
		const ctx = {
			sessionManager: { getSessionId: () => "a" },
			abort: () => {
				throw new Error("stale");
			},
		};

		expect(() => stopRunAs(ctx, "rollover-workflow", "rolled away")).toThrow(
			"stale",
		);
		expect(runStopper(ctx)).toBeUndefined();
	});

	it("stops nothing where the context has no stop, and names nobody", () => {
		const ctx = { sessionManager: { getSessionId: () => "a" } };

		stopRunAs(ctx, "pineapple-workflow", "the safe word was said");

		expect(runStopper(ctx)).toBeUndefined();
	});
});
