/**
 * An act that goes through takes down the row that asked for it.
 *
 * On 16 December an edit of a change's description was held for
 * Joel's word because the change's host failed to say who was signed
 * in. A later edit went through as his own, and the row stood on for
 * an hour, asking his yes for an act already done: nothing lowered
 * it, and its session had no call that did. A row is kept through a
 * start of its session too, so it would have come back at each one.
 */

import { describe, expect, it } from "vitest";
import { answered, link } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

aHomeEachCase("act-done-");

const WONT_SAY = { code: 1, stderr: "gh: Service Unavailable (HTTP 503)" };
const SAYS_JOEL = { stdout: JSON.stringify({ login: "joel", name: "Joel" }) };

/** The person's own open change `pull`, as its host answers it. */
const own = (pull: number): ExecAnswers =>
	Object.fromEntries(
		Object.entries(answered(pull)).map(([at, read]) => [
			at,
			{ stdout: read.stdout.replace('"login":"morgan"', '"login":"joel"') },
		]),
	);

/**
 * A started session over the person's own change `pull`, with no
 * window, whose host says who is signed in as `who` answers, which a
 * case may change; and the row it says.
 */
const over = async (pull: number, who: object) => {
	const answers: ExecAnswers = { ...own(pull), "api user": who };
	const stub = activate(answers);
	const { row } = rowsHeard();
	await stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		HEADLESS,
	);
	const offer = async (action: string) => {
		const answer = (await toolNamed(stub, "review_offer").execute(
			"x",
			{ change: link(pull), action },
			undefined,
			undefined,
			HEADLESS,
		)) as { content: { text: string }[] };
		return answer.content.map((part) => part.text).join("\n");
	};
	const hostSays = (now: object) => {
		answers["api user"] = now;
	};
	return { offer, row, hostSays };
};

describe("a row held for the person's word, once its act goes through", () => {
	it("is taken down, since it asks a yes for an act done", async () => {
		const { offer, row, hostSays } = await over(71, WONT_SAY);
		await offer("close");
		const held = row()?.said;
		hostSays(SAYS_JOEL);

		const done = await offer("close");

		expect(held).toBe("Held for your word: closing Harbour/world#71");
		expect(done).toContain("closed");
		expect(row(), "the row stood on").toBeUndefined();
	});

	it("is raised by no start after it", async () => {
		const first = await over(72, WONT_SAY);
		await first.offer("close");
		first.hostSays(SAYS_JOEL);
		await first.offer("close");
		processEnds();

		const { row } = await over(72, SAYS_JOEL);

		expect(row(), "a start raised it again").toBeUndefined();
	});

	it("leaves standing the row of another act on the change", async () => {
		const { offer, row, hostSays } = await over(73, WONT_SAY);
		await offer("merge");
		await offer("close");
		hostSays(SAYS_JOEL);

		await offer("close");

		expect(row()?.said).toBe("Held for your word: merging Harbour/world#73");
	});
});
