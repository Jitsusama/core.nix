/**
 * An ask from outside that a session begin again: what its log keeps
 * of each ask, which a later runtime or the next start reads, and the
 * words its asker is told.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	BEGIN_AGAIN_ENTRY,
	type BeginAgainAsk,
	type BeginAgainSaid,
	beganSince,
	beginAgainNote,
	beginAgainOf,
	beginAgainWords,
	offerBeginAgain,
	onBeginAgainSaid,
	owedAsksIn,
	sayBeginAgain,
	standingAsksIn,
	withdrawBeginAgain,
} from "../../../../lib/internal/reload/begin-again.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const ASKED = Date.parse("2026-12-16T06:00:00.000Z");
const ASK: BeginAgainAsk = { by: "85PKB2", at: new Date(ASKED).toISOString() };
/** Two processes of one session, by when each began. */
const FIRST = ASKED - 60_000;
const NEXT = ASKED + 90_000;

/** A log entry as pi keeps one the session wrote. */
const entry = (data: Record<string, unknown>) => ({
	type: "custom",
	customType: BEGIN_AGAIN_ENTRY,
	data,
});

/** `ask` standing at `is`, as the process begun at `runs` wrote it `after` the ask. */
const noted = (
	is: Parameters<typeof beginAgainNote>[1],
	after: number,
	runs = FIRST,
	ask = ASK,
) => entry(beginAgainNote(ask, is, runs, ASKED + after));

afterEach(() => withdrawBeginAgain());

describe("what takes an ask to begin again", () => {
	it("is what a follower left, until it withdraws it", () => {
		const asks: BeginAgainAsk[] = [];
		expect(beginAgainOf(), "before any follower").toBeUndefined();

		offerBeginAgain({ ask: (ask) => asks.push(ask) });
		beginAgainOf()?.ask(ASK);
		withdrawBeginAgain();

		expect(asks).toEqual([ASK]);
		expect(beginAgainOf(), "once it stops watching").toBeUndefined();
	});
});

describe("an answer said on pi's bus", () => {
	it("is heard with the ask it answers", () => {
		const bus = createEventBus();
		const heard: [BeginAgainAsk, BeginAgainSaid][] = [];
		const stop = onBeginAgainSaid(bus, (ask, said) => heard.push([ask, said]));

		sayBeginAgain(bus, ASK, { is: "waits", why: "a run is under way" });
		stop();
		sayBeginAgain(bus, ASK, { is: "stays", why: "its tree moved" });

		expect(heard).toEqual([[ASK, { is: "waits", why: "a run is under way" }]]);
	});

	it("is passed over where it names no ask", () => {
		const bus = createEventBus();
		const heard: unknown[] = [];
		onBeginAgainSaid(bus, (ask) => heard.push(ask));

		bus.emit("session:begin-again-said:v1", { said: { is: "waits" } });
		bus.emit("session:begin-again-said:v1", {
			ask: { by: "85PKB2" },
			said: { is: "waits" },
		});
		bus.emit("session:begin-again-said:v1", "again");

		expect(heard).toEqual([]);
	});
});

describe("whether a process began after it was asked to", () => {
	it("did where its start is later than the ask, and not where the ask came to it running", () => {
		expect(beganSince(ASK, NEXT), "started since").toBe(true);
		expect(beganSince(ASK, FIRST), "running as it was asked").toBe(false);
		expect(beganSince(ASK, ASKED), "in the ask's own millisecond").toBe(false);
	});

	// An asker's clock is its own: a time that doesn't read can't prove
	// the start came after it, so the ask is weighed.
	it("didn't, as far as it can tell, where the ask's time doesn't read", () => {
		expect(
			beganSince({ by: "85PKB2", at: "this morning" }, NEXT),
			"started since a time that doesn't read",
		).toBe(false);
	});
});

describe("the asks a session's log holds", () => {
	it("stand for the process that took them until it leaves or refuses", () => {
		const other = { by: "WCJQSG", at: new Date(ASKED + 5).toISOString() };
		const branch = [
			noted("asked", 10),
			{ type: "message", message: { role: "user" } },
			noted("waits", 20),
			noted("asked", 30, FIRST, other),
			noted("stays", 40, FIRST, other),
		];

		expect(standingAsksIn(branch, FIRST)).toEqual([
			{ ask: ASK, heardAt: ASKED + 10 },
		]);
		expect(
			standingAsksIn([...branch, noted("leaving", 50)], FIRST),
			"once it left for it",
		).toEqual([]);
	});

	it("stand through a quit that didn't hold", () => {
		const branch = [noted("asked", 10), noted("leaving", 20)];

		expect(standingAsksIn([...branch, noted("waits", 30)], FIRST)).toEqual([
			{ ask: ASK, heardAt: ASKED + 10 },
		]);
	});

	it("don't stand for another process than took them", () => {
		expect(standingAsksIn([noted("asked", 10)], NEXT)).toEqual([]);
	});

	it("are owed word by the start that follows, with when the process before left", () => {
		const branch = [noted("asked", 10), noted("leaving", 4000)];

		expect(owedAsksIn(branch, NEXT)).toEqual([
			{ ask: ASK, leftAt: ASKED + 4000 },
		]);
		expect(owedAsksIn(branch, FIRST), "by the one that left").toEqual([]);
	});

	// A session that waited on a run and was then ended for another
	// cause has begun again all the same: its asker still waits to hear.
	it("are owed word where the process before ended with one still standing", () => {
		const branch = [noted("asked", 10), noted("waits", 20)];

		expect(owedAsksIn(branch, NEXT)).toEqual([{ ask: ASK }]);
	});

	it("are owed nothing once answered: refused, or told it began", () => {
		expect(
			owedAsksIn([noted("asked", 10), noted("stays", 20)], NEXT),
			"refused",
		).toEqual([]);
		expect(
			owedAsksIn(
				[noted("asked", 10), noted("leaving", 20), noted("began", 9000, NEXT)],
				NEXT + 500_000,
			),
			"told by the start before this one",
		).toEqual([]);
	});

	it("pass over an entry that isn't whole", () => {
		const whole = beginAgainNote(ASK, "asked", FIRST, ASKED + 10);
		const branch = [
			entry({ ...whole, by: 7 }),
			entry({ ...whole, is: undefined }),
			entry({ ...whole, runs: "first" }),
			entry({ ...whole, when: "then" }),
			{ type: "custom", customType: BEGIN_AGAIN_ENTRY },
			{ type: "custom", customType: "another", data: whole },
			"a line",
		];

		expect(standingAsksIn(branch, FIRST)).toEqual([]);
		expect(owedAsksIn(branch, NEXT)).toEqual([]);
	});

	it("keep what held or refused an ask beside where it stands", () => {
		expect(beginAgainNote(ASK, "waits", FIRST, ASKED + 20, "a run")).toEqual({
			by: "85PKB2",
			at: ASK.at,
			is: "waits",
			runs: FIRST,
			when: "2026-12-16T06:00:00.020Z",
			why: "a run",
		});
	});
});

describe("what the asker is told", () => {
	const asked =
		"this session, which you asked at 2026-12-16T06:00:00Z to begin again,";

	it("as it leaves: that every check passed, where it begins, and what it has out", () => {
		expect(
			beginAgainWords(ASK, {
				is: "leaving",
				session: SESSION,
				folder: "/trees/a-tree",
				out: "j2: cargo test",
			}),
		).toBe(
			`${asked} is beginning again now on its own conversation (${SESSION}) in /trees/a-tree: every check passed. What it has out goes on, and the start takes it up: j2: cargo test. It says so once it is back, with the seconds it was away.`,
		);
		expect(
			beginAgainWords(ASK, {
				is: "leaving",
				session: SESSION,
				folder: "/trees/a-tree",
			}),
			"with nothing out",
		).toContain("every check passed. Nothing of its own is out. It says so");
	});

	it("as it leaves: which commands of its own it stopped to go", () => {
		const leaving = {
			is: "leaving",
			session: SESSION,
			folder: "/trees/a-tree",
		} as const;
		expect(
			beginAgainWords(ASK, { ...leaving, stopped: ["j2", "j5"] }),
		).toContain(
			"Nothing of its own is out. It stopped 2 background commands of its own to go (j2, j5), which no start carries; its start tells it which, and it lays again what it still needs. It says so once it is back",
		);
		expect(
			beginAgainWords(ASK, { ...leaving, stopped: ["j2"] }),
			"one",
		).toContain("It stopped one background command of its own to go (j2),");
	});

	it("as it waits: on what, and that it goes by itself", () => {
		expect(
			beginAgainWords(ASK, {
				is: "waits",
				why: "a command is out (j2: cargo)",
			}),
		).toBe(
			`${asked} begins again by itself, on its own conversation, once nothing would be lost, and stays for now: a command is out (j2: cargo). Nothing more is needed from you: it says so as it goes.`,
		);
	});

	it("as it stays: which check refused, and what would satisfy it", () => {
		expect(
			beginAgainWords(ASK, {
				is: "stays",
				why: "its hold was begun in /trees and its conversation was made in /home/worker",
				mends: "What would satisfy it: a launcher that says the word",
			}),
		).toBe(
			`${asked} stays as it was, and the ask is dropped: its hold was begun in /trees and its conversation was made in /home/worker. What would satisfy it: a launcher that says the word.`,
		);
		expect(
			beginAgainWords(ASK, { is: "stays", why: "It keeps no conversation." }),
			"a reason that ends itself, with no mend",
		).toBe(
			`${asked} stays as it was, and the ask is dropped: It keeps no conversation.`,
		);
	});

	it("once it is back: on which conversation, where, and the seconds it was away", () => {
		expect(
			beginAgainWords(ASK, {
				is: "began",
				session: SESSION,
				folder: "/trees/a-tree",
				since: new Date(NEXT).toISOString(),
				awayMs: 11_499,
			}),
		).toBe(
			`${asked} began again on its own conversation (${SESSION}) in /trees/a-tree and is on the mesh again, 11 s after it left.`,
		);
	});

	it("where it had begun again for another cause: when its pi started, and that nothing more is done", () => {
		expect(
			beginAgainWords(ASK, {
				is: "began",
				session: SESSION,
				folder: "/trees/a-tree",
				since: new Date(NEXT).toISOString(),
			}),
		).toBe(
			`${asked} has begun again since, on its own conversation (${SESSION}) in /trees/a-tree: its pi started at 2026-12-16T06:01:30Z. Nothing more is done for that ask.`,
		);
	});

	it("names an ask's time as it was written where it doesn't read", () => {
		expect(
			beginAgainWords(
				{ by: "85PKB2", at: "this morning" },
				{ is: "waits", why: "a run" },
			),
		).toContain("which you asked at this morning to begin again,");
	});
});
