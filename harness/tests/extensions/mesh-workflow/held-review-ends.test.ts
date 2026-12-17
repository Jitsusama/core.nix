/**
 * The mesh answers an ask to show a held review only while its session
 * runs: the answerer is taken off the bus in the session's one end
 * handler, so a load that ended lays no row for the next one's review.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { expect, it, vi } from "vitest";
import {
	type HeldReview,
	REVIEW_HELD_SHOW,
} from "../../../lib/internal/session/held-review.ts";
import { inHost, peer } from "./support/hosted.ts";

vi.mock("../../../lib/mesh/present.ts", () => ({
	keepPresent() {},
	whenPresent: () => () => {},
}));

const REVIEW: HeldReview = {
	change: "https://github.com/wren/oars/pull/12",
	label: "wren/oars#12",
	author: "morgan",
	file: "/nowhere/review.md",
	remarks: 2,
	held: "unexpected",
	showing: "a".repeat(64),
};

/** Ask `session` to show the review, and say whether anything took the ask. */
function asked(session: Awaited<ReturnType<typeof peer>>): string {
	let took = "nothing took it";
	session.emit(REVIEW_HELD_SHOW, {
		review: REVIEW,
		ctx: session.ctx as unknown as ExtensionContext,
		taken: () => {
			took = "the mesh took it";
		},
		answer: () => {},
	});
	return took;
}

it("takes an ask to show a held review while its session runs, and none once it ended", async () => {
	await inHost();
	const session = await peer("alpha-AAAAAAAA");

	expect(asked(session)).toBe("the mesh took it");

	await session.close();

	expect(asked(session)).toBe("nothing took it");
});
