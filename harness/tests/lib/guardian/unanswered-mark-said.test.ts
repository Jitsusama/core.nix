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

import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	settleUnanswered,
	TAKEN_BACK_AFTER_MS,
} from "../../../lib/guardian/unanswered.ts";
import {
	hearLines,
	resetAway,
	sawTyping,
} from "../../../lib/internal/away/state.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	waitedOn,
} from "../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";
import { watchKeys } from "../../../lib/ui/dock.ts";

const GUARD = "t-mark-said";
const MINUTE = 60_000;

/** Stops the window's watch. */
let unwatch: () => void;
/** Every want the session said on its bus, in order. */
let heard: WantEvent[];

beforeEach(() => {
	vi.useFakeTimers();
	vi.setSystemTime(Date.UTC(2031, 6, 1));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	resetAway();
	setGuardReportSink(() => {});
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
	// As away mode and the panel lifecycle do at a session's start.
	hearLines();
	unwatch = watchKeys(
		{
			hasUI: true,
			ui: { onTerminalInput: () => () => {} },
		} as unknown as ExtensionContext,
		settleUnanswered,
	);
	const bus = createEventBus();
	heard = [];
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
});

afterEach(() => {
	unwatch();
	vi.useRealTimers();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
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
