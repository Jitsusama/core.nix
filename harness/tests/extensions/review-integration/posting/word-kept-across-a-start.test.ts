/**
 * The word a review went on is kept while pi starts again.
 *
 * A review the person asked for goes on their line, and for a day a
 * remark or a later review of the same change goes on it too. That
 * word lived in the process alone, so each start cost them a second
 * line for a change they had given their word on. It is kept in the
 * record that keeps an ask: as its change, its host, when it was
 * typed and the last verdict sent, out of the record while anything
 * is being sent, and ended for good by whatever ends it.
 *
 * Each case runs as a pi whose home is its own folder, on a machine
 * that keeps asks (support/kept-asks.ts).
 */

import { describe, expect, it, vi } from "vitest";
import {
	answered,
	link,
	REFUSED,
	session,
	told,
} from "../../support/asked-review.ts";
import {
	begins,
	KEEPS,
	keepsAsks,
	record,
	type Stub,
	startsAgain,
} from "../../support/kept-asks.ts";

keepsAsks();

/** A note on what changed since the review. */
const NOTE = { action: "comment", body: "The fix reads right." };

describe.skipIf(!KEEPS)(
	"the word a review went on, after pi starts again",
	() => {
		/** A session whose review of `pull` went on his ask, begun as pi starts. */
		const reviewed = async (pull: number, more: object = {}) => {
			const made = session([pull], more);
			await begins(made.stub);
			made.hears(`review ${link(pull)}`);
			await made.reviews(pull);
			return made;
		};

		it("reaches a remark on the change, with no second word, once it is read again", async () => {
			const { stub, reads, call, posts } = await reviewed(340);

			await startsAgain(stub);
			await reads(340);
			const said = await call("review_say", 340, NOTE);

			expect(said).not.toMatch(REFUSED);
			expect(posts()).toBe(2);
		});

		it("tells him when the line was typed, never its words", async () => {
			vi.useFakeTimers({
				now: Date.parse("2026-03-04T05:06:07Z"),
				toFake: ["Date"],
			});
			const { stub, reads, call } = await reviewed(341);
			await startsAgain(stub);
			await reads(341);
			told.length = 0;

			await call("review_say", 341, NOTE);

			expect(told).toEqual([
				"Going ahead with review_say on Harbour/world#341 on your earlier word for a review of it: a line typed at 2026-03-04 05:06Z, kept while pi started again",
			]);
		});

		it("holds the session to reading the change again: nothing more is asked of him", async () => {
			const { stub, call, posts } = await reviewed(342);

			await startsAgain(stub);
			const unread = await call("review_say", 342, NOTE);

			expect(unread).toMatch(REFUSED);
			expect(unread).toContain(
				"Read it with review_see diff and say it again: nothing more is asked of the person.",
			);
			expect(posts()).toBe(1);
		});

		it("still stands after a second start", async () => {
			const { stub, reads, call, posts } = await reviewed(343);

			await startsAgain(stub);
			await startsAgain(stub);
			await reads(343);

			expect(await call("review_say", 343, NOTE)).not.toMatch(REFUSED);
			expect(posts()).toBe(2);
		});

		it("lapses a day from when he typed it, however often pi started since", async () => {
			vi.useFakeTimers({
				now: Date.parse("2026-03-04T05:06:07Z"),
				toFake: ["Date"],
			});
			const { stub, reads, call, posts } = await reviewed(344);
			vi.setSystemTime(Date.parse("2026-03-05T05:06:08Z"));

			await startsAgain(stub);
			await reads(344);

			expect(await call("review_say", 344, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		});

		it.each(["hold off", "don't reply to morgan", "no replies on that one"])(
			"is ended for good by a line of his typed before the start: %s",
			async (line) => {
				const { stub, hears, reads, call, posts } = await reviewed(345);
				hears(line);

				await startsAgain(stub);
				await reads(345);

				expect(await call("review_say", 345, NOTE)).toMatch(REFUSED);
				expect(posts()).toBe(1);
			},
		);

		it("reaches nothing after a start once a remark's send failed, which may have landed", async () => {
			const send = { code: 1, stderr: "HTTP 502" };
			const { stub, reads, call, posts } = await reviewed(346, {
				"--method POST repos/Harbour/world/issues/346/comments": send,
			});
			await call("review_say", 346, NOTE);

			await startsAgain(stub);
			await reads(346);

			expect(await call("review_say", 346, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(2);
		});

		it("is out of the record while a remark goes on it, so a start in between doubles none", async () => {
			const { stub, call } = await reviewed(347);
			let seen: string | undefined;
			const posting = vi
				.spyOn(stub.commands, "push")
				.mockImplementation(function (this: string[][], ...ran: string[][]) {
					if (ran.some((command) => command.includes("POST"))) {
						seen ??= record();
					}
					return Array.prototype.push.apply(this, ran);
				});

			await call("review_say", 347, NOTE);
			posting.mockRestore();

			expect(seen, "the record as the remark went").not.toContain('"went"');
			expect(record(), "the record once it landed").toContain(
				'"went":[{"key":"harbour/world#347",',
			);
		});

		it("is out of the record while a later review goes on it", async () => {
			const { stub, reads, drafts, publishes } = await reviewed(348);
			await reads(348);
			await drafts(348, "approve");
			let seen: string | undefined;
			const posting = vi
				.spyOn(stub.commands, "push")
				.mockImplementation(function (this: string[][], ...ran: string[][]) {
					if (ran.some((command) => command.includes("POST"))) {
						seen ??= record();
					}
					return Array.prototype.push.apply(this, ran);
				});

			await publishes(348);
			posting.mockRestore();

			expect(seen, "the record as the review went").not.toContain('"went"');
			expect(record(), "the record once it landed").toContain(
				'"verdict":"approve"',
			);
		});

		it("holds no word of the line typed, nor the page, nor the head read", async () => {
			const { stub, hears, reviews } = session([349]);
			await begins(stub);
			hears(`leave a blistering review on ${link(349)} please`);
			await reviews(349);

			const kept = record() ?? "";

			expect(kept).toMatch(
				/"went":\[\{"key":"harbour\/world#349","at":\d+,"host":"github\.com","verdict":"comment"\}\]/,
			);
			expect(kept).not.toContain("blistering");
			expect(kept).not.toContain("abc1234");
			expect(kept).not.toContain("https://");
		});

		it("reaches no change of the same name on another host after the start", async () => {
			const own = answered(351);
			const { stub, hears, reviews, reads, call, posts } = session([], own);
			await begins(stub);
			hears(`review ${link(351)}`);
			await reviews(351);
			const there = own["Harbour/world/pulls/351"] as { stdout: string };
			there.stdout = JSON.stringify({
				...JSON.parse(there.stdout),
				html_url: "https://git.example.com/Harbour/world/pull/351",
			});

			await startsAgain(stub);
			await reads(351);

			expect(await call("review_say", 351, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		});

		it("says after the start what the last review sent on it was", async () => {
			const { stub, hears, reviews } = session([352]);
			await begins(stub);
			hears(`review ${link(352)}`);
			await reviews(352, "request-changes");

			await startsAgain(stub);
			told.length = 0;
			await reviews(352, "approve");

			expect(told[0]).toContain(
				"The last review posted on it from here was a request for changes.",
			);
		});

		/** The record as the first thing `run` sends reaches the host. */
		const recordAsItSends = async (stub: Stub, run: () => Promise<unknown>) => {
			let seen: string | undefined;
			const posting = vi
				.spyOn(stub.commands, "push")
				.mockImplementation(function (this: string[][], ...ran: string[][]) {
					if (ran.some((command) => command.includes("POST"))) {
						seen ??= record();
					}
					return Array.prototype.push.apply(this, ran);
				});
			await run();
			posting.mockRestore();
			return seen;
		};

		it("is out of the record while a review goes on a second ask of the change", async () => {
			const { stub, hears, reads, drafts, publishes } = await reviewed(353);
			hears(`review ${link(353)} again`);
			await reads(353);
			await drafts(353, "approve");

			const seen = await recordAsItSends(stub, () => publishes(353));

			expect(seen, "the record as the review went").not.toContain('"went"');
			expect(record(), "the record once it landed").toContain(
				'"went":[{"key":"harbour/world#353",',
			);
		});

		it("is out of the record while a remark goes on a line he typed for it", async () => {
			const { stub, hears, call } = await reviewed(354);
			hears(`comment on ${link(354)} that the fix reads right`);
			told.length = 0;

			const seen = await recordAsItSends(stub, () =>
				call("review_say", 354, NOTE),
			);

			expect(told.join("\n")).not.toContain("your earlier word");
			expect(seen, "the record as the remark went").not.toContain('"went"');
			expect(record(), "the record once it landed").toContain(
				'"went":[{"key":"harbour/world#354",',
			);
		});

		it("never stands where he typed a no to remarks as the review was written", async () => {
			const { stub, hears, reviews, reads, call, posts } = session([355]);
			await begins(stub);
			hears(`review ${link(355)}`);
			hears("no replies on that one");
			await reviews(355);

			await startsAgain(stub);
			await reads(355);

			expect(await call("review_say", 355, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		});

		it("lapses a day from his line though pi started again within the day", async () => {
			vi.useFakeTimers({
				now: Date.parse("2026-03-04T05:06:07Z"),
				toFake: ["Date"],
			});
			const { stub, reads, call, posts } = await reviewed(356);
			vi.setSystemTime(Date.parse("2026-03-04T17:00:00Z"));
			await startsAgain(stub);
			vi.setSystemTime(Date.parse("2026-03-05T05:06:08Z"));
			await reads(356);

			expect(await call("review_say", 356, NOTE)).toMatch(REFUSED);
			expect(posts()).toBe(1);
		});

		it("reaches nothing after a start once a later review's send failed on it", async () => {
			const send = { code: 0, stderr: "" };
			const { stub, reads, drafts, publishes, posts } = await reviewed(357, {
				"--method POST repos/Harbour/world/pulls/357/reviews": send,
			});
			await reads(357);
			await drafts(357, "approve");
			Object.assign(send, { code: 1, stderr: "HTTP 502" });
			await publishes(357);
			Object.assign(send, { code: 0, stderr: "" });

			await startsAgain(stub);
			await reads(357);

			expect(await publishes(357)).toMatch(REFUSED);
			expect(posts()).toBe(2);
		});

		it("reaches nothing after a start once a second ask's send failed while it stood", async () => {
			const send = { code: 0, stderr: "" };
			const { stub, hears, reviews, reads, drafts, publishes, posts } =
				await reviewed(358, {
					"--method POST repos/Harbour/world/pulls/358/reviews": send,
				});
			hears(`review ${link(358)} again`);
			Object.assign(send, { code: 1, stderr: "HTTP 502" });
			await reviews(358, "approve");
			Object.assign(send, { code: 0, stderr: "" });

			await startsAgain(stub);
			await reads(358);
			await drafts(358, "approve");

			expect(await publishes(358)).toMatch(REFUSED);
			expect(posts()).toBe(2);
		});

		it("still stands for another change once a later review's send failed on one", async () => {
			const send = { code: 0, stderr: "" };
			const { hears, reviews, reads, drafts, publishes } = await reviewed(359, {
				...answered(360),
				"--method POST repos/Harbour/world/pulls/359/reviews": send,
			});
			hears(`review ${link(360)}`);
			await reviews(360);
			await reads(359);
			await drafts(359, "approve");
			Object.assign(send, { code: 1, stderr: "HTTP 502" });

			await publishes(359);

			expect(record()).toContain('"key":"harbour/world#360"');
			expect(record()).not.toContain('"key":"harbour/world#359"');
		});

		it("tells the session it stands through a start, where it is kept", async () => {
			const { hears, reviews, stub } = session([361]);
			await begins(stub);
			hears(`review ${link(361)}`);

			const said = await reviews(361);

			expect(said).toContain("until the person says not to.");
			expect(said).not.toContain("starts again");
		});

		// Joel, 10 December 2026: a cloud machine is treated as his own is.
		it("is kept on a worker machine as it is at home", async () => {
			vi.stubEnv("MYCELIUM_WORKER_SOCKET", "/run/node/worker.sock");
			const { stub, reads, call, posts } = await reviewed(350);

			await startsAgain(stub);
			await reads(350);

			expect(await call("review_say", 350, NOTE)).not.toMatch(REFUSED);
			expect(posts()).toBe(2);
		});
	},
);
