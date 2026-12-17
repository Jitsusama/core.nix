/** Whether a process has grown past what a reload in place gives back. */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sessionCell } from "../../../../lib/core/session/index.ts";
import {
	GAIN_BYTES,
	GROWN_BYTES,
	grown,
	imageAtLay,
} from "../../../../lib/internal/reload/grown.ts";
import { noteReload } from "../../../../lib/internal/reload/rest.ts";

describe("a process grown by reloading in place", () => {
	it("is one past the bound that has reloaded in place since it began", () => {
		expect(
			grown({ resident: GROWN_BYTES + 1, reloadedInPlace: true }),
			"a byte past the bound is grown",
		).toBe(true);
	});

	it("is not one at the bound or under it", () => {
		expect(
			grown({ resident: GROWN_BYTES, reloadedInPlace: true }),
			"the bound itself is not past it",
		).toBe(false);
	});

	it("is not one that never reloaded in place, however much it holds", () => {
		expect(
			grown({ resident: GROWN_BYTES * 4, reloadedInPlace: false }),
			"a start reads back what it holds",
		).toBe(false);
	});

	it("is not one that holds little more than at its first lay, which a start gives little back to", () => {
		const atFirstLay = GROWN_BYTES * 2;
		expect(
			grown({
				resident: atFirstLay + GAIN_BYTES,
				reloadedInPlace: true,
				atFirstLay,
			}),
			"the gain itself is not past it",
		).toBe(false);
	});

	it("is one that holds more than the gain over its first lay", () => {
		const atFirstLay = GROWN_BYTES * 2;
		expect(
			grown({
				resident: atFirstLay + GAIN_BYTES + 1,
				reloadedInPlace: true,
				atFirstLay,
			}),
			"a byte past the gain is grown",
		).toBe(true);
	});

	describe("read at a lay", () => {
		const reloaded = sessionCell<number>("agentic-harness.reload.reloaded-at");
		const first = sessionCell<number>("agentic-harness.reload.first-lay-held");
		const forget = () => {
			reloaded.clear();
			first.clear();
		};
		beforeEach(forget);
		afterEach(forget);

		it("says what this process holds", () => {
			expect(imageAtLay("the-session").resident).toBeGreaterThan(0);
		});

		it("keeps what it held at its first lay through the reloads after it", () => {
			expect(imageAtLay("the-session", 300)).toEqual({
				resident: 300,
				reloadedInPlace: false,
			});

			noteReload("the-session");

			expect(imageAtLay("the-session", 500)).toEqual({
				resident: 500,
				reloadedInPlace: true,
				atFirstLay: 300,
			});
		});

		it("knows no first lay of a process that had reloaded in place before one was read", () => {
			noteReload("the-session");

			imageAtLay("the-session", 700);

			expect(
				imageAtLay("the-session", 800),
				"a start refused at one lay is asked for at the next",
			).toEqual({ resident: 800, reloadedInPlace: true });
		});
	});
});
