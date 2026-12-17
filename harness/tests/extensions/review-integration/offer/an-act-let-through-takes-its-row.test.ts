/**
 * An act the posting rule lets through takes down the row that asked
 * for it.
 *
 * On 16 December an edit of a change's description was held for
 * Joel's word because the change did not read as his own. A later
 * edit went through as his own, and the row stood on for an hour,
 * asking his yes for an act already done: nothing lowered it, and
 * its session had no call that did. A row is kept through a start of
 * its session too, so it would have come back at each one. Here the
 * change is one another account of his wrote, held until his list of
 * accounts names it. The row goes as the rule lets the act through,
 * whatever comes of the act after.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { session, told, WINDOW } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

aHomeEachCase("act-let-");
afterEach(() => rmSync(packageConfigPath(), { force: true }));

/** Keep `own` as the accounts the person lists as their own. */
const lists = (...own: string[]) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting: { own } } } }),
	);
};

/**
 * A started session over morgan's change `pull`, with no window
 * where `ctx` names none, and the row it says.
 */
const over = async (pull: number, ctx: object = HEADLESS) => {
	const made = session([pull]);
	const heard = rowsHeard();
	await made.stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		ctx,
	);
	const offer = (action: string, more: object = {}) =>
		made.call("review_offer", pull, { action, ...more }, ctx);
	return { ...heard, offer, hears: made.hears };
};

describe("a row held for the person's word, once its act is let through", () => {
	it("is taken down, since it asks a yes for an act done", async () => {
		const { offer, row } = await over(71);
		await offer("close");
		const held = row()?.said;
		lists("morgan");

		const done = await offer("close");

		expect(held).toBe("Held for your word: closing Harbour/wharf#71");
		expect(done).toContain("closed");
		expect(row(), "the row stood on").toBeUndefined();
	});

	it("is taken down where its act shares its yes with others", async () => {
		const { offer, row } = await over(74);
		await offer("edit", { title: "Teach It" });
		const held = row()?.said;
		lists("morgan");

		await offer("edit", { title: "Teach It" });

		expect(held).toBe("Held for your word: an edit of Harbour/wharf#74");
		expect(row(), "the row stood on").toBeUndefined();
	});

	it("is raised by no start after it", async () => {
		const first = await over(72);
		await first.offer("close");
		const held = first.row()?.said;
		lists("morgan");
		await first.offer("close");
		processEnds();

		const { row } = await over(72);

		expect(held).toBe("Held for your word: closing Harbour/wharf#72");
		expect(row(), "a start raised it again").toBeUndefined();
	});
});

describe("a row held for the person's word, as another act is let through", () => {
	it("stands where the other act has a row of its own", async () => {
		const { offer, row } = await over(73);
		await offer("merge");
		await offer("close");
		lists("morgan");

		await offer("close");

		expect(row()?.said).toBe("Held for your word: merging Harbour/wharf#73");
	});

	it("stands where the other act shares its yes, and still takes their yes", async () => {
		const { offer, row, hears } = await over(75, WINDOW);
		hears("fix the title, it is wrong");
		await offer("rerun");

		await offer("edit", { title: "Teach It" });
		const stands = row()?.said;
		hears("yes");

		expect(stands).toBe(
			"Held for your word: running the checks again on Harbour/wharf#75",
		);
		expect(told.at(-1)).toBe(
			"Your yes takes: running the checks again on Harbour/wharf#75.",
		);
	});

	it("stays left where they left it, and is asked of them no more", async () => {
		const { offer, row, picks } = await over(76);
		await offer("close");
		picks("Leave It");
		lists("morgan");
		await offer("close");
		lists();

		const again = await offer("close");

		expect(again).toContain("left it undone on its row");
		expect(row(), "a row was raised for an act left").toBeUndefined();
	});
});
