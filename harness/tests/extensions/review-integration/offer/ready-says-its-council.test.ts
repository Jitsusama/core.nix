/**
 * review_offer's declaration says, where a session chooses ready and
 * where it chooses a draft, that people are asked only once a council
 * of ours is started: a session that put a draft up and ran its checks
 * learned it at ready's refusal, a turn and a wait late.
 */

import { describe, expect, it } from "vitest";
import { registerOfferTool } from "../../../../extensions/review-integration/tools/offer-tool.ts";
import { fakePi } from "../../../support/fake-pi.ts";

/** What one of review_offer's parameters says of itself. */
function says(name: string): string {
	const pi = fakePi();
	registerOfferTool(pi);
	const tool = pi.recorded.tools.find((one) => one.name === "review_offer");
	const properties: Record<string, { description?: string }> =
		JSON.parse(JSON.stringify(tool?.parameters ?? {})).properties ?? {};
	return properties[name]?.description ?? "";
}

describe("review_offer's declaration, of the council before people are asked", () => {
	it("says at ready that it waits on a council started, and when to start it", () => {
		expect(says("action")).toContain(
			"ready: out of draft, refused outside the person's own repositories until a council of ours is started over the range (review_ask start; start it beside the checks). unready: back to a draft.",
		);
	});

	it("says a propose that is not a draft starts that council itself", () => {
		expect(says("draft")).toContain(
			"False asks people to look, so outside the person's own repositories it waits on a council of ours over the range: where none has read it, propose starts one itself in the background, as review_ask start would, and goes on; true with no reviewers needs none.",
		);
	});
});
