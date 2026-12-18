/**
 * A start a session asked for, kept from the ask until it is made or
 * the session stays, and whether one waits, as whoever asks reads it.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	keepStartAsked,
	startAskedWaits,
} from "../../../../lib/internal/reload/start-asked.ts";

interface Asked {
	readonly tree: string;
}

const ASKED: Asked = { tree: "/trees/mine/harness" };

const forgets: (() => void)[] = [];

afterEach(() => {
	for (const forget of forgets.splice(0)) forget();
});

/** A seat whose run that asked is under way, its node not yet answering. */
function seat() {
	const state = { underWay: true, leaving: false };
	const made: Asked[] = [];
	const told: string[] = [];
	let answer: (stayed: string | undefined) => void = () => {};
	const kept = keepStartAsked<Asked>({
		underWay: () => state.underWay,
		leaving: () => state.leaving,
		make: (asked) => {
			made.push(asked);
			return new Promise((resolve) => {
				answer = resolve;
			});
		},
		stayed: (asked, why) => {
			told.push(`${asked.tree}: ${why}`);
		},
	});
	forgets.push(kept.forget);
	/** Its node answers: the seat stays for `why`, or is on its way out. */
	const answers = async (why?: string) => {
		state.leaving = why === undefined;
		answer(why);
		await new Promise<void>((resolve) => setImmediate(resolve));
	};
	/** The run that asked ends, as its seat's follower hears it. */
	const runEnds = () => {
		state.underWay = false;
		return kept.runEnded();
	};
	return { kept, state, made, told, answers, runEnds };
}

describe("a start a session asked for", () => {
	it("waits for nothing before it is asked for", () => {
		const { kept, runEnds } = seat();

		expect(kept.waits(), "none was asked for").toBe(false);
		expect(runEnds(), "no start is made").toBe(false);
	});

	it("waits from the ask until its node's answer leaves the session here", async () => {
		const { kept, made, told, answers, runEnds } = seat();

		kept.ask(ASKED);
		expect(kept.waits(), "while the run that asked goes on").toBe(true);
		expect(made, "nothing is made under that run").toEqual([]);

		expect(runEnds(), "the start is made as the run ends").toBe(true);
		expect(made).toEqual([ASKED]);
		expect(kept.waits(), "while its node is asked").toBe(true);

		await answers("its node wouldn't start it again");
		expect(kept.waits(), "refused, it waits no more").toBe(false);
		expect(told).toEqual([
			"/trees/mine/harness: its node wouldn't start it again",
		]);
	});

	it("is made once", async () => {
		const { kept, made, answers, runEnds } = seat();
		kept.ask(ASKED);
		runEnds();
		await answers("text is typed and unsent");

		expect(runEnds(), "a later run's end makes none").toBe(false);
		expect(made).toHaveLength(1);
	});

	it("waits on while the seat is on its way out, and no more once its quit didn't hold", async () => {
		const { kept, state, told, answers, runEnds } = seat();
		kept.ask(ASKED);
		runEnds();

		await answers();
		expect(kept.waits(), "on its way out").toBe(true);
		expect(told, "the pi the start makes says what runs").toEqual([]);

		state.leaving = false;
		expect(kept.waits(), "its quit didn't hold").toBe(false);
	});

	it("waits no more once dropped, as a run stopped drops it", () => {
		const { kept, made, runEnds } = seat();
		kept.ask(ASKED);

		expect(kept.drop(), "one was kept").toBe(true);
		expect(kept.drop(), "and none is now").toBe(false);
		expect(kept.waits(), "none waits").toBe(false);
		expect(runEnds(), "the run's end makes no start").toBe(false);
		expect(made).toEqual([]);
	});

	it("stays kept and waits no more where its run's end made no start, until a run is under way again", () => {
		const { kept, state, made, runEnds } = seat();
		kept.ask(ASKED);

		// The seat was busy with another start as the run ended, so
		// nothing told it the run had: what was sent back may go.
		state.underWay = false;
		expect(kept.waits(), "no run is left for it to wait out").toBe(false);

		state.underWay = true;
		expect(kept.waits(), "the next run is its to wait out").toBe(true);
		expect(runEnds(), "that run's end makes the start").toBe(true);
		expect(made).toEqual([ASKED]);
	});

	it("is said to whoever asks of the session, until its seat forgets it", () => {
		expect(startAskedWaits(), "no seat keeps one").toBe(false);
		const { kept } = seat();

		kept.ask(ASKED);
		expect(startAskedWaits(), "its seat keeps one").toBe(true);

		kept.forget();
		expect(startAskedWaits(), "a follower that stopped says nothing").toBe(
			false,
		);
	});

	it("leaves a newer seat's word standing when an older one forgets", () => {
		const older = seat();
		const newer = seat();
		newer.kept.ask(ASKED);

		older.kept.forget();

		expect(startAskedWaits(), "the newer seat's still waits").toBe(true);
	});
});
