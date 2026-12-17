/** Whether a process has grown past what a reload in place gives back. */

import { describe, expect, it } from "vitest";
import { sessionCell } from "../../../../lib/core/session/index.ts";
import {
	GROWN_BYTES,
	grown,
	imageNow,
} from "../../../../lib/internal/reload/grown.ts";
import { noteReload } from "../../../../lib/internal/reload/rest.ts";

describe("a process grown by reloading in place", () => {
	it("is one past the bound that has reloaded in place since it began", () => {
		expect(grown({ resident: GROWN_BYTES + 1, reloadedInPlace: true })).toBe(
			true,
		);
	});

	it("is not one at the bound or under it", () => {
		expect(grown({ resident: GROWN_BYTES, reloadedInPlace: true })).toBe(false);
	});

	it("is not one that never reloaded in place, however much it holds", () => {
		expect(grown({ resident: GROWN_BYTES * 4, reloadedInPlace: false })).toBe(
			false,
		);
	});

	it("reads its size from the process and its reloads from the session's cell", () => {
		const reloaded = sessionCell<number>("agentic-harness.reload.reloaded-at");
		reloaded.clear();
		try {
			const before = imageNow("the-session");
			expect(before.reloadedInPlace, "none noted yet").toBe(false);
			expect(before.resident, "what this process holds").toBeGreaterThan(0);

			noteReload("the-session");

			expect(imageNow("the-session").reloadedInPlace).toBe(true);
		} finally {
			reloaded.clear();
		}
	});
});
