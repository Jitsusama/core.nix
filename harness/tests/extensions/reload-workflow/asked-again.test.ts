/**
 * The asks a room's seat holds to begin again, over a follower stood
 * in for: each is refused, waited on or gone for by what the follower
 * says, answered on pi's bus and written in the session's log.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	answersAsks,
	QUITS_TRIED,
	STANDS_MS,
} from "../../../extensions/reload-workflow/asked-again.ts";
import {
	BEGIN_AGAIN_ENTRY,
	type BeginAgainAsk,
	type BeginAgainSaid,
	beginAgainNote,
	onBeginAgainSaid,
} from "../../../lib/internal/reload/begin-again.ts";
import { RUN_UNDER_WAY } from "../../../lib/internal/session/free.ts";
import { until } from "../../support/until.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const FOLDER = "/trees/a-tree";
const RUNS = Date.parse("2026-12-16T05:00:00.000Z");
const ASK: BeginAgainAsk = { by: "85PKB2", at: "2026-12-16T06:00:00.000Z" };
const OTHER: BeginAgainAsk = { by: "WCJQSG", at: "2026-12-16T06:00:01.000Z" };
const PERSON: BeginAgainAsk = { by: "joel", at: "2026-12-16T06:00:02.000Z" };
const GONE = "its runtime has gone";
const COMMAND = "a command is out (j2: cargo test)";

/** A follower as the asks meet it, each answer the test's to set. */
function seat(branch: readonly unknown[] = []) {
	const events = createEventBus();
	const said: [string, BeginAgainSaid][] = [];
	onBeginAgainSaid(events, (ask, one) => said.push([ask.by, one]));
	const entries: Record<string, unknown>[] = [];
	const state = {
		now: RUNS + 3_600_000,
		refuses: undefined as { why: string; mends?: string } | undefined,
		holds: undefined as string | undefined,
		/** What a start answers: nothing where it quits. */
		stays: undefined as string | undefined,
		/** What changes under a start while its node is asked. */
		meanwhile: undefined as (() => void) | undefined,
		busy: false,
		out: undefined as string | undefined,
		/** Each start made: whether its person keeps it. */
		went: [] as boolean[],
		/** Whom each start was made for. */
		for: [] as (readonly string[])[],
		/** The commands a start stops as it goes, by id. */
		stops: [] as string[],
		/** Whether a run had just ended, at each weighing. */
		ended: [] as boolean[],
		/** Whether its person at its window counted, at each weighing. */
		weighed: [] as boolean[],
	};
	const asks = answersAsks({
		pi: {
			events,
			appendEntry: (type: string, data?: unknown) => {
				if (type === BEGIN_AGAIN_ENTRY) {
					entries.push(data as Record<string, unknown>);
				}
			},
		},
		now: () => state.now,
		runs: RUNS,
		branch: () => branch,
		session: SESSION,
		folder: () => FOLDER,
		refuses: () => state.refuses,
		holds: (settled, own) => {
			state.weighed.push(own);
			state.ended.push(settled);
			return state.holds;
		},
		go: async (own, askedBy) => {
			state.went.push(own);
			state.for.push(askedBy);
			state.meanwhile?.();
			// The follower says it is leaving just before its quit.
			if (state.stays === undefined) {
				asks.left(
					state.stops.map((id) => ({
						id,
						command: "sleep 27000",
						since: ASK.at,
					})),
				);
			}
			return state.stays;
		},
		busy: () => state.busy,
		out: () => state.out,
		gone: GONE,
	});
	/** Where each ask stands in the log, in the order written. */
	const logged = () => entries.map((one) => `${one.by} ${one.is}`);
	return { asks, said, state, logged };
}

describe("a seat asked to begin again", () => {
	it("goes at once where every check passes and nothing would be lost, saying where and what it has out", async () => {
		const one = seat();
		one.state.out = "j2: cargo test";

		one.asks.ask(ASK);
		await until("it to go", () => one.state.went.length > 0);

		expect(one.state.ended, "weighed as no run's end").toEqual([false]);
		expect(one.state.went, "its person kept").toEqual([true]);
		expect(one.said).toEqual([
			[
				"85PKB2",
				{
					is: "leaving",
					session: SESSION,
					folder: FOLDER,
					out: "j2: cargo test",
				},
			],
		]);
		expect(one.logged()).toEqual(["85PKB2 asked", "85PKB2 leaving"]);
	});

	it("stays for a check that doesn't pass by itself, says what would satisfy it, and drops the ask", async () => {
		const one = seat();
		one.state.refuses = {
			why: "its hold was begun in /trees",
			mends: "What would satisfy it: a launcher that says the word",
		};

		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length > 0);
		one.state.refuses = undefined;
		one.asks.consider(true);

		expect(one.said).toEqual([
			[
				"85PKB2",
				{
					is: "stays",
					why: "its hold was begun in /trees",
					mends: "What would satisfy it: a launcher that says the word",
				},
			],
		]);
		expect(one.state.went, "the check passing later starts nothing").toEqual(
			[],
		);
		expect(one.logged()).toEqual(["85PKB2 asked", "85PKB2 stays"]);
	});

	it("waits on what passes, says so once, and goes at the first look that loses nothing", async () => {
		const one = seat();
		one.state.holds = COMMAND;

		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length > 0);
		one.asks.consider(false);
		one.asks.consider(false);
		one.state.holds = undefined;
		one.asks.consider(true);
		await until("it to go", () => one.state.went.length > 0);

		expect(one.said.map(([, said]) => said)).toEqual([
			{ is: "waits", why: COMMAND },
			{ is: "leaving", session: SESSION, folder: FOLDER },
		]);
		expect(one.state.ended.at(-1), "weighed as the run ended").toBe(true);
		expect(one.state.went).toEqual([true]);
	});

	// A run gives way to a prompt, a command, a carry: the first the
	// asker can't act on, the second it can name and wait for.
	it("says once more what holds it where a run gave way to something named, and no more after", async () => {
		const one = seat();
		one.state.holds = RUN_UNDER_WAY;
		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length === 1);

		one.state.holds = COMMAND;
		one.asks.consider(true);
		await until("it to say what is out", () => one.said.length === 2);
		one.state.holds = "a prompt is open for its person";
		one.asks.consider(false);
		one.state.holds = RUN_UNDER_WAY;
		one.asks.consider(false);

		expect(one.said.map(([, said]) => said)).toEqual([
			{ is: "waits", why: RUN_UNDER_WAY },
			{ is: "waits", why: COMMAND },
		]);
	});

	it("takes one ask once, and answers each of several", async () => {
		const one = seat();
		one.state.holds = COMMAND;
		one.asks.ask(ASK);
		one.asks.ask(ASK);
		await until("the first to be answered", () => one.said.length === 1);
		one.asks.ask(OTHER);
		await until("the second to be answered", () => one.said.length === 2);

		one.state.holds = undefined;
		one.asks.consider(true);
		await until("it to go", () => one.state.went.length > 0);

		expect(one.said.map(([by, said]) => `${by} ${said.is}`)).toEqual([
			"85PKB2 waits",
			"WCJQSG waits",
			"85PKB2 leaving",
			"WCJQSG leaving",
		]);
		expect(one.state.went, "one start for both").toHaveLength(1);
	});

	it("weighs nothing while its node is being asked or it is on its way out", () => {
		const one = seat();
		one.state.busy = true;

		one.asks.ask(ASK);
		one.asks.consider(true);

		expect(one.state.weighed).toEqual([]);
		expect(one.logged(), "the ask is kept").toEqual(["85PKB2 asked"]);
	});

	it("says what a start that didn't go stayed for, and tries again", async () => {
		const one = seat();
		one.state.stays = "its node refused: no hold of its own";

		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length > 0);
		one.state.stays = undefined;
		one.asks.consider(false);
		await until("it to go", () => one.state.went.length === 2);

		expect(one.said.map(([, said]) => said)).toEqual([
			{ is: "waits", why: "its node refused: no hold of its own" },
			{ is: "leaving", session: SESSION, folder: FOLDER },
		]);
	});

	// The start reads the folder and the record again once its node has
	// answered, since either may have gone meanwhile.
	it("drops the ask where a check refuses once the start was under way", async () => {
		const one = seat();
		one.state.stays = "its folder is gone";
		one.state.meanwhile = () => {
			one.state.refuses = { why: "its folder is gone", mends: "Make it again" };
		};

		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length > 0);

		expect(one.said).toEqual([
			[
				"85PKB2",
				{ is: "stays", why: "its folder is gone", mends: "Make it again" },
			],
		]);
	});

	it("says nothing of a start that found its runtime gone: the one a reload made holds the ask", async () => {
		const one = seat();
		one.state.stays = GONE;

		one.asks.ask(ASK);
		await until("it to try", () => one.state.went.length > 0);
		await Promise.resolve();

		expect(one.said).toEqual([]);
		expect(one.logged()).toEqual(["85PKB2 asked"]);
	});

	it("tells each asker where its quit didn't hold, and that it tries again", async () => {
		const one = seat();
		one.asks.ask(ASK);
		await until("it to leave", () => one.said.length === 1);

		one.asks.stayed();

		expect(one.said.at(-1)).toEqual([
			"85PKB2",
			{
				is: "waits",
				why: "its quit didn't hold, so it is up as it was, and it tries again by itself",
			},
		]);
		expect(one.logged()).toEqual([
			"85PKB2 asked",
			"85PKB2 leaving",
			"85PKB2 waits",
		]);
	});

	// A pi whose quit never holds tries again each minute: its asker is
	// told so a few times, and not every minute of a day.
	it("drops the ask once its quit hasn't held three times running", async () => {
		const one = seat();
		one.asks.ask(ASK);
		await until("it to leave", () => one.said.length === 1);

		for (let tried = 0; tried < QUITS_TRIED; tried += 1) one.asks.stayed();
		one.asks.consider(false);

		expect(one.said.map(([, said]) => said.is)).toEqual([
			"leaving",
			"waits",
			"waits",
			"stays",
		]);
		expect(one.said.at(-1)?.[1]).toMatchObject({
			why: "its quit didn't hold 3 times running, so it is up as it was",
		});
		expect(one.state.went, "nothing starts for it after").toHaveLength(1);
	});

	it("says nothing as it quits for a harness laid with no ask standing", () => {
		const one = seat();

		one.asks.left();
		one.asks.stayed();

		expect(one.said).toEqual([]);
	});
});

describe("an ask that stands", () => {
	it("is dropped after a day on what never ended, said with what held it", async () => {
		const one = seat();
		one.state.holds = COMMAND;
		one.asks.ask(ASK);
		await until("it to answer", () => one.said.length === 1);

		one.state.now += STANDS_MS - 1;
		one.asks.consider(false);
		expect(one.said, "within the day").toHaveLength(1);
		one.state.now += 1;
		one.asks.consider(false);
		await until("it to be dropped", () => one.said.length === 2);
		one.state.holds = undefined;
		one.asks.consider(true);

		expect(one.said.at(-1)).toEqual([
			"85PKB2",
			{
				is: "stays",
				why: `it stood a day on what holds this session and that never ended (${COMMAND})`,
				mends: "Ask again once that has ended",
			},
		]);
		expect(one.state.went, "nothing starts for it after").toEqual([]);
	});

	it("is taken up by the runtime a reload made, and answered as it goes", async () => {
		const heard = RUNS + 1000;
		const one = seat([
			{
				type: "custom",
				customType: BEGIN_AGAIN_ENTRY,
				data: beginAgainNote(ASK, "asked", RUNS, heard),
			},
			{
				type: "custom",
				customType: BEGIN_AGAIN_ENTRY,
				data: beginAgainNote(ASK, "waits", RUNS, heard + 5, COMMAND),
			},
		]);

		one.asks.consider(true);
		await until("it to go", () => one.state.went.length > 0);

		expect(one.said).toEqual([
			["85PKB2", { is: "leaving", session: SESSION, folder: FOLDER }],
		]);
	});

	it("is not taken up from another process's log: the start that followed it answered", () => {
		const one = seat([
			{
				type: "custom",
				customType: BEGIN_AGAIN_ENTRY,
				data: beginAgainNote(ASK, "waits", RUNS - 1, RUNS - 1),
			},
		]);

		one.asks.consider(true);

		expect(one.state.weighed).toEqual([]);
	});

	it("leaves nothing standing where its log can't be read", () => {
		const events = createEventBus();
		const asks = answersAsks({
			pi: { events, appendEntry: () => undefined },
			now: () => RUNS,
			runs: RUNS,
			branch: () => {
				throw new Error("a stale runtime");
			},
			session: SESSION,
			folder: () => FOLDER,
			refuses: () => {
				throw new Error("weighed with nothing standing");
			},
			holds: () => undefined,
			go: async () => undefined,
			busy: () => false,
			out: () => undefined,
			gone: GONE,
		});

		expect(() => asks.consider(true)).not.toThrow();
	});
});

describe("whose ask it is", () => {
	it("waits out its person at its window for a cell's ask, and not for their own", async () => {
		const cell = seat();
		cell.asks.ask(ASK);
		await until("a cell's to go", () => cell.state.went.length > 0);

		const person = seat();
		person.state.holds = COMMAND;
		person.asks.ask(ASK);
		await until("it to answer", () => person.said.length > 0);
		person.state.holds = undefined;
		person.asks.ask(PERSON);
		await until("the person's to go", () => person.state.went.length > 0);

		expect(cell.state.went).toEqual([true]);
		expect(person.state.weighed, "at each weighing").toEqual([true, false]);
		expect(person.state.went, "their own order").toEqual([false]);
	});

	// 17 December: eighteen sessions stopped their timers and watchers
	// by hand before such a start could go.
	it("goes for whoever asks, each named once, and tells them which commands it stopped to go", async () => {
		const one = seat();
		one.state.holds = RUN_UNDER_WAY;
		one.state.stops = ["j2", "j5"];
		one.asks.ask(ASK);
		one.asks.ask(PERSON);
		one.asks.ask({ ...PERSON, by: "", at: "2026-12-16T06:00:03.000Z" });
		await until("it to answer", () => one.said.length > 0);
		one.state.holds = undefined;

		one.asks.consider(true);
		await until("it to go", () => one.state.went.length > 0);

		expect(one.state.for).toEqual([["85PKB2", "the person"]]);
		expect(
			one.said
				.filter(([, said]) => said.is === "leaving")
				.map(([, said]) => said),
		).toEqual(
			Array.from({ length: 3 }, () => ({
				is: "leaving",
				session: SESSION,
				folder: FOLDER,
				stopped: ["j2", "j5"],
			})),
		);
	});
});
