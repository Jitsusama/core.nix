/**
 * What a session knows of itself being stuck, weighed into the one
 * word it says: the six cases, when each begins and when it is taken
 * back.
 */
import { describe, expect, it } from "vitest";
import { ASK_AGAIN_MS } from "../../../lib/mesh/owed.ts";
import {
	createStuckWatch,
	REFUSED_IN_A_ROW,
	STEP_SILENT_MS,
	type StuckAround,
} from "../../../lib/mesh/own-stuck.ts";

const T = Date.parse("2026-12-16T17:00:00.000Z");
const MINUTE = 60_000;

/** Nothing around the session that holds it. */
const NOTHING: StuckAround = {
	held: [],
	silent: [],
	waits: [],
	panelOpen: false,
};

const around = (over: Partial<StuckAround>): StuckAround => ({
	...NOTHING,
	...over,
});

describe("a session that is not stuck", () => {
	it("says nothing at rest with nothing out", () => {
		expect(createStuckWatch(T).word(NOTHING, T + MINUTE)).toBe(undefined);
	});

	it("says nothing in a run whose steps keep coming", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.stepped(T + MINUTE, "bash", "pnpm test");

		expect(watch.word(NOTHING, T + 2 * MINUTE)).toBe(undefined);
	});
});

describe("turn-failed", () => {
	it("is said once a run that ended on a failed model call has settled", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.answered(T + MINUTE, { error: "529 overloaded\nretry later" });
		watch.runEnded(T + MINUTE);
		// pi may yet try the call again by itself.
		expect(watch.word(NOTHING, T + MINUTE)).toBe(undefined);

		watch.settled(false);

		expect(watch.word(NOTHING, T + 5 * MINUTE)).toEqual({
			why: "turn-failed",
			since: T + MINUTE,
			of: "529 overloaded\nretry later",
		});
	});

	it("is not said of a run its person stopped, or one that ended well", () => {
		const stopped = createStuckWatch(T);
		stopped.runBegan(T);
		stopped.answered(T + MINUTE, { error: "aborted" });
		stopped.runEnded(T + MINUTE);
		stopped.settled(true);
		const well = createStuckWatch(T);
		well.runBegan(T);
		well.answered(T + MINUTE, undefined);
		well.runEnded(T + MINUTE);
		well.settled(false);

		expect(stopped.word(NOTHING, T + 5 * MINUTE)).toBe(undefined);
		expect(well.word(NOTHING, T + 5 * MINUTE)).toBe(undefined);
	});

	it("is taken back as the next run starts", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.answered(T + MINUTE, { error: "overloaded" });
		watch.runEnded(T + MINUTE);
		watch.settled(false);

		watch.runBegan(T + 2 * MINUTE);

		expect(watch.word(NOTHING, T + 3 * MINUTE)).toBe(undefined);
	});
});

describe("calls-refused", () => {
	const refuse = (watch: ReturnType<typeof createStuckWatch>, at: number) => {
		watch.refused(at, "commit", `Commit ${at - T}`);
		watch.callEnded(at);
	};

	it("is said once calls were refused in a row, since the first, naming the newest", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		for (let n = 1; n < REFUSED_IN_A_ROW; n++) refuse(watch, T + n);
		expect(watch.word(NOTHING, T + MINUTE)).toBe(undefined);

		refuse(watch, T + REFUSED_IN_A_ROW);

		expect(REFUSED_IN_A_ROW).toBe(3);
		expect(watch.word(NOTHING, T + MINUTE)).toEqual({
			why: "calls-refused",
			since: T + 1,
			of: "commit: Commit 3",
		});
	});

	it("is taken back when a call runs", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		for (let n = 1; n <= REFUSED_IN_A_ROW; n++) refuse(watch, T + n);

		watch.callEnded(T + 10);

		expect(watch.word(NOTHING, T + MINUTE)).toBe(undefined);
	});

	it("counts no row across a call that ran between", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		refuse(watch, T + 1);
		refuse(watch, T + 2);
		watch.callEnded(T + 3);
		refuse(watch, T + 4);

		expect(watch.word(NOTHING, T + MINUTE)).toBe(undefined);
	});

	// Calls made side by side end in any order: each refusal has one
	// end of its own, and only an end beyond those says a call ran.
	it("counts calls refused side by side, whichever ends first", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		for (let n = 1; n <= REFUSED_IN_A_ROW; n++) {
			watch.refused(T + n, "push", "Push");
		}
		for (let n = 1; n <= REFUSED_IN_A_ROW; n++) watch.callEnded(T + 10);

		expect(watch.word(NOTHING, T + MINUTE)?.why).toBe("calls-refused");
	});

	it("is taken back as the next run starts", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		for (let n = 1; n <= REFUSED_IN_A_ROW; n++) refuse(watch, T + n);
		watch.runEnded(T + MINUTE);

		watch.runBegan(T + 2 * MINUTE);

		expect(watch.word(NOTHING, T + 3 * MINUTE)).toBe(undefined);
	});
});

describe("call-held", () => {
	const held = [
		{ id: 2, title: "Push the branch", at: new Date(T + MINUTE).toISOString() },
		{ id: 1, title: "Send the note", at: new Date(T - MINUTE).toISOString() },
	];

	it("is said at rest of the call held longest, since it rests", () => {
		const watch = createStuckWatch(T);

		expect(watch.word(around({ held }), T + 5 * MINUTE)).toEqual({
			why: "call-held",
			since: T,
			of: "#1 Send the note",
		});
	});

	it("is said since the hold where it was at rest before it", () => {
		const watch = createStuckWatch(T);

		expect(
			watch.word(around({ held: held.slice(0, 1) }), T + 5 * MINUTE)?.since,
		).toBe(T + MINUTE);
	});

	// A cell that had a call held and carried on is not stuck.
	it("is not said while a run goes on, or a job of its own runs", () => {
		const running = createStuckWatch(T);
		running.runBegan(T);
		const waiting = createStuckWatch(T);

		expect(running.word(around({ held }), T + MINUTE)).toBe(undefined);
		expect(
			waiting.word(
				around({ held, waits: [{ job: "j1", label: "a build" }] }),
				T + MINUTE,
			),
		).toBe(undefined);
	});

	it("is taken back when no call is held", () => {
		const watch = createStuckWatch(T);
		watch.word(around({ held }), T + MINUTE);

		expect(watch.word(NOTHING, T + 2 * MINUTE)).toBe(undefined);
	});
});

describe("peer-silent", () => {
	const silent = [
		{ id: "c9314673", sent: T + MINUTE, waitingOn: ["KP0L6A", "VTE40Q"] },
		{ id: "5226cacf", sent: T + 2 * MINUTE, waitingOn: ["VTE40Q"] },
	];

	it("is said at rest of the question out longest, since its five minutes passed", () => {
		const watch = createStuckWatch(T);

		expect(watch.word(around({ silent }), T + 10 * MINUTE)).toEqual({
			why: "peer-silent",
			since: T + MINUTE + ASK_AGAIN_MS,
			of: "[c9314673] to KP0L6A, VTE40Q",
		});
	});

	it("is said since its run ended where that came later", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.runEnded(T + 20 * MINUTE);
		watch.settled(false);

		expect(watch.word(around({ silent }), T + 21 * MINUTE)?.since).toBe(
			T + 20 * MINUTE,
		);
	});

	// A run that ended may be tried again or carried on by pi itself:
	// a word said between the two would be taken back seconds later.
	it("is not said of a run that ended until pi has settled after it", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.runEnded(T + 20 * MINUTE);

		expect(watch.word(around({ silent }), T + 21 * MINUTE)).toBe(undefined);
	});

	// A cell that asked and carried on is not stuck.
	it("is not said while a run goes on, or a job of its own runs", () => {
		const running = createStuckWatch(T);
		running.runBegan(T);
		const waiting = createStuckWatch(T);

		expect(running.word(around({ silent }), T + 10 * MINUTE)).toBe(undefined);
		expect(
			waiting.word(
				around({ silent, waits: [{ job: "j1", label: "a build" }] }),
				T + 10 * MINUTE,
			),
		).toBe(undefined);
	});
});

describe("job-late", () => {
	const until = new Date(T + 10 * MINUTE).toISOString();
	const since = new Date(T).toISOString();

	it("is said of a job past the limit it was given, since that limit", () => {
		const watch = createStuckWatch(T);
		const waits = [{ job: "j1", label: "nix build .#check", since, until }];
		expect(watch.word(around({ waits }), T + 10 * MINUTE - 1)).toBe(undefined);

		expect(watch.word(around({ waits }), T + 11 * MINUTE)).toEqual({
			why: "job-late",
			since: T + 10 * MINUTE,
			of: "nix build .#check",
		});
	});

	// A long job is honest work: only a limit passed says it is late.
	it("is never said of a job given no limit, however long it runs", () => {
		const watch = createStuckWatch(T);
		const waits = [{ job: "j1", label: "a long build", since }];

		expect(watch.word(around({ waits }), T + 600 * MINUTE)).toBe(undefined);
	});

	it("is said in a run as at rest, and taken back when the job ends", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		const waits = [{ job: "j1", label: "a build", since, until }];

		expect(watch.word(around({ waits }), T + 11 * MINUTE)?.why).toBe(
			"job-late",
		);
		expect(watch.word(NOTHING, T + 11 * MINUTE)).toBe(undefined);
	});
});

describe("step-silent", () => {
	it("is said of a step with no sign for fifteen minutes, since then", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.stepped(T + MINUTE, "bash", "cargo test");
		expect(watch.word(NOTHING, T + MINUTE + STEP_SILENT_MS - 1)).toBe(
			undefined,
		);

		expect(STEP_SILENT_MS).toBe(15 * MINUTE);
		expect(watch.word(NOTHING, T + MINUTE + STEP_SILENT_MS)).toEqual({
			why: "step-silent",
			since: T + MINUTE + STEP_SILENT_MS,
			of: "bash: cargo test",
		});
	});

	it("names a model call where no tool runs", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.stepped(T, "bash");
		watch.thinking(T + MINUTE);

		expect(watch.word(NOTHING, T + MINUTE + STEP_SILENT_MS)).toEqual({
			why: "step-silent",
			since: T + MINUTE + STEP_SILENT_MS,
			of: "a model call",
		});
	});

	it("is taken back at the step's next sign, and as the run ends", () => {
		const signed = createStuckWatch(T);
		signed.runBegan(T);
		signed.stepped(T, "bash");
		const ended = createStuckWatch(T);
		ended.runBegan(T);
		ended.stepped(T, "bash");

		signed.sign(T + STEP_SILENT_MS + MINUTE);
		ended.runEnded(T + STEP_SILENT_MS + MINUTE);

		expect(signed.word(NOTHING, T + STEP_SILENT_MS + 2 * MINUTE)).toBe(
			undefined,
		);
		expect(ended.word(NOTHING, T + STEP_SILENT_MS + 2 * MINUTE)).toBe(
			undefined,
		);
	});

	// A panel open for the person is a wait on them, which its want says.
	it("is not said while a panel is open for the person", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.stepped(T, "ask");

		expect(
			watch.word(around({ panelOpen: true }), T + 2 * STEP_SILENT_MS),
		).toBe(undefined);
	});
});

describe("where more than one holds", () => {
	it("says the one that has held longest, and holds to it", () => {
		const watch = createStuckWatch(T);
		watch.runBegan(T);
		watch.answered(T + 30 * MINUTE, { error: "overloaded" });
		watch.runEnded(T + 30 * MINUTE);
		watch.settled(false);
		const both = around({
			silent: [{ id: "ab12cd34", sent: T, waitingOn: ["KP0L6A"] }],
			waits: [],
		});

		const first = watch.word(both, T + 31 * MINUTE);
		const later = watch.word(both, T + 40 * MINUTE);

		expect(first?.why).toBe("turn-failed");
		expect(later).toEqual(first);
	});
});
