/**
 * The person's word for a review of a change reaches what the session
 * says on that change after the review: an answer in one of its
 * threads, a note on what changed since.
 *
 * Joel, 8 December: "When I give instruction to review something,
 * that means I give approval to post a review." A review is seldom
 * one post: its author answers, and the reviewer answers back. Until
 * 12 December his word reached the session's later reviews of the
 * change and no remark outside one, so a session he had asked for a
 * review answered the author's reply by writing a whole second
 * review, or rang him for a word to say one sentence.
 *
 * So once a review of a change has gone from a session on his word,
 * that word stands for what the same session says on the same change
 * with review_say, a day from when he typed it: held to the head the
 * session read, told in his window as each goes, and ended when he
 * holds posts back, when the change closes and when the session
 * becomes another. It reaches no other change, no other session and
 * no comment that queues a merge.
 */

import { describe, expect, it, vi } from "vitest";
import { setGuardReportSink } from "../../../../lib/guardian/report.ts";
import {
	answered,
	link,
	REFUSED,
	session,
	THREADS,
	told,
	WINDOW,
} from "../../support/asked-review.ts";

const HOUR = 60 * 60 * 1000;

/** A note on what changed since the review. */
const NOTE = { action: "comment", body: "The fix reads right." };

/** His window, where he types `line` as he is told a remark goes ahead. */
const typesAsItGoes = (hears: (text: string) => unknown, line: string) => ({
	...WINDOW,
	ui: {
		notify: (said: string) => {
			told.push(said);
			if (said.startsWith("Going ahead ")) hears(line);
		},
	},
});

/** A session whose review of `pull` went on his ask for one. */
const reviewedOnHisAsk = async (pull: number, more: object = {}) => {
	const made = session([pull], more);
	made.hears(`review ${link(pull)}`);
	await made.reviews(pull);
	return made;
};

describe("a remark on a change a review went on his word for", () => {
	it("posts on the ask the review went on, with no second word", async () => {
		const { call, posts } = await reviewedOnHisAsk(740);

		const said = await call("review_say", 740, NOTE);

		expect(said).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
	});

	it("posts on the word he typed for the review once it was shown", async () => {
		const { hears, reads, drafts, call, publishes, posts } = session([741]);
		await reads(741);
		await drafts(741, "request-changes");
		await call("review_draft", 741, { action: "render" });
		hears("post it");
		await publishes(741);

		const said = await call("review_say", 741, NOTE);

		expect(said).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
	});

	it("tells him in his window what is going and on which line of his", async () => {
		const { call } = await reviewedOnHisAsk(742);
		told.length = 0;

		await call("review_say", 742, NOTE);

		expect(told).toEqual([
			`Going ahead with review_say on Harbour/world#742 on your earlier word for a review of it: "review ${link(742)}"`,
		]);
	});

	it("posts a second and a third the same way within the day", async () => {
		const { call, posts } = await reviewedOnHisAsk(743);
		await call("review_say", 743, NOTE);
		await call("review_say", 743, NOTE);

		expect(await call("review_say", 743, NOTE)).not.toMatch(REFUSED);
		expect(posts()).toBe(4);
	});

	it.each([
		{ action: "reply", thread: 1, body: "Agreed." },
		{ action: "resolve", thread: 1 },
		{ action: "annotate", path: "lib/pool.rb", line: 1, body: "It floats." },
	])("sends a $action, as it sends a comment", async (item) => {
		const { call } = await reviewedOnHisAsk(756, THREADS);
		told.length = 0;

		const said = await call("review_say", 756, item);

		expect(said).toMatch(/^[\u2714\u2611]/u);
		expect(told[0]).toContain("on your earlier word for a review of it");
	});

	it("counts each as let through on his word", async () => {
		const { call } = await reviewedOnHisAsk(759);
		const counted: { kind: string; title: string }[] = [];
		setGuardReportSink((report) => void counted.push(report));

		await call("review_say", 759, NOTE);

		expect(counted.map((one) => [one.kind, one.title])).toContainEqual([
			"waved",
			"review_say on Harbour/world#759 on the person's earlier word for a review of it",
		]);
	});

	it("still posts after a line of his that holds nothing back", async () => {
		const { hears, call, posts } = await reviewedOnHisAsk(754);
		hears("what did morgan push since?");

		expect(await call("review_say", 754, NOTE)).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
	});
});

describe("what his word for a review does not reach, of remarks", () => {
	it("is another change", async () => {
		const { hears, reviews, reads, call, posts } = session([744, 745]);
		hears(`review ${link(744)}`);
		await reviews(744);
		await reads(745);

		expect(await call("review_say", 745, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it("is a remark a day after he typed it", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { call, posts } = await reviewedOnHisAsk(746);

		vi.setSystemTime(Date.now() + 24 * HOUR);

		expect(await call("review_say", 746, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it.each(["stop the review", "hold off", "stop"])(
		"is a remark once he holds posts back: %s",
		async (line) => {
			const { hears, call, posts } = await reviewedOnHisAsk(747);
			hears(line);

			expect(await call("review_say", 747, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		},
	);

	it.each([
		"don't reply to morgan",
		"don't answer that thread",
		"don't resolve his threads",
		"don't react to it",
		"leave that PR alone",
	])("is a remark once he says not to say one: %s", async (line) => {
		const { hears, call, posts } = await reviewedOnHisAsk(761);
		hears(line);

		expect(await call("review_say", 761, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it.each(["no replies on that one", "no answers to morgan today"])(
		"is a remark once the gate itself reads his no: %s",
		async (line) => {
			const { hears, call, posts } = await reviewedOnHisAsk(766);
			hears(line);

			expect(await call("review_say", 766, NOTE)).toMatch(REFUSED);
			expect(await call("review_say", 766, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		},
	);

	it("is a remark long after his no, with twenty-five lines of his since", async () => {
		const { hears, call, posts } = await reviewedOnHisAsk(769);
		hears("no replies on that one");
		for (let line = 1; line <= 25; line++) hears(`line ${line} of the day`);

		expect(await call("review_say", 769, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it.each([
		[781, "no, use the other fixture"],
		[782, "never mind"],
	])(
		"is a remark once a line of his opens with a no, whatever it is of: %i %s",
		async (pull, line) => {
			const { hears, call, posts } = await reviewedOnHisAsk(pull);
			hears(line);
			for (let more = 1; more <= 25; more++) hears(`line ${more} of the day`);

			expect(await call("review_say", pull, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		},
	);

	it.each([
		[783, "no need to hurry"],
		[784, "no replies on Harbour/world#999"],
	])(
		"is not held from a remark by a no of something else: %i %s",
		async (pull, line) => {
			const { hears, call, posts } = await reviewedOnHisAsk(pull);
			hears(line);

			expect(await call("review_say", pull, NOTE)).not.toMatch(REFUSED);
			expect(posts()).toBe(2);
		},
	);

	it("is a remark in the session a review's send was under way as it became", async () => {
		const { stub, hears, reads, drafts, call, posts } = session([767]);
		hears(`review ${link(767)}`);
		await reads(767);
		await drafts(767);
		await call(
			"review_draft",
			767,
			{ action: "publish" },
			{
				...WINDOW,
				ui: {
					notify: (said: string) => {
						if (!said.startsWith("Posting ")) return;
						void stub.lifecycle.get("session_start")?.(
							{ type: "session_start", reason: "new" },
							{ sessionManager: { getSessionId: () => "another" } },
						);
					},
				},
			},
		);
		await reads(767);

		expect(await call("review_say", 767, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it("is the rest of a batch once he says to stop as he is told it goes", async () => {
		const { hears, call, posts } = await reviewedOnHisAsk(762);

		const said = await call(
			"review_say",
			762,
			{ items: [NOTE, NOTE] },
			typesAsItGoes(hears, "stop"),
		);

		expect(said).toContain("holds posts back");
		expect(posts()).toBe(1);
	});

	it("is a second remark once one's send failed, which may have landed", async () => {
		const send = { code: 1, stderr: "HTTP 502" };
		const { call, posts } = await reviewedOnHisAsk(763, {
			"--method POST repos/Harbour/world/issues/763/comments": send,
		});
		await call("review_say", 763, NOTE);

		expect(await call("review_say", 763, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(2);
	});

	it("is a change of the same name on another host", async () => {
		const own = answered(764);
		const { hears, reviews, reads, call, posts } = session([], own);
		hears(`review ${link(764)}`);
		await reviews(764);
		const record = own["Harbour/world/pulls/764"] as { stdout: string };
		record.stdout = JSON.stringify({
			...JSON.parse(record.stdout),
			html_url: "https://git.example.com/Harbour/world/pull/764",
		});
		await reads(764);

		expect(await call("review_say", 764, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it("is the change at a head the session has not read: it reads, and nothing is asked of him", async () => {
		const own = answered(748);
		const { hears, reviews, reads, call, posts } = session([], own);
		hears(`review ${link(748)}`);
		await reviews(748);
		// The author pushed: the host's record now has a new head.
		for (const [key, pushed] of Object.entries(answered(748, "def5678"))) {
			(own[key] as { stdout: string }).stdout = pushed.stdout;
		}

		const stale = await call("review_say", 748, NOTE);
		await reads(748);
		const posted = await call("review_say", 748, NOTE);

		expect(stale).toMatch(REFUSED);
		expect(stale).toContain(
			"Read it with review_see diff and say it again: nothing more is asked of the person.",
		);
		expect(posted).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
	});

	it("is a change whose host says no head", async () => {
		const own = answered(755);
		const { hears, reviews, call, posts } = session([], own);
		hears(`review ${link(755)}`);
		await reviews(755);
		const record = own["Harbour/world/pulls/755"] as { stdout: string };
		record.stdout = JSON.stringify({
			...JSON.parse(record.stdout),
			head: { ref: "topic" },
		});

		const held = await call("review_say", 755, NOTE);

		expect(held).toMatch(REFUSED);
		expect(held).toContain("its host says no head for it");
		expect(posts()).toBe(1);
	});

	it("is the change once it is merged or closed", async () => {
		const own = answered(749);
		const { hears, reviews, call, posts } = session([], own);
		hears(`review ${link(749)}`);
		await reviews(749);
		const record = own["Harbour/world/pulls/749"] as { stdout: string };
		record.stdout = JSON.stringify({
			...JSON.parse(record.stdout),
			state: "closed",
		});

		expect(await call("review_say", 749, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it("is a change whose review's send failed, which may have landed", async () => {
		const send = { code: 1, stderr: "HTTP 502" };
		const { hears, reviews, call, posts } = session([750], {
			"--method POST repos/Harbour/world/pulls/750/reviews": send,
		});
		hears(`review ${link(750)}`);
		await reviews(750);

		expect(await call("review_say", 750, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it("is a change he asked a review of that has not gone yet", async () => {
		const { hears, reads, call, posts } = session([751]);
		hears(`review ${link(751)}`);
		await reads(751);

		expect(await call("review_say", 751, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("is a remark once the session became another", async () => {
		const { stub, reads, call, posts } = await reviewedOnHisAsk(752);
		await stub.lifecycle.get("session_start")?.(
			{ type: "session_start", reason: "new" },
			{ sessionManager: { getSessionId: () => "another" } },
		);
		await reads(752);

		expect(await call("review_say", 752, NOTE)).toMatch(REFUSED);
		expect(posts()).toBe(1);
	});

	it.each([
		{ action: "comment", body: "/merge" },
		{ action: "comment", body: "/merge\nThanks for the fix." },
		{ action: "comment", body: "\n  /merge --expedite" },
		{ action: "comment", body: "/merge --emergency" },
		{ action: "annotate", path: "lib/pool.rb", line: 1, body: "/merge\nNow." },
	])("is a remark that queues a merge: $action $body", async (item) => {
		const { call, posts } = await reviewedOnHisAsk(753);

		const said = await call("review_say", 753, item);

		expect(said).toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("is not held from a remark that only speaks of the command", async () => {
		const { call, posts } = await reviewedOnHisAsk(765);

		const said = await call("review_say", 765, {
			action: "comment",
			body: "Once this is green, /merge will take it.",
		});

		expect(said).not.toMatch(/^⊘/);
		expect(posts()).toBe(2);
	});
});
