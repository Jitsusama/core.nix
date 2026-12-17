/**
 * review_offer's `title` says the length its judge refuses past, read
 * from that judge's own bound: a session learns the limit from the
 * declaration it carries rather than from a refusal, and the two can't
 * drift apart.
 */

import { describe, expect, it } from "vitest";
import { registerOfferTool } from "../../../../extensions/review-integration/tools/offer-tool.ts";
import {
	detectTitleViolations,
	MAX_TITLE_LENGTH,
} from "../../../../lib/core/title/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";

/** What review_offer's `title` parameter says of itself. */
function titleSays(): string {
	const pi = fakePi();
	registerOfferTool(pi);
	const tool = pi.recorded.tools.find((one) => one.name === "review_offer");
	const properties: Record<string, { description?: string }> =
		JSON.parse(JSON.stringify(tool?.parameters ?? {})).properties ?? {};
	return properties.title?.description ?? "";
}

describe("review_offer's title, as declared", () => {
	it("names the length its judge refuses past", () => {
		expect(titleSays()).toContain(`at most ${MAX_TITLE_LENGTH} characters`);
	});

	it("names a length the judge lets through, and one more is refused", () => {
		const said = Number(/at most (\d+) characters/.exec(titleSays())?.[1]);

		expect(detectTitleViolations("A".repeat(said))).toEqual([]);
		expect(
			detectTitleViolations("A".repeat(said + 1)).map((one) => one.issue),
		).toEqual(["over-length"]);
	});
});
