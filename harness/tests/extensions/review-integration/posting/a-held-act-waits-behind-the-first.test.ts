/**
 * An act held behind others is said so to its session.
 *
 * A session's acts held for the person's word stand in the order
 * held, and their launcher shows the first alone
 * (lib/guardian/rows-in-order.ts). On 18 December a session held a
 * rerun and then the merge that waits on it, and told the person both
 * "stand on your list", where one row showed. So the refusal of an
 * act put behind others says how many it waits behind and that the
 * person sees it once those are answered, and promises no row that
 * stands now.
 */

import { describe, expect, it } from "vitest";
import { answerWant, wantId } from "../../../../lib/internal/session/wants.ts";
import { session, WINDOW } from "../../support/asked-review.ts";
import { aHomeEachCase, rowsHeard } from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

const STANDS_NOW =
	/It stands on a row in their launcher too|The person was told so on a row in their launcher/u;

aHomeEachCase("held-behind-");

/** A started session over morgan's changes, and the row it raises. */
const over = async (pulls: number[], ctx: object = HEADLESS) => {
	const made = session(pulls);
	const { row } = rowsHeard();
	await made.stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		ctx,
	);
	const offer = (pull: number, action: string) =>
		made.call("review_offer", pull, { action }, ctx);
	const picks = (label: string) => {
		const standing = row();
		const choice = standing?.ask?.choices.find((one) => one.label === label);
		if (standing === undefined || choice === undefined) {
			throw new Error(`no row offers ${label}`);
		}
		return answerWant(
			wantId("approval", standing.since),
			{ value: choice.value },
			undefined,
			standing.ask?.raised,
		);
	};
	return { offer, row, picks };
};

describe("an act held while another of its session waits on the person", () => {
	it("is told to its session as held behind that one, and the person's row stays the first", async () => {
		const { offer, row } = await over([71]);
		const first = await offer(71, "rerun");

		const second = await offer(71, "merge");

		expect(first, "the first was said to wait behind").not.toContain("behind");
		expect(first).toMatch(STANDS_NOW);
		expect(second).toContain(
			"It is held behind 1 other act this session holds for the person's word, since their launcher shows them one such act of a session at a time: the person sees it on a row of its own once that one is answered, where their yes is their word for this one act: you are told at once, and do it then by the same call.",
		);
		expect(second, "a row that stands now was promised").not.toMatch(
			STANDS_NOW,
		);
		expect(row()?.said).toBe(
			"Held for your word: running the checks again on Harbour/wharf#71",
		);
	});

	it("is told how many where it waits behind several, in a window too", async () => {
		const { offer } = await over([72, 73], WINDOW);
		await offer(72, "rerun");
		await offer(72, "merge");

		const third = await offer(73, "close");

		expect(third).toContain(
			"It is held behind 2 other acts this session holds for the person's word",
		);
		expect(third).toContain("once those are answered");
		expect(third).not.toMatch(STANDS_NOW);
	});

	it("is told as the row it is once those before it are answered", async () => {
		const { offer, row, picks } = await over([74]);
		await offer(74, "rerun");
		await offer(74, "merge");
		picks("Leave It");

		const again = await offer(74, "merge");

		expect(row()?.said).toBe("Held for your word: merging Harbour/wharf#74");
		expect(again).toMatch(STANDS_NOW);
		expect(again).not.toContain("behind");
	});
});
