/**
 * Which sessions keep no word of who is behind their start: those in
 * the strict sandbox, read without loading the sandbox itself.
 */

import { describe, expect, it } from "vitest";
import {
	STRICT,
	sandboxName,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { keepsNoStart } from "../../../../lib/internal/session/start-behind.ts";

describe("a session that keeps no word of who is behind its start", () => {
	it("is one in the strict sandbox, exactly where the sandbox reads it so", () => {
		const asked = [undefined, "strict", " strict ", "fence", "off", "", "x"];

		for (const PI_SANDBOX of asked) {
			const env = PI_SANDBOX === undefined ? {} : { PI_SANDBOX };
			for (const staged of [true, false]) {
				expect(
					keepsNoStart(env),
					`${JSON.stringify(PI_SANDBOX)}, staged ${staged}`,
				).toBe(sandboxName(env, () => staged) === STRICT);
			}
		}
		expect(
			[" strict ", "fence", undefined].map((PI_SANDBOX) =>
				keepsNoStart(PI_SANDBOX === undefined ? {} : { PI_SANDBOX }),
			),
		).toEqual([true, false, false]);
	});
});
