/**
 * The sense a refused poll of a remote is turned toward serves a
 * merge's writer who waits on green, or on a machine's node.
 *
 * Five sessions in a day were refused a loop that asked the remote
 * for mycelium's green ref, and each let it through as an override:
 * the refusal named a pull request's state and core's main, neither of
 * which says that green holds a merge or that a node runs it.
 */
import { describe, expect, it } from "vitest";
import { remotePollRefusal } from "../../../../lib/internal/shell/remote-poll.ts";

/** A loop that waits for green to hold a merge, as a writer wrote it. */
const UNTIL_GREEN_HOLDS =
	"for i in $(seq 1 90); do g=$(git ls-remote origin refs/mycelium/green | cut -f1); git fetch -q --no-tags origin $g; if git merge-base --is-ancestor $SHA $g; then break; fi; sleep 120; done";

describe("the want a refused poll of a remote names for a landed merge", () => {
	const reason = remotePollRefusal(UNTIL_GREEN_HOLDS);

	it("names the want for mycelium's green ref", () => {
		expect(reason).toContain("`refs/core/mycelium/green on=head`");
	});

	it("names the want for a merge's writer waiting on a machine's node", () => {
		expect(reason).toContain(
			"`machines/NODE/NAME on=revision into=revision revision=TIME..`",
		);
		expect(reason).toMatch(/the merge commit's committer time/u);
	});
});
