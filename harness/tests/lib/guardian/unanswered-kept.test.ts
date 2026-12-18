/**
 * What a panel left unanswered began crosses a start of its session
 * in another process, read on the session's bus as the person's bell
 * reads it.
 *
 * On 18 December a guard's panel went unanswered and its mark stood
 * on the person's list. Two hours on, the session's harness was laid
 * afresh on a new install: the process that came back held none of
 * it, and the row left the list with no act of the person. So what
 * the panel began is kept in the session's file from the take-back
 * until the person is seen, and the start that finds it refuses as
 * the process before it did and says the mark again as the mark it
 * was: under the same start, with nothing that was not said before,
 * so a reader of presences sees no leaving, no rising and no ring.
 *
 * The same day the mark stood for an hour after its session said it
 * needed nothing of the person: a row with nothing behind it. So the
 * mark comes down as a run ends that leaves no ask of theirs
 * standing, while what the panel began stays: the next call that
 * needs a yes is refused at once, and that refusal says the mark
 * again, as the mark it was.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import {
	keptRowsDir,
	readKeptUnanswered,
} from "../../../lib/guardian/kept-rows.ts";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	restUnanswered,
	settleUnanswered,
	TAKEN_BACK_AFTER_MS,
	takeUpUnanswered,
} from "../../../lib/guardian/unanswered.ts";
import {
	goAway,
	hearLines,
	hold,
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

const GUARD = "t-mark-kept";
const SESSION = "s-mark-kept";
const MINUTE = 60_000;

/** Stops the window's watch. */
let unwatch: () => void;
/** Every want the session said on its bus since its last start, in order. */
let heard: WantEvent[];
/** Cases run, each a day on: the window's last key outlives a case. */
let cases = 0;

/** The window watched and the person's lines heard, as a start at a terminal has them. */
function seesThePerson(): void {
	hearLines();
	unwatch = watchKeys(
		{
			hasUI: true,
			ui: { onTerminalInput: () => () => {} },
		} as unknown as ExtensionContext,
		settleUnanswered,
	);
}

/** A start of the session: its wants on a bus of this process, and what it kept taken up. */
function started(): void {
	const bus = createEventBus();
	heard = [];
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
	takeUpUnanswered(SESSION);
}

/** The process ends and another starts on the session: nothing in memory, its file as it lies. */
function startedAgain(sees = seesThePerson): void {
	unwatch();
	resetUnanswered(true);
	forgetWants();
	resetAway();
	sees();
	started();
}

beforeEach(() => {
	vi.useFakeTimers();
	cases += 1;
	vi.setSystemTime(Date.UTC(2031, 7, cases));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	resetAway();
	setGuardReportSink(() => {});
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
	seesThePerson();
	started();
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

/** Asks under the guard: what its call is told in the end, and whether a panel was shown. */
function asked(): { told: Promise<unknown>; shown: () => boolean } {
	const approval = approvalUnder(GUARD, "Send", () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	let shown = false;
	const told = approval.asked((closer) => {
		shown = true;
		closer.shown?.();
		const closed = new Promise<null>((resolve) => {
			closer.signal.addEventListener("abort", () => resolve(null));
		});
		return waitedOn("approval", "Send", closed, sessionWants(), undefined, {
			choices: [{ value: "allow", label: "Allow" }],
			take: () => {},
		});
	});
	return { told, shown: () => shown };
}

/** Whether a call made now is shown a panel, which is left standing. */
async function asks(): Promise<boolean> {
	const { shown } = asked();
	await vi.advanceTimersByTimeAsync(0);
	return shown();
}

/** The wants standing among `said`, as a presence keeps each. */
const standing = (said: readonly WantEvent[]) =>
	said.flatMap((one) => wantFrom(one) ?? []);

/** A panel raised, left for its ten minutes and taken back: what was said of it. */
async function leftUnanswered(): Promise<WantEvent[]> {
	const first = asked();
	await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS + MINUTE);
	await first.told;
	return [...heard];
}

/** The mark as the session said it once its panel was taken back. */
const markOf = (said: readonly WantEvent[]) => said.at(-1);

describe("what a panel left unanswered began, kept in its session's file", () => {
	it("is written at the take-back: when it went unanswered and the start its mark is said under", async () => {
		const took = Date.now() + TAKEN_BACK_AFTER_MS;
		const said = await leftUnanswered();

		expect(readKeptUnanswered(SESSION)).toEqual({
			since: took,
			began: standing(said)[0]?.since,
		});
	});

	it("goes from the file once the person is seen", async () => {
		await leftUnanswered();

		sawTyping(new Date());

		expect(readKeptUnanswered(SESSION)).toBeUndefined();
	});
});

describe("a start in another process of a session whose panel went unanswered", () => {
	it("says the mark again as it was said: the same start, unanswered, and nothing else", async () => {
		const before = await leftUnanswered();
		await vi.advanceTimersByTimeAsync(2 * 60 * MINUTE);

		startedAgain();

		expect(heard).toEqual([markOf(before)]);
		expect(heard[0]).toMatchObject({ kind: "approval", unanswered: true });
	});

	it("names no want and no count a reader of presences had not read", async () => {
		const before = await leftUnanswered();

		startedAgain();

		const ids = (said: readonly WantEvent[]) =>
			standing(said).map((one) => one.id);
		expect(ids(heard), "the want named").toEqual(ids([before[0] as WantEvent]));
		expect(standing(heard)[0], "no ask, so no count").not.toHaveProperty("ask");
	});

	it("refuses a call that needs a yes at once, as the process before it did", async () => {
		await leftUnanswered();
		startedAgain();

		const { told, shown } = asked();

		expect(await told).toEqual({
			takenBack: expect.stringContaining(
				"a panel here went unanswered for ten minutes, and the person hasn't been seen here since",
			),
		});
		expect(shown(), "a panel for nobody").toBe(false);
		expect(heard, "the refusal says nothing new").toHaveLength(1);
	});

	it("ends the mark and forgets, file and all, once the person is seen", async () => {
		await leftUnanswered();
		startedAgain();
		await vi.advanceTimersByTimeAsync(MINUTE);

		sawTyping(new Date());

		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
		expect(readKeptUnanswered(SESSION)).toBeUndefined();
		expect(await asks(), "the next call asks").toBe(true);
	});

	it("says the mark beneath an ask that stands at the start, and after it under that ask's start", async () => {
		await leftUnanswered();
		unwatch();
		resetUnanswered(true);
		forgetWants();
		resetAway();
		seesThePerson();
		const lower = sessionWants().raise(
			"approval",
			"Held for your word",
			undefined,
			{
				choices: [{ value: "yes", label: "Yes" }],
				take: () => {},
			},
		);

		started();

		expect(heard.map((one) => one.said)).toEqual(["Held for your word"]);
		lower();
		expect(heard.at(-1)).toMatchObject({
			kind: "approval",
			since: (heard[0] as { since: string }).since,
			unanswered: true,
		});
		expect(heard.at(-1)).not.toHaveProperty("ask");
	});

	it("says nothing where the person was seen before the process ended", async () => {
		await leftUnanswered();
		sawTyping(new Date());

		startedAgain();

		expect(heard).toEqual([]);
		expect(await asks(), "its call asks").toBe(true);
	});

	it("forgets where it can see nobody: no window watched and no lines heard", async () => {
		await leftUnanswered();

		startedAgain(() => {
			unwatch = () => {};
			hearLines(false);
		});

		expect(heard, "no mark where nobody could end it").toEqual([]);
		expect(readKeptUnanswered(SESSION)).toBeUndefined();
		expect(await asks(), "each call asks").toBe(true);
	});

	it("says nothing again at a start inside the process that holds it, as a reload is", async () => {
		await leftUnanswered();
		const said = heard.length;

		takeUpUnanswered(SESSION);

		expect(heard).toHaveLength(said);
		expect(sessionWants().stands?.("approval"), "still marked").toBe(true);
	});

	// A log that rolls, a new conversation and a fork carry the process on.
	it("follows the process to the session it carries on as, and leaves the one it was", async () => {
		await leftUnanswered();
		const kept = readKeptUnanswered(SESSION);
		const said = heard.length;

		takeUpUnanswered("s-mark-rolled");

		expect(readKeptUnanswered(SESSION), "the one it was").toBeUndefined();
		expect(readKeptUnanswered("s-mark-rolled")).toEqual(kept);
		expect(heard, "nothing said again").toHaveLength(said);
	});

	it("takes nothing up with the ten minutes off, where no call is refused, and keeps none", async () => {
		await leftUnanswered();
		vi.stubEnv("PI_TAKE_BACK", "off");

		startedAgain();

		expect(heard, "no mark for refusals nothing makes").toEqual([]);
		expect(readKeptUnanswered(SESSION)).toBeUndefined();
	});

	it("finds nothing kept of a panel left where nobody could be seen, so its call asks", async () => {
		startedAgain(() => {
			unwatch = () => {};
			hearLines(false);
		});
		await leftUnanswered();
		expect(readKeptUnanswered(SESSION), "its file").toBeUndefined();

		startedAgain();

		expect(heard).toEqual([]);
		expect(await asks(), "its call asks").toBe(true);
	});
});

describe("the mark of a panel left unanswered, as a run ends", () => {
	/** Whether the launcher is told this session waits on the person. */
	const marked = () => sessionWants().stands?.("approval");

	it("comes down where the run leaves no ask of the person standing, and is kept as down", async () => {
		const said = await leftUnanswered();

		restUnanswered();

		expect(heard.slice(said.length)).toEqual([
			{ kind: "approval", said: null },
		]);
		expect(readKeptUnanswered(SESSION)).toMatchObject({
			began: standing(said)[0]?.since,
			lowered: true,
		});
	});

	it.each([
		[
			"a reply's ask stands",
			() => sessionWants().raise("question", "Which colour?"),
		],
		[
			"the run ended blocked",
			() => sessionWants().raise("blocked", "Blocked on their login"),
		],
		[
			"a secret ask waits on them at home",
			() => sessionWants().raise("secret-ask", "A secret ask waits"),
		],
		[
			"an act is held on a row for their word",
			() =>
				sessionWants().raise("approval", "Held for your word", undefined, {
					choices: [{ value: "yes", label: "Yes" }],
					take: () => {},
				}),
		],
		[
			"a call is held for their return",
			() => {
				goAway("finish the plan");
				hold({ guard: GUARD, title: "Send" });
			},
		],
	])("stays where %s", async (_, asks) => {
		await leftUnanswered();
		asks();
		const said = heard.length;

		restUnanswered();

		expect(marked(), "still marked").toBe(true);
		expect(heard.slice(said), "nothing said of it").toEqual([]);
		expect(readKeptUnanswered(SESSION)).not.toHaveProperty("lowered");
	});

	it("leaves the next call that needs a yes refused at once, and that refusal says the mark again as it was", async () => {
		const said = await leftUnanswered();
		restUnanswered();

		const { told, shown } = asked();

		expect(await told).toEqual({
			takenBack: expect.stringContaining(
				"the person hasn't been seen here since",
			),
		});
		expect(shown(), "a panel for nobody").toBe(false);
		expect(heard.at(-1)).toEqual(markOf(said));
		expect(readKeptUnanswered(SESSION)).not.toHaveProperty("lowered");
	});

	it("comes down again at the end of the run whose call was refused", async () => {
		await leftUnanswered();
		restUnanswered();
		await asked().told;

		restUnanswered();

		expect(marked(), "after the second run's end").toBe(false);
	});

	it("says nothing at a start in another process, which refuses and then says the mark as it was", async () => {
		const said = await leftUnanswered();
		restUnanswered();

		startedAgain();
		const quiet = [...heard];
		await asked().told;

		expect(quiet, "at the start").toEqual([]);
		expect(heard).toEqual([markOf(said)]);
	});

	it("forgets what the panel began once the person is seen, though no mark stands", async () => {
		await leftUnanswered();
		restUnanswered();
		await vi.advanceTimersByTimeAsync(MINUTE);

		sawTyping(new Date());

		expect(readKeptUnanswered(SESSION)).toBeUndefined();
		expect(await asks(), "the next call asks").toBe(true);
	});

	it("does nothing where no panel went unanswered", () => {
		restUnanswered();

		expect(heard).toEqual([]);
		expect(readKeptUnanswered(SESSION)).toBeUndefined();
	});
});
