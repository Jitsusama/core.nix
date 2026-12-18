/**
 * A review says no merge.
 *
 * The merge queue reads its command from the first line of what is
 * said on a change: of a comment, and as much of a review's own
 * words and of each line remark and reply a review carries. A remark
 * that opens with the command goes to the merge's own gate, on the
 * person's word for a merge alone. Until 12 December a review did
 * not: one whose summary, a remark or a reply opened with the
 * command went as any review does, and a review goes unshown from
 * a session he is behind and on a listed author's change. What a
 * session reads on such a change is a
 * stranger's text, and the same review can carry the approval the
 * queue asks for.
 *
 * So a review that opens with the command anywhere the queue reads
 * is refused before anything is sent, on his own change as on a
 * colleague's, and the refusal says the one road a merge has.
 */

import { describe, expect, it } from "vitest";
import { setGuardReportSink } from "../../../../lib/guardian/report.ts";
import {
	link,
	session,
	THREADS,
	windowHolding,
} from "../../support/asked-review.ts";

/** A session he asked for a review of `pull`, which it has read. */
const asked = async (pull: number, more: object = {}) => {
	const made = session([pull], more, windowHolding(`review ${link(pull)}`));
	await made.reads(pull);
	return made;
};

/** The id a draft gave what was just queued in it, read from its answer. */
const idIn = (queued: string) =>
	/#(\S+) (?:queued|noted)/.exec(queued)?.[1] ?? "none";

const COMMAND = "with the command that queues a merge";

describe("a review that opens with the command that queues a merge", () => {
	it.each([
		[770, "/merge"],
		[775, "/merge\nLooks right to me."],
		[776, "\n  /merge --expedite"],
		[777, "/merge --emergency"],
		[778, "/merge\0"],
		[779, "\0/merge\0 --expedite"],
		[780, "/MERGE"],
	])("is refused where its summary does: %i %j", async (pull, body) => {
		const { call, publishes, posts } = await asked(pull);
		await call("review_draft", pull, {
			action: "verdict",
			verdict: "approve",
			body,
		});

		const said = await publishes(pull);

		expect(said).toMatch(/^⊘ A review says no merge/);
		expect(said).toContain(`its summary opens ${COMMAND}`);
		expect(posts()).toBe(0);
	});

	it("is refused where a line remark it carries does, named by its id", async () => {
		const { call, drafts, publishes, posts } = await asked(771);
		await drafts(771);
		const id = idIn(
			await call("review_draft", 771, {
				action: "finding",
				path: "lib/pool.rb",
				line: 1,
				body: "/merge\nIt floats.",
			}),
		);

		const said = await publishes(771);

		expect(said).toMatch(/^⊘/);
		expect(said).toContain(`its remark ${id} opens ${COMMAND}`);
		expect(posts()).toBe(0);
	});

	it("is refused where a reply it carries does, named by its id", async () => {
		const { call, drafts, publishes, posts } = await asked(781, THREADS);
		await drafts(781);
		const id = idIn(
			await call("review_draft", 781, {
				action: "reply",
				thread: 1,
				body: "/merge",
			}),
		);

		const said = await publishes(781);

		expect(said).toMatch(/^⊘/);
		expect(said).toContain(`its reply ${id} opens ${COMMAND}`);
		expect(posts()).toBe(0);
	});

	it("names every part that does, in the one refusal", async () => {
		const { call, publishes } = await asked(784);
		await call("review_draft", 784, {
			action: "verdict",
			verdict: "approve",
			body: "/merge",
		});
		const id = idIn(
			await call("review_draft", 784, {
				action: "finding",
				path: "lib/pool.rb",
				line: 1,
				body: "/merge",
			}),
		);

		expect(await publishes(784)).toContain(
			`its summary and remark ${id} open ${COMMAND}`,
		);
	});

	it("says how the command is taken out, and the road a merge has", async () => {
		const { call, publishes } = await asked(772);
		await call("review_draft", 772, {
			action: "verdict",
			verdict: "approve",
			body: "/merge",
		});

		expect(await publishes(772)).toContain(
			"Nothing was sent. Say the summary again with verdict, or drop the remark or reply and write it again, without the command, then publish; where the person asked for the merge, say the command alone with review_say, which on a change not their own goes on a line they typed asking for that merge, or their yes.",
		);
	});

	it("is planned as refused, since a plan says what a publish would do", async () => {
		const { call } = await asked(773);
		await call("review_draft", 773, {
			action: "verdict",
			verdict: "approve",
			body: "/merge",
		});

		expect(await call("review_draft", 773, { action: "plan" })).toMatch(
			/^⊘ A review says no merge/,
		);
	});

	it("is refused for that before it is asked whose change it is", async () => {
		const { call, reads, publishes, posts } = session([782]);
		await reads(782);
		await call("review_draft", 782, {
			action: "verdict",
			verdict: "approve",
			body: "/merge",
		});

		expect(await publishes(782)).toMatch(/^⊘ A review says no merge/);
		expect(posts()).toBe(0);
	});

	it("is counted as a post refused, and a plan of it is not", async () => {
		const { call, publishes } = await asked(783);
		await call("review_draft", 783, {
			action: "verdict",
			verdict: "approve",
			body: "/merge",
		});
		const counted: { kind: string; title: string }[] = [];
		setGuardReportSink((report) => void counted.push(report));

		await call("review_draft", 783, { action: "plan" });
		const planned = counted.length;
		await publishes(783);

		expect(planned).toBe(0);
		expect(counted.map((one) => [one.kind, one.title])).toEqual([
			["refused", "Post on Harbour/wharf#783 in the person's name"],
		]);
	});
});

describe("a review that only speaks of the command", () => {
	it.each([
		[774, "Fine by me.\n/merge once the build is green."],
		[785, "/merged upstream already, so this is fine."],
		[786, "/merge-queue docs say otherwise."],
	])(
		"posts, as the queue reads no command in it: %i %j",
		async (pull, body) => {
			const { call, publishes, posts } = await asked(pull);
			await call("review_draft", pull, {
				action: "verdict",
				verdict: "approve",
				body,
			});

			expect(await publishes(pull)).not.toMatch(/^⊘/);
			expect(posts()).toBe(1);
		},
	);

	it("posts a line remark that speaks of it further in", async () => {
		const { call, drafts, publishes } = await asked(787);
		await drafts(787);
		await call("review_draft", 787, {
			action: "finding",
			path: "lib/pool.rb",
			line: 1,
			body: "Not yet.\n/merge after the fix.",
		});

		expect(await publishes(787)).not.toMatch(/^⊘/);
	});
});
