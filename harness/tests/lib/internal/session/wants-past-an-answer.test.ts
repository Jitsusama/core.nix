/**
 * An ask said again after its answer counts a start past the count
 * that answer was given to.
 *
 * The person's daemon holds an answer to an ask by its want and its
 * count, and shows the ask no more under that count; the bell of
 * their shell reads an ask that says the same a start's count past
 * one that rang as that ask said again, and rings for nothing
 * (modules/quickshell/WantRaisings.js, `wantAgain`). So an ask they
 * answered that is put before them again is said that far past the
 * count they answered: the answer they gave is none to it, and
 * nothing rings.
 */

import { describe, expect, it } from "vitest";
import { createWants, wantId } from "../../../../lib/internal/session/wants.ts";

const AT = new Date("2026-12-17T08:00:00.000Z");
const BEGUN = 1_800_000_000_000;

/** How far apart two starts of a session count, at the least. */
const A_START = 1000;

const ask = { choices: [{ value: "yes", label: "Yes" }], take: () => {} };

/** Wants made at `BEGUN`, and the count an ask is said under. */
function made() {
	const wants = createWants(BEGUN);
	const raise = (more?: { past?: number; raised?: number }) => {
		const lower = wants.raise(
			"approval",
			"Close it?",
			AT,
			ask,
			"",
			false,
			false,
			more,
		);
		return { counted: wants.namedAs?.(lower)?.raised ?? 0, lower };
	};
	return { wants, raise };
}

describe("an ask said again after its answer", () => {
	it("counts a start past the count it was answered under, and the next counts on from there", () => {
		const { raise } = made();
		const first = raise();
		first.lower();

		const again = raise({ past: first.counted });

		expect(again.counted - first.counted).toBeGreaterThanOrEqual(A_START);
		expect(raise().counted, "the next raising").toBe(again.counted + 1);
	});

	it("counts on as any ask does where these wants are a start past that count already", () => {
		const { raise } = made();

		expect(raise({ past: BEGUN - 60_000 }).counted).toBe(BEGUN + 1);
	});

	it("is said under no count it had: the one it was answered under is never said again", () => {
		const { raise } = made();
		const first = raise();
		first.lower();

		const again = raise({ past: first.counted, raised: first.counted });

		expect(again.counted).not.toBe(first.counted);
		expect(again.counted - first.counted).toBeGreaterThanOrEqual(A_START);
	});

	it("takes no answer that names the count it was answered under", () => {
		const { wants, raise } = made();
		const first = raise();
		first.lower();
		const again = raise({ past: first.counted });
		const id = wantId("approval", AT.toISOString());

		expect(
			wants.answer?.(id, { value: "yes" }, first.counted),
			"an answer to the count it was answered under was taken",
		).toBe(false);
		expect(
			wants.answer?.(id, { value: "yes" }, again.counted),
			"an answer to the count it is said under was taken",
		).toBe(true);
	});

	it("counts anew where the count named is none", () => {
		const { raise } = made();

		expect(raise({ past: 0 }).counted).toBe(BEGUN + 1);
		expect(raise({ past: 1.5 }).counted).toBe(BEGUN + 2);
	});
});
