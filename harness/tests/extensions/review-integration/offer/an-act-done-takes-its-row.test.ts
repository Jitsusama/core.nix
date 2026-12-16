/**
 * An act that goes through takes down the row that asked for it.
 *
 * On 16 December an edit of a change's description was held for
 * Joel's word because the change did not read as his own. A later
 * edit went through as his own, and the row stood on for an hour,
 * asking his yes for an act already done: nothing lowered it, and
 * its session had no call that did. A row is kept through a start of
 * its session too, so it would have come back at each one. Here the
 * change is one another account of his wrote, held until his list of
 * accounts names it.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { session } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

aHomeEachCase("act-done-");
afterEach(() => rmSync(packageConfigPath(), { force: true }));

/** List morgan as an account of the person's own, as they would. */
const listsMorgan = () => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting: { own: ["morgan"] } } } }),
	);
};

/**
 * A started session with no window over morgan's change `pull`, and
 * the row it says.
 */
const over = async (pull: number) => {
	const made = session([pull]);
	const { row } = rowsHeard();
	await made.stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		HEADLESS,
	);
	const offer = (action: string) =>
		made.call("review_offer", pull, { action }, HEADLESS);
	return { offer, row };
};

describe("a row held for the person's word, once its act goes through", () => {
	it("is taken down, since it asks a yes for an act done", async () => {
		const { offer, row } = await over(71);
		await offer("close");
		const held = row()?.said;
		listsMorgan();

		const done = await offer("close");

		expect(held).toBe("Held for your word: closing Harbour/world#71");
		expect(done).toContain("closed");
		expect(row(), "the row stood on").toBeUndefined();
	});

	it("is raised by no start after it", async () => {
		const first = await over(72);
		await first.offer("close");
		listsMorgan();
		await first.offer("close");
		processEnds();

		const { row } = await over(72);

		expect(row(), "a start raised it again").toBeUndefined();
	});

	it("leaves standing the row of another act on the change", async () => {
		const { offer, row } = await over(73);
		await offer("merge");
		await offer("close");
		listsMorgan();

		await offer("close");

		expect(row()?.said).toBe("Held for your word: merging Harbour/world#73");
	});
});
