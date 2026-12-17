/**
 * A command's output as the agent is given it on the machine the
 * command ran on: the value masked in the forms the daemon on the
 * person's own machine masks, and the whole cut at its cap.
 */

import { describe, expect, it } from "vitest";
import {
	MASK,
	MOST_OUTPUT_BYTES,
	masked,
} from "../../../../lib/internal/secrets/masked.ts";

const VALUE = 's3cret value/+"q';

describe("a released command's output", () => {
	it("masks the value as it is, in base64, URL-escaped and JSON-escaped", () => {
		const base64 = Buffer.from(VALUE).toString("base64");
		const printed = [
			`plain ${VALUE}`,
			`b64 ${base64}`,
			`bare ${base64.replace(/[=]+$/, "")}.`,
			`url ${encodeURIComponent(VALUE)}`,
			`json ${JSON.stringify(VALUE)}`,
		].join("; ");

		const { said, cut } = masked(printed, VALUE);

		expect(cut).toBe(false);
		expect(said).toBe(
			`plain ${MASK}; b64 ${MASK}; bare ${MASK}.; url ${MASK}; json "${MASK}"`,
		);
	});

	it("leaves an output that holds none of it as it was", () => {
		expect(masked("published 1.2.3\n", VALUE)).toEqual({
			said: "published 1.2.3\n",
			cut: false,
		});
	});

	it("masks nothing for an empty value, which every text holds", () => {
		expect(masked("abc", "").said).toBe("abc");
	});

	it("cuts past its cap, on a whole character, and says so", () => {
		const long = "\u00e9".repeat(MOST_OUTPUT_BYTES);

		const { said, cut } = masked(long, VALUE);

		expect(cut).toBe(true);
		expect(Buffer.byteLength(said)).toBeLessThanOrEqual(MOST_OUTPUT_BYTES);
		expect(said.endsWith("\ufffd")).toBe(false);
	});

	it("masks before it cuts, so no half of the value is left at the cut", () => {
		const printed = `${"x".repeat(MOST_OUTPUT_BYTES - 4)}${VALUE} and more`;

		const { said } = masked(printed, VALUE);

		expect(said).not.toContain("s3c");
	});
});
