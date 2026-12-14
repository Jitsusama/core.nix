/**
 * An approving review that goes on a change the person's list of
 * authors doesn't cover is said as a landing, so they are shown it,
 * and their word from away takes it back.
 *
 * Since 14 December a session the person is behind posts with no word
 * typed for it, so an approval of a colleague's change went with
 * nothing telling them of it: the one post of the four that lets
 * another's change merge. It still goes at once; what changes is that
 * it is said where they read what their sessions landed, with the
 * review's id, so it can be dismissed on their word.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { link, REFUSED, session, WINDOW } from "../../support/asked-review.ts";

const LANDED = "session:landed:v1";
const ASKED = "session:approval-withdraw:v1";

/** A window on a session of its own, whose log holds `lines` as said to it. */
const windowHolding = (...lines: string[]) => {
	const sessionManager = SessionManager.inMemory(process.cwd());
	for (const text of lines) {
		sessionManager.appendMessage({
			role: "user",
			content: text,
			timestamp: Date.now(),
		});
	}
	return { ...WINDOW, sessionManager };
};

/** What the host answers a review posted on `pull`: its id, where given. */
const reviewed = (pull: number, id?: number) => ({
	[`--method POST repos/Harbour/world/pulls/${pull}/reviews`]: {
		stdout: JSON.stringify(id === undefined ? {} : { id }),
	},
});

/**
 * A session over morgan's change `pull`, driven from the window `ctx`,
 * its host answering `more` beside the change.
 */
const over = (pull: number, ctx: object, more: object = reviewed(pull, 77)) => {
	const made = session([pull], more);
	/** Read the change, draft a review of it and publish that. */
	const reviews = async (verdict = "approve") => {
		await made.call("review_see", pull, { action: "diff" }, ctx);
		await made.call(
			"review_draft",
			pull,
			{ action: "verdict", verdict, body: "Looks fine in the shallow end." },
			ctx,
		);
		return made.call("review_draft", pull, { action: "publish" }, ctx);
	};
	const says = () =>
		made.call(
			"review_say",
			pull,
			{ action: "comment", body: "Rebased onto main." },
			ctx,
		);
	/** Each landing the session said on pi's bus, oldest first. */
	const landings = () =>
		made.stub.emitted
			.filter((one) => one.event === LANDED)
			.map((one) => one.data);
	/** The calls that asked the host to dismiss a review. */
	const dismissals = () =>
		made.stub.commands.filter((command) =>
			command.some((part) => part.endsWith("/dismissals")),
		);
	/** The person's Withdraw of the landing said first, as the mesh hands it on. */
	const withdraws = async () => {
		made.stub.fire(ASKED, landings()[0]);
		await vi.waitFor(() =>
			expect(landings(), "the landing is said again").toHaveLength(2),
		);
		return landings()[1];
	};
	return { ...made, reviews, says, landings, dismissals, withdraws };
};

/** Keep `authors` as the person's list in the package config. */
const listing = (authors: unknown) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting: { authors } } } }),
	);
};

afterEach(() => rmSync(packageConfigPath(), { force: true }));

/** The landing an approval of `pull` is said as, with `more` of its own. */
const approvalOf = (pull: number, more: object) => ({
	at: expect.any(String),
	ref: `world#${pull}`,
	what: `Approved Harbour/world#${pull}`,
	approval: { change: link(pull), author: "morgan", ...more },
});

describe("an approving review on a change the list doesn't cover", () => {
	it("is said as a landing, with its review and the person's newest line", async () => {
		const { reviews, landings } = over(
			3201,
			windowHolding(
				"have a look at what morgan is doing with the pool",
				`keep on approving ${link(3201)} each time a push holds it`,
			),
		);

		expect(await reviews()).not.toMatch(REFUSED);

		expect(landings()).toEqual([
			approvalOf(3201, {
				review: "77",
				on: `keep on approving ${link(3201)} each time a push holds it`,
			}),
		]);
	});

	it("cuts a long line of theirs to two hundred characters", async () => {
		const { reviews, landings } = over(
			3202,
			windowHolding(`approve ${link(3202)} ${"and say why ".repeat(40)}`),
		);

		await reviews();

		const [said] = landings() as { approval: { on: string } }[];
		expect(said?.approval.on ?? "").toMatch(
			/^approve \S+ and say why .*\.\.\.$/,
		);
		expect(said?.approval.on.length).toBeLessThanOrEqual(200);
		expect(said?.approval.on.length).toBeGreaterThan(190);
	});

	it("says none for another verdict or a remark", async () => {
		const ctx = windowHolding(`review ${link(3204)}`);
		const { reviews, says, landings, posts } = over(3204, ctx);

		await reviews("comment");
		await reviews("request-changes");
		await says();

		expect(posts()).toBe(3);
		expect(landings()).toEqual([]);
	});

	it("says none where the change's author is on the list", async () => {
		listing([{ author: "morgan" }]);
		const { reviews, landings, posts } = over(
			3205,
			windowHolding(`approve ${link(3205)}`),
		);

		await reviews();

		expect(posts()).toBe(1);
		expect(landings()).toEqual([]);
	});
});

describe("an approving review from a session only its node vouches for", () => {
	useStandInNode();

	it("is said with no line of the person's", async () => {
		await node(() => [
			JSON.stringify({
				Ok: {
					StartedOwn: {
						held: "hold-9",
						by: "unknown",
						at: Date.now() - 60_000,
						asked: {
							by: "person",
							at: Date.now() - 60_040,
							words: "c".repeat(64),
							from: "home",
						},
					},
				},
			}),
		]);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, `${dir}/worker.sock`);
		const { reviews, landings } = over(3203, windowHolding());

		expect(await reviews()).not.toMatch(REFUSED);

		expect(landings()).toEqual([approvalOf(3203, { review: "77" })]);
	});
});

describe("the person's word to take an approval back", () => {
	it("dismisses the review at its host and says the landing again", async () => {
		const { reviews, landings, dismissals, withdraws } = over(
			3211,
			windowHolding(`approve ${link(3211)}`),
		);
		await reviews();
		const [said] = landings() as { at: string }[];

		const again = await withdraws();

		expect(dismissals()).toHaveLength(1);
		expect(dismissals()[0]).toEqual(
			expect.arrayContaining([
				"PUT",
				"repos/Harbour/world/pulls/3211/reviews/77/dismissals",
			]),
		);
		expect(again).toEqual({
			...approvalOf(3211, {
				review: "77",
				on: `approve ${link(3211)}`,
				withdrawn: { at: expect.any(String), how: "dismissed" },
			}),
			at: said?.at,
		});
	});

	it("says the host's refusal where it refuses", async () => {
		const { reviews, withdraws } = over(
			3212,
			windowHolding(`approve ${link(3212)}`),
			{
				...reviewed(3212, 78),
				"reviews/78/dismissals": {
					code: 1,
					stderr: "HTTP 422: Can not dismiss a dismissed pull request review",
				},
			},
		);
		await reviews();

		const again = (await withdraws()) as {
			approval: { withdrawn: { how: string } };
		};

		expect(again.approval.withdrawn.how).toContain(
			"Can not dismiss a dismissed pull request review",
		);
	});

	it("sends nothing for a review its host gave no id, and says so", async () => {
		const { reviews, dismissals, withdraws } = over(
			3213,
			windowHolding(`approve ${link(3213)}`),
			reviewed(3213),
		);
		await reviews();

		const again = (await withdraws()) as {
			approval: { withdrawn: { how: string } };
		};

		expect(dismissals()).toEqual([]);
		expect(again.approval.withdrawn.how).toBe(
			"its host gave the review no id, so it can't be taken back from here",
		);
	});

	it("takes back once: a second word for the same approval does nothing", async () => {
		const { reviews, landings, dismissals, withdraws, stub } = over(
			3214,
			windowHolding(`approve ${link(3214)}`),
		);
		await reviews();
		const again = await withdraws();

		stub.fire(ASKED, again);
		stub.fire(ASKED, { at: "2026-12-14T06:00:00.000Z", ref: "x#1", what: "y" });
		// One turn of the loop, in which a dismissal wrongly begun would
		// have reached the host's stand-in.
		await new Promise((done) => setImmediate(done));

		expect(dismissals()).toHaveLength(1);
		expect(landings()).toHaveLength(2);
	});
});
