/**
 * One decision asks the session's node once who is behind its start,
 * and a post not let go says which way nobody was read as behind it:
 * its node said so, its node was not asked, or its node has not said.
 *
 * A hold its node keeps no line of is answered as a start still
 * going, for good. Each post and each sprout in such a session waited
 * that answer out anew: counted here on 16 December 2026 against a
 * stand-in node, one answer in a thread asked 15 times across three
 * seconds and one sprout's seat 15 more, and each was then told
 * «nobody is behind this session» of a node that had said no such
 * thing. Every run has waited a start still going out already, as the
 * session began (lib/internal/session/no-person.ts), so a decision
 * asks once and reads what it is told.
 *
 * What that moves: a start still going as a decision asks, which its
 * node writes within the three seconds after, passed on that call and
 * now passes on the next. Nothing else that passed is refused, and
 * nothing passes that did not.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { seatOf } from "../../../../extensions/mesh-workflow/tools/sprout.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../../lib/guardian/report.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import {
	dir,
	type Node,
	node,
	useStandInNode,
} from "../../../support/worker-node.ts";
import {
	drivenOver,
	REFUSED,
	windowHolding,
} from "../../support/asked-review.ts";

/** How many times `at` was asked who asked this process's start. */
const asks = (at: Node): number =>
	at.connections.filter((on) => JSON.stringify(on.said).includes("StartedOwn"))
		.length;

const AT = 1_796_763_809_000;
const HASH = "c".repeat(64);

/** What a node answers of a hold it keeps no line of: a start still going. */
const GOING = { held: "hold-9", by: "unknown" };

/** What it answers of a start whose line it keeps, saying `more` of it. */
const kept = (more: object = {}) => ({ ...GOING, at: AT + 40, ...more });

/** A start the person asked at home, as a node says it. */
const THEIRS = kept({
	asked: { by: "person", at: AT, words: HASH, from: "home" },
});

/** Point this process at a node that answers each ask as `says` has it. */
async function nodeSaying(says: () => object): Promise<Node> {
	const at = await node(() => [JSON.stringify({ Ok: { StartedOwn: says() } })]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
	return at;
}

/** Every refusal counted against a guard from here on, as it is reported. */
const counted = (): GuardReport[] => {
	const reports: GuardReport[] = [];
	setGuardReportSink((report) => {
		if (report.kind === "refused") reports.push(report);
	});
	return reports;
};

/** What a call is answered where nothing was judged and it is made again. */
const AGAIN = /^⊘ Not posted yet, and nothing is refused\./;

/** What every refusal that rests on the reading tells a session to do. */
const TELL_ABOVE = "tell the cell that asked for this work";

describe("a post not let go, in a session with no line of the person's", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	it("says its node said so, where the node keeps the start's line and names nobody", async () => {
		const at = await nodeSaying(() => kept());
		const reports = counted();
		const { says, posts } = drivenOver(3141, windowHolding());

		const refused = await says();

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain(
			"Nobody is behind this session: its log holds no line of the person's, and its node says neither that they asked its start nor that the session that asked it said they were behind it.",
		);
		expect(refused).toContain(TELL_ABOVE);
		expect(posts()).toBe(0);
		expect(asks(at), "asks of its node").toBe(1);
		expect(reports.map((report) => report.kind)).toEqual(["refused"]);
	});

	it("says no node was asked, where its machine names none to ask", async () => {
		const { says, posts } = drivenOver(3142, windowHolding());

		const refused = await says();

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain(
			"Nothing says a person is behind this session: its log holds no line of theirs, and no node was asked who asked its start, since this machine names no worker socket to ask one at.",
		);
		expect(refused).not.toContain("Nobody is behind this session");
		expect(refused).toContain(TELL_ABOVE);
		expect(posts()).toBe(0);
	});

	it("says its node did not say, where the node gives no answer", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "no-node.sock"));
		const { says, posts } = drivenOver(3143, windowHolding());

		const refused = await says();

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain(
			"Whether a person is behind this session could not be read: its log holds no line of theirs, and its node did not say who asked its start: its node's worker socket couldn't be asked",
		);
		expect(refused).not.toContain("Nobody is behind this session");
		expect(refused).toContain("The same call made later may read otherwise.");
		expect(refused).toContain(TELL_ABOVE);
		expect(posts()).toBe(0);
	});

	it("says its node's start is still going and to call again, asking once and counting no refusal", async () => {
		const at = await nodeSaying(() => GOING);
		const reports = counted();
		const { says, reviewsAs, posts } = drivenOver(3144, windowHolding());

		const remark = await says();
		const review = await reviewsAs("approve");

		for (const answer of [remark, review]) {
			expect(answer).toMatch(AGAIN);
			expect(answer).toContain(
				"Whether a person is behind this session is not read yet: its log holds no line of theirs, and its node says its start is still going, so it has not said who asked it. Make the same call again now, and neither hold this post, put it aside nor tell anybody of it on this answer.",
			);
			expect(answer).not.toMatch(/nobody is behind/i);
			expect(answer).not.toContain(TELL_ABOVE);
			expect(answer).not.toContain("write for the person alone");
		}
		expect(posts()).toBe(0);
		expect(reports, "refusals counted").toEqual([]);
		expect(asks(at), "asks of its node").toBeGreaterThan(0);
	});

	// A hold its node keeps no line of says so for good: told to call
	// again each time, its session would never be told who to tell.
	it("is refused, and told who to tell, once its node has said so for three seconds", async () => {
		const at = await nodeSaying(() => GOING);
		const reports = counted();
		const { says, posts } = drivenOver(3150, windowHolding());
		vi.useFakeTimers({ toFake: ["Date"] });

		expect(await says()).toMatch(AGAIN);
		vi.setSystemTime(Date.now() + 3_000);
		const refused = await says();

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain(
			"Whether a person is behind this session could not be read: its log holds no line of theirs, and its node did not say who asked its start: its node has said for more than 3 s that its start is still going, which a hold it keeps no line of says for good. The same call made later may read otherwise.",
		);
		expect(refused).not.toContain("Nobody is behind this session");
		expect(refused).toContain(TELL_ABOVE);
		expect(posts()).toBe(0);
		expect(asks(at), "asks of its node").toBe(2);
		expect(reports.map((report) => report.kind)).toEqual(["refused"]);
	});

	it("asks its node once for one answer in a thread", async () => {
		const at = await nodeSaying(() => GOING);
		const { says } = drivenOver(3145, windowHolding());

		await says();

		expect(asks(at), "asks of its node").toBe(1);
	});

	it("asks its node once for one sprout's seat, which says nobody is behind it", async () => {
		const at = await nodeSaying(() => GOING);
		const { sessionManager } = windowHolding();

		expect(await seatOf({ sessionManager }, "call-1")).not.toHaveProperty(
			"behind",
		);
		expect(asks(at), "asks of its node").toBe(1);
	});

	// The one case that moved: it passed on the call that found the
	// start still going, where that call waited three seconds.
	it("is refused once where the start is still going, and posts at the next call once its node has written it", async () => {
		let written = false;
		const at = await nodeSaying(() => (written ? THEIRS : GOING));
		const reports = counted();
		const { says, posts } = drivenOver(3146, windowHolding());

		expect(await says()).toMatch(AGAIN);
		expect(posts()).toBe(0);

		written = true;

		expect(await says()).toContain("replied to T1");
		expect(posts()).toBe(1);
		expect(asks(at), "asks of its node").toBe(2);
		expect(reports, "refusals counted").toEqual([]);
	});
});

// Every way a session past the list posted before it asked once.
describe("a session the person is behind", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	it.each([
		["its node says they asked its start", THEIRS],
		[
			"its own node proved they asked from their launcher",
			kept({
				asked: { by: "person", at: AT, words: HASH, surface: "launcher" },
			}),
		],
		[
			"its node says the session that asked its start said they were behind it",
			kept({
				asked_of: { address: "CELL42", at: AT, words: HASH, joined: 0 },
				behind: true,
			}),
		],
	])("posts as before where %s, asking once", async (_what, start) => {
		const at = await nodeSaying(() => start);
		const { says, reviewsAs, posts } = drivenOver(3147, windowHolding());

		expect(await says()).toContain("replied to T1");
		expect(await reviewsAs("approve")).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
		expect(asks(at), "asks of its node").toBe(1);
	});

	it("posts as before by a line of theirs, whatever its node says or leaves unsaid", async () => {
		const at = await nodeSaying(() => GOING);
		// Where a node can be asked of the start, a log that keeps no
		// start has its first line left out, so theirs is the second.
		const typed = windowHolding(
			"review morgan's change",
			"have a look at the pool too",
		);
		const { says, posts } = drivenOver(3148, typed);

		expect(await says()).toContain("replied to T1");
		expect(posts()).toBe(1);
		expect(asks(at), "asks of its node").toBe(0);
	});
});
