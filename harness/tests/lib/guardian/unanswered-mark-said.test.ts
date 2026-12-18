/**
 * What a session says on its bus, and so in its presence, once a
 * panel of its own is taken back unanswered: the seam the person's
 * bell reads.
 *
 * The panel's want is one ask, known by its kind, its start and the
 * count of its raising. Taken back, it leaves a mark that the session
 * refuses calls until the person is seen. On 18 December that mark
 * read as an approval raised anew, and the person's shell was asked
 * to sound a second time for one panel. So nothing said after the
 * panel is taken back names a want or a count that was not said
 * while it stood, and the mark says by a field of its own that it
 * asks nothing new.
 *
 * What an older reader can't tell: one that names an ask by its
 * want and its count together reads the mark, which says no count,
 * under another name than the panel's, and nothing said here can
 * mend that for it.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { TAKEN_BACK_AFTER_MS } from "../../../lib/guardian/unanswered.ts";
import { sawTyping } from "../../../lib/internal/away/state.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	waitedOn,
} from "../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";
import { watchedSession } from "./watched-session.ts";

const GUARD = "t-mark-said";
const MINUTE = 60_000;

/** Ends the session a case started. */
let leave: () => void;
/** Every want the session said on its bus, in order. */
let heard: WantEvent[];

beforeEach(() => {
	leave = watchedSession(GUARD, Date.UTC(2031, 6, 1));
	const bus = createEventBus();
	heard = [];
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
});

afterEach(() => {
	leave();
	forgetWants();
});

/**
 * Asks under the guard with a panel nobody answers, its want raised
 * as a gate's panel raises one: an approval with its choices, said
 * once it has stood a few seconds.
 */
function asked(): Promise<unknown> {
	const approval = approvalUnder(GUARD, "Send", () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	return approval.asked((closer) => {
		closer.shown?.();
		const closed = new Promise<null>((resolve) => {
			closer.signal.addEventListener("abort", () => resolve(null));
		});
		return waitedOn("approval", "Send", closed, sessionWants(), undefined, {
			choices: [{ value: "allow", label: "Allow" }],
			take: () => {},
		});
	});
}

/** The wants standing among `said`, as a presence keeps each. */
const standing = (said: readonly WantEvent[]) =>
	said.flatMap((one) => wantFrom(one) ?? []);

/** A panel raised, left for its ten minutes and taken back. */
async function leftUnanswered() {
	const first = asked();
	await vi.advanceTimersByTimeAsync(MINUTE);
	const while_ = heard.length;
	await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);
	await first;
	return { stood: heard.slice(0, while_), after: heard.slice(while_) };
}

describe("a panel taken back unanswered, as its session's bus says it", () => {
	it("says its ask once while it stands, with its choices and its count", async () => {
		const { stood } = await leftUnanswered();

		expect(stood).toHaveLength(1);
		expect(stood[0]).toMatchObject({ kind: "approval", said: "Send" });
		expect(standing(stood)[0]?.ask?.raised).toBeTypeOf("number");
	});

	it("leaves one thing said after it: the mark, under the panel's own start, with no ask", async () => {
		const { stood, after } = await leftUnanswered();
		const panel = standing(stood)[0];

		expect(after).toEqual([
			{
				kind: "approval",
				since: panel?.since,
				said: expect.stringContaining("went unanswered"),
				unanswered: true,
			},
		]);
	});

	it("names no want and no count that was not said while the panel stood", async () => {
		const { stood, after } = await leftUnanswered();
		const ids = (said: readonly WantEvent[]) =>
			standing(said).map((one) => one.id);
		const counts = (said: readonly WantEvent[]) =>
			standing(said).flatMap((one) => one.ask?.raised ?? []);

		expect(ids(after), "the wants named").toEqual(ids(stood));
		expect(counts(after), "the raisings counted").toEqual([]);
	});

	it("is kept in a presence as a mark that went unanswered and offers nothing", async () => {
		const { after } = await leftUnanswered();
		const [mark] = standing(after);

		expect(mark).toMatchObject({ kind: "approval", unanswered: true });
		expect(mark).not.toHaveProperty("ask");
		expect(mark).not.toHaveProperty("held");
	});

	it("still marks the session until the person is seen, and ends then", async () => {
		await leftUnanswered();
		expect(sessionWants().stands?.("approval"), "refusing").toBe(true);
		await vi.advanceTimersByTimeAsync(MINUTE);

		sawTyping(new Date());

		expect(sessionWants().stands?.("approval"), "with them back").toBe(false);
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
	});
});
