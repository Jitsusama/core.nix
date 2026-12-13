/**
 * Waiting for a session to be between runs before it is carried
 * (lib/internal/carry/wind-down.ts).
 */

import { describe, expect, it } from "vitest";
import { woundDown } from "../../../../lib/internal/carry/wind-down.ts";

describe("waiting for a session to be between runs", () => {
	it("answers at once where it is between runs already", async () => {
		let looks = 0;

		await woundDown({
			isIdle: () => {
				looks += 1;
				return true;
			},
		});

		expect(looks).toBe(1);
	});

	it("answers once its run has ended", async () => {
		let looks = 0;

		await woundDown({
			isIdle: () => {
				looks += 1;
				return looks > 1;
			},
		});

		expect(looks).toBe(2);
	});

	it("throws, saying how long it waited, where its run never ends", async () => {
		await expect(woundDown({ isIdle: () => false }, 0)).rejects.toThrow(
			"its run didn't end within 0 s.",
		);
	});
});
