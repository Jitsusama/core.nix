/**
 * The words of a presence only a person reads (its footer's words, its
 * usage and its step), told for themselves at most once in 30 s: the
 * first at once, the last when the time is up, and at once with any
 * move of what a node acts on. Each telling costs the node a round of
 * every watch, so a case here counts tellings as well as reading what
 * was told.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SaidFooter } from "../../../../lib/internal/session/footer.ts";
import {
	type LoadMark,
	MOST_UNASKED_AN_HOUR,
	type SaidLoad,
	saidWith,
} from "../../../../lib/mesh/load.ts";
import { localPeer, type Surroundings } from "../../../../lib/mesh/peer.ts";
import {
	createPresences,
	type Presence,
} from "../../../../lib/mesh/presence.ts";
import { localDay, noUsage } from "../../../../lib/mesh/usage.ts";
import { session, surroundingsAt } from "./support/presences.ts";

/** The pace under test, said here so a change of it is a change of this file. */
const EVERY_MS = 30_000;

const noon = Date.parse("2026-12-16T12:00:00.000Z");

let root: string;
let clock: number;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-words-"));
	clock = noon;
	vi.useFakeTimers();
});

afterEach(() => {
	vi.useRealTimers();
	rmSync(root, { recursive: true, force: true });
});

/** Let `ms` pass, on the peer's clock and the timers' alike. */
const pass = (ms: number) => {
	clock += ms;
	vi.advanceTimersByTime(ms);
};

/** The line with its meter at `meter`, its model `model`, pi drawing it. */
const line = (meter: string, model = "opus"): SaidFooter => ({
	drawn: true,
	left: [
		{ text: "~/work", rank: 0 },
		{ text: model, rank: 110, byHand: true },
	],
	right: [{ text: meter, rank: 10 }],
});

/**
 * A peer under `root` on the test's clock, and each presence it tells.
 * `title` is read at each telling, so one that throws is a telling
 * that does.
 */
const telling = (title?: () => string | undefined) => {
	const kept = createPresences(join(root, "presence"));
	const told: Presence[] = [];
	const at: Surroundings = {
		...surroundingsAt(root),
		...(title ? { title } : {}),
		now: () => clock,
		presences: {
			...kept,
			publish(one) {
				told.push(one);
				kept.publish(one);
			},
		},
	};
	return { peer: localPeer(at), told, seen: () => kept.of(session) };
};

/**
 * A peer that has this moment told words for themselves, its meter
 * at 12%: what it says of them in the next 30 s is held.
 */
const wording = (title?: () => string | undefined) => {
	const all = telling(title);
	all.peer.setFooter(line("11%"));
	all.peer.setFooter(line("12%"));
	return all;
};

type Peer = ReturnType<typeof telling>["peer"];

/** The meter each telling said. */
const meters = (told: readonly Presence[]) =>
	told.flatMap((one) => one.footer?.right.map((part) => part.text) ?? []);

/** Today's usage with `turns` taken. */
const usageOf = (turns: number) => ({
	...noUsage(localDay(new Date(clock))),
	turns: { today: turns },
});

/** A model call made now, as a load counts one. */
const called = (): LoadMark => ({ kind: "called", at: clock, by: "own" });

/** `heard` messages handed over in full now, none of them asked for. */
const handed = (heard: number): LoadMark => ({
	kind: "handed",
	at: clock,
	heard,
	awaited: 0,
	beside: 0,
	glanced: 0,
	asked: false,
});

/** What a cell says of its load once these marks are counted. */
const loadOf = (...marks: LoadMark[]): SaidLoad =>
	marks.reduce<SaidLoad>(saidWith, saidWith(undefined, called()));

describe("the words of a presence only a person reads", () => {
	it("tells a run of a footer's words as its first and its last, the last when 30 s are up", () => {
		// 16 December: a node was told a presence anew 293 times in 60 s by
		// 70 sessions, 215 of them moving the footer (KP0L6A 88ed40be).
		const { peer, told } = wording();
		const first = told.length;

		pass(5_000);
		peer.setFooter(line("13%"));
		pass(5_000);
		peer.setFooter(line("14%"));
		expect(told.length, "words inside the 30 s are held").toBe(first);

		// Half the pace would double what a node hears, so it is held
		// to its last millisecond.
		pass(EVERY_MS - 10_000 - 1);
		expect(told.length, "the whole of them").toBe(first);
		pass(1);
		expect(meters(told)).toEqual(["11%", "12%", "14%"]);
		pass(EVERY_MS);
		expect(told.length, "and told once").toBe(first + 1);
	});

	it("tells words that move after a quiet 30 s at once", () => {
		const { peer, told } = wording();
		pass(2_000);
		peer.setFooter(line("13%"));
		pass(EVERY_MS - 2_000);
		expect(meters(told)).toEqual(["11%", "12%", "13%"]);

		pass(EVERY_MS);
		peer.setFooter(line("14%"));

		expect(meters(told)).toEqual(["11%", "12%", "13%", "14%"]);
	});

	it("tells a step and a footer's words in the one telling, the step as it then stands", () => {
		const { peer, told, seen } = wording();
		peer.setBusy(true);
		pass(EVERY_MS);
		peer.setStep("read");
		const first = told.length;
		expect(seen()?.step, "a first step after a quiet 30 s").toBe("read");

		pass(5_000);
		peer.setFooter(line("13%"));
		pass(5_000);
		peer.setStep("bash", "pnpm check");
		expect(told.length).toBe(first);

		pass(EVERY_MS - 10_000);
		expect(told.length, "one telling for both").toBe(first + 1);
		expect(seen()).toMatchObject({
			step: "bash",
			stepDetail: {
				kind: "tool",
				detail: "pnpm check",
				since: "2026-12-16T12:00:40.000Z",
			},
		});
		expect(meters(told).at(-1)).toBe("13%");
	});

	it("tells a run's first step at once, whatever words its start carried", () => {
		// A row that says a session is busy and not at what is the one a
		// person reads, and a run's start nearly always carries words: the
		// usage its last run left, the meter since.
		const { peer, told, seen } = wording();
		pass(EVERY_MS - 1_000);
		peer.setUsage(usageOf(3));
		peer.setFooter(line("13%"));
		peer.setBusy(true);
		expect(meters(told).at(-1), "carried by its start").toBe("13%");
		const begun = told.length;

		pass(1_000);
		peer.setStep("read");

		expect(told.length).toBe(begun + 1);
		expect(seen()?.step).toBe("read");
	});

	it("tells a run's first step when the 30 s are up, where words were told for themselves inside them", () => {
		const { peer, seen } = wording();
		pass(1_000);
		peer.setBusy(true);
		peer.setStep("read");
		expect(seen(), "busy at once").toMatchObject({ busy: true });
		expect(seen(), "its step held").not.toHaveProperty("step");

		pass(EVERY_MS - 1_000 - 1);
		expect(seen()).not.toHaveProperty("step");
		pass(1);
		expect(seen()?.step).toBe("read");
	});

	it("tells no step of a run that ends before its first is told, and its usage exact", () => {
		// A node dates a session's idleness by its last turn, read from
		// its usage: so it is exact whenever no run goes on.
		const { peer, told, seen } = wording();
		peer.setBusy(true);
		peer.setStep("read");
		const usage = usageOf(4);
		peer.setUsage(usage);
		const running = told.length;

		pass(5_000);
		peer.setBusy(false);

		expect(told.length).toBe(running + 1);
		expect(seen()).toMatchObject({ busy: false, usage });
		expect(seen()).not.toHaveProperty("step");
		expect(vi.getTimerCount()).toBe(0);
	});

	it.each<[string, (peer: Peer) => void]>([
		["a run beginning", (peer) => peer.setBusy(true)],
		[
			"a job it waits on",
			(peer) => peer.setWaits([{ job: "j1", label: "pnpm check" }]),
		],
		[
			"a want of its person",
			(peer) =>
				peer.want({
					id: "approval@2026-12-16T12:00:01.000Z",
					kind: "approval",
					since: "2026-12-16T12:00:01.000Z",
					said: "git push",
				}),
		],
		["a pause", (peer) => peer.setPaused(true)],
	])(
		"tells %s at once, the held words with it, and nothing more after",
		(_, move) => {
			const { peer, told } = wording();
			pass(1_000);
			const usage = usageOf(3);
			peer.setUsage(usage);
			peer.setFooter(line("13%"));
			const held = told.length;
			expect(meters(told).at(-1), "the words are held").toBe("12%");

			move(peer);

			expect(told.length, "told at once").toBe(held + 1);
			expect(told.at(-1)).toMatchObject({ usage });
			expect(meters(told).at(-1)).toBe("13%");
			pass(EVERY_MS * 2);
			expect(told.length, "the held words were told with it").toBe(held + 1);
		},
	);

	it("tells words with a load as last told, and the count as it stands at the run's end", () => {
		// A load moves at each model call and each note handed over. A
		// count that only moved is in no record until a run's end, so a
		// telling made for words reads the same in every copy but for them.
		const { peer, told, seen } = wording();
		peer.setBusy(true);
		const first = loadOf();
		peer.setLoad(first);
		const running = told.length;

		pass(1_000);
		const load = loadOf(called(), handed(MOST_UNASKED_AN_HOUR - 1));
		peer.setLoad(load);
		peer.setStep("read");
		expect(told.length, "with room left, nothing is told").toBe(running);

		pass(EVERY_MS - 1_000);
		expect(told.length, "one telling, for the step").toBe(running + 1);
		expect(seen()).toMatchObject({ step: "read", load: first });

		peer.setBusy(false);
		expect(told.length, "the run's end").toBe(running + 2);
		expect(seen()?.load).toEqual(load);
	});

	it("tells a load that passes a bar at once, and nothing for the count that follows", () => {
		// A sender reads whether a cell is over a bar before it sends the
		// next, so that is told as it happens.
		const { peer, told, seen } = wording();
		peer.setBusy(true);
		pass(1_000);
		peer.setLoad(loadOf(handed(MOST_UNASKED_AN_HOUR)));
		const within = told.length;

		const over = loadOf(handed(MOST_UNASKED_AN_HOUR + 1));
		peer.setLoad(over);
		expect(told.length, "over the bar").toBe(within + 1);
		expect(seen()?.load).toEqual(over);

		peer.setLoad(saidWith(over, called()));
		peer.setStep("read");
		expect(told.length, "still over it").toBe(within + 1);
	});

	it("tells at once what of a load a reader acts on: its first word, its room run out, its hour turned", () => {
		// A sender reads a cell's room before it sends the next, so each is
		// told as it happens, whatever words were told the second before.
		const { peer, told, seen } = wording();
		const worded = told.length;
		pass(1_000);
		peer.setLoad(loadOf());
		expect(told.length, "its first word of a load").toBe(worded + 1);

		peer.setLoad(loadOf(handed(MOST_UNASKED_AN_HOUR - 1)));
		expect(told.length, "a count with room left").toBe(worded + 1);

		const full = loadOf(handed(MOST_UNASKED_AN_HOUR));
		peer.setLoad(full);
		expect(told.length, "its room run out, no bar passed").toBe(worded + 2);
		expect(seen()?.load).toEqual(full);

		pass(60 * 60_000);
		peer.setFooter(line("13%"));
		const quiet = told.length;
		pass(1_000);
		const turned = saidWith(full, called());
		peer.setLoad(turned);
		expect(told.length, "an hour that turned").toBe(quiet + 1);
		expect(seen()?.load).toEqual(turned);
	});

	it("tells who draws the line, a part's tone, its rank and a part coming or going at once", () => {
		// The session reads its own cell back to learn who draws its line
		// and whether its node takes a tone, within seconds of saying so.
		// Each step moves one of them and a word, and nothing else.
		const { peer, seen } = wording();
		const windows = (right: SaidFooter["right"]): SaidFooter => ({
			...line("12%"),
			drawn: false,
			right,
		});
		pass(1_000);
		peer.setFooter(line("13%"));
		expect(seen()?.footer?.right[0]?.text, "the words are held").toBe("12%");

		peer.setFooter(windows([{ text: "14%", rank: 10 }]));
		expect(seen()?.footer, "who draws").toMatchObject({
			drawn: false,
			right: [{ text: "14%", rank: 10 }],
		});

		peer.setFooter(windows([{ text: "15%", rank: 10, tone: "warning" }]));
		expect(seen()?.footer?.right, "a tone").toEqual([
			{ text: "15%", rank: 10, tone: "warning" },
		]);

		peer.setFooter(windows([{ text: "16%", rank: 20, tone: "warning" }]));
		expect(seen()?.footer?.right, "a rank").toEqual([
			{ text: "16%", rank: 20, tone: "warning" },
		]);

		const coming = [
			{ text: "17%", rank: 20, tone: "warning" as const },
			{ text: "main", rank: 80 },
		];
		peer.setFooter(windows(coming));
		expect(seen()?.footer?.right, "a part coming").toEqual(coming);

		peer.setFooter(windows([{ text: "trunk", rank: 80 }]));
		expect(seen()?.footer?.right, "a part going").toEqual([
			{ text: "trunk", rank: 80 },
		]);
	});

	it("tells a part its person set by hand at once, and never says which were", () => {
		// A key that isn't echoed on the line reads as broken. A reader
		// of another program drops a whole footer for a key it doesn't
		// know, so what was told is read as it was told.
		const { peer, told } = wording();
		pass(1_000);
		peer.setFooter(line("13%"));
		expect(meters(told).at(-1), "the meter is held").toBe("12%");

		peer.setFooter(line("13%", "sonnet"));

		expect(told.at(-1)?.footer).toEqual({
			drawn: true,
			left: [
				{ text: "~/work", rank: 0 },
				{ text: "sonnet", rank: 110 },
			],
			right: [{ text: "13%", rank: 10 }],
		});
	});

	it.each<[string, (peer: Peer) => void]>([
		["parks", (peer) => peer.park("/run/wake")],
		["ends", (peer) => peer.end()],
		["is put down mid-run, as a reload puts it down", (peer) => peer.dispose()],
	])("tells its last words as it %s, and leaves no timer", (_, last) => {
		const { peer, seen } = telling();
		peer.setBusy(true);
		pass(EVERY_MS);
		peer.setStep("read");
		pass(5_000);
		const usage = usageOf(7);
		peer.setUsage(usage);
		peer.setStep("bash");
		expect(seen()?.step, "the step is held").toBe("read");

		last(peer);

		expect(seen()).toMatchObject({ step: "bash", usage });
		expect(vi.getTimerCount()).toBe(0);
	});

	it("tells the usage no telling carried yet as it is put down, with no word held", () => {
		// A model call's usage is kept with no telling of its own, and a
		// reload's next peer carries on from what this one last told.
		const { peer, seen } = telling();
		peer.setFooter(line("12%"));
		const usage = usageOf(9);
		peer.setUsage(usage);
		expect(vi.getTimerCount(), "nothing waits to be told").toBe(0);

		peer.dispose();

		expect(seen()).toMatchObject({ usage });
	});

	it.each<[string, (peer: Peer) => void]>([
		["parked", (peer) => peer.park("/run/wake")],
		["ended", (peer) => peer.end()],
	])("holds nothing of a session that %s", (_, stop) => {
		const { peer, told } = telling();
		peer.setBusy(true);
		peer.setStep("read");
		stop(peer);
		const stopped = told.length;

		pass(1_000);
		peer.setStep("bash");

		expect(told.length, "told at once, since no clock of its runs on").toBe(
			stopped + 1,
		);
		expect(vi.getTimerCount()).toBe(0);
	});

	it("tells the whole of it at once when its file was written by another or swept away", () => {
		const { peer, told, seen } = wording();
		pass(1_000);
		peer.setFooter(line("13%"));
		const held = told.length;

		// As a refresh finds nobody of its session in the folder.
		peer.refresh([]);

		expect(told.length).toBe(held + 1);
		expect(seen()?.footer?.right[0]?.text).toBe("13%");
	});

	it("tells at once the words a clock set back would hold for an hour", () => {
		const { peer, told } = wording();

		clock -= 3_600_000;
		peer.setFooter(line("13%"));

		expect(meters(told)).toEqual(["11%", "12%", "13%"]);
	});

	it("waits out what is left where its timer fires ahead of its clock", () => {
		// Node's timers may fire a millisecond before the clock says so.
		const { peer, told } = wording();
		pass(1_000);
		peer.setFooter(line("13%"));
		const held = told.length;

		clock += EVERY_MS - 1_000 - 1;
		vi.advanceTimersByTime(EVERY_MS - 1_000);
		expect(told.length, "not yet").toBe(held);
		expect(vi.getTimerCount(), "and still due").toBe(1);

		pass(1);
		expect(meters(told).at(-1)).toBe("13%");
	});

	it("outlives a telling that throws, at its timer and as it is put down", () => {
		// What a telling reads may throw once pi switched its session out,
		// and a throw from a timer ends the process: on 29 and 22 October
		// pi took one as an uncaught exception.
		let gone = false;
		const { peer, told } = wording(() => {
			if (gone) throw new Error("this session was switched out");
			return undefined;
		});
		pass(1_000);
		peer.setFooter(line("13%"));

		gone = true;
		expect(() => pass(EVERY_MS)).not.toThrow();
		expect(meters(told).at(-1), "its words untold").toBe("12%");

		gone = false;
		peer.setFooter(line("14%"));
		expect(meters(told).at(-1), "told with the next said").toBe("14%");

		pass(1_000);
		peer.setFooter(line("15%"));
		gone = true;
		expect(() => peer.dispose()).not.toThrow();
		expect(vi.getTimerCount()).toBe(0);
	});
});
