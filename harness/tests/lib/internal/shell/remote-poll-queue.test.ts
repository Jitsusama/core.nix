/**
 * The sense a refused poll of a remote is turned toward hears a merge
 * queue refuse the change it waits on.
 *
 * Twice on 17 December a writer waiting for its change to land sat
 * idle for over half an hour after the queue had refused it: its sense
 * asked only of the change's `state`, which a refusal leaves open.
 */
import { describe, expect, it } from "vitest";
import { remotePollRefusal } from "../../../../lib/internal/shell/remote-poll.ts";

/** A loop that waits for a pull request to land, written here. */
const UNTIL_MAIN_HOLDS =
	"while true; do git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; sleep 60; done";

describe("the want a refused poll of a remote names", () => {
	it("asks of a pull request's queue beside its state", () => {
		const reason = remotePollRefusal(UNTIL_MAIN_HOLDS);

		expect(reason).toContain(
			"changes/github.com/OWNER/NAME/NUMBER on=state,queue",
		);
		expect(reason).toMatch(/a queue that refuses or drops it leaves it open/u);
	});
});
