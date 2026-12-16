/**
 * The words of a presence only a person reads (its footer's words, its
 * usage and its step), told at most once in 30 s: the first at once,
 * the last when the time is up, and at once with any move of what a
 * node acts on. Each telling costs the node a round of every watch, so
 * a case here counts tellings as well as reading what was told.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SaidFooter } from "../../../../lib/internal/session/footer.ts";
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

/** A peer under `root` on the test's clock, and each presence it tells. */
const telling = () => {
	const kept = createPresences(join(root, "presence"));
	const told: Presence[] = [];
	const at: Surroundings = {
		...surroundingsAt(root),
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

/** The meter each telling said. */
const meters = (told: readonly Presence[]) =>
	told.flatMap((one) => one.footer?.right.map((part) => part.text) ?? []);

describe("the words of a presence only a person reads", () => {
	it("tells a run of a footer's words as its first and its last, the last when 30 s are up", () => {
		// 16 December: a node was told a presence anew 293 times in 60 s by
		// 70 sessions, 215 of them moving the footer (KP0L6A 88ed40be).
		const { peer, told } = telling();
		peer.setFooter(line("12%"));
		const first = told.length;

		pass(5_000);
		peer.setFooter(line("13%"));
		pass(5_000);
		peer.setFooter(line("14%"));
		expect(told.length, "words inside the 30 s are held").toBe(first);

		pass(EVERY_MS - 10_000);
		expect(meters(told)).toEqual(["12%", "14%"]);
		pass(EVERY_MS);
		expect(told.length, "and told once").toBe(first + 1);
	});

	it("tells words that move after a quiet 30 s at once", () => {
		const { peer, told } = telling();
		peer.setFooter(line("12%"));
		pass(2_000);
		peer.setFooter(line("13%"));
		pass(EVERY_MS - 2_000);
		expect(meters(told)).toEqual(["12%", "13%"]);

		pass(EVERY_MS);
		peer.setFooter(line("14%"));

		expect(meters(told)).toEqual(["12%", "13%", "14%"]);
	});

	it("tells a step and a footer's words in the one telling, the step as it then stands", () => {
		const { peer, told, seen } = telling();
		peer.setFooter(line("12%"));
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

	it.each<[string, (peer: ReturnType<typeof telling>["peer"]) => void]>([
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
			const { peer, told } = telling();
			peer.setFooter(line("12%"));
			pass(1_000);
			const usage = {
				...noUsage(localDay(new Date(clock))),
				turns: { today: 3 },
			};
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

	it("tells who draws the line, a part's tone and a part coming or going at once", () => {
		// The session reads its own cell back to learn who draws its line
		// and whether its node takes a tone, within seconds of saying so.
		const { peer, seen } = telling();
		peer.setFooter(line("12%"));
		pass(1_000);
		peer.setFooter(line("13%"));
		expect(seen()?.footer?.right[0]?.text, "the words are held").toBe("12%");

		peer.setFooter({ ...line("13%"), drawn: false });
		expect(seen()?.footer).toMatchObject({ drawn: false });

		peer.setFooter({
			...line("14%"),
			right: [{ text: "14%", rank: 10, tone: "warning" }],
		});
		expect(seen()?.footer?.right).toEqual([
			{ text: "14%", rank: 10, tone: "warning" },
		]);

		peer.setFooter({ ...line("15%"), right: [] });
		expect(seen()?.footer?.right).toEqual([]);
	});

	it("tells a part its person set by hand at once, and never says which were", () => {
		// A key that isn't echoed on the line reads as broken.
		const { peer, told, seen } = telling();
		peer.setFooter(line("12%"));
		pass(1_000);
		peer.setFooter(line("13%"));
		expect(meters(told).at(-1), "the meter is held").toBe("12%");

		peer.setFooter(line("13%", "sonnet"));

		expect(seen()?.footer).toEqual({
			drawn: true,
			left: [
				{ text: "~/work", rank: 0 },
				{ text: "sonnet", rank: 110 },
			],
			right: [{ text: "13%", rank: 10 }],
		});
	});

	it.each<[string, (peer: ReturnType<typeof telling>["peer"]) => void]>([
		["parks", (peer) => peer.park("/run/wake")],
		["ends", (peer) => peer.end()],
		["is put down mid-run, as a reload puts it down", (peer) => peer.dispose()],
	])("tells its last words as it %s, and leaves no timer", (_, last) => {
		const { peer, seen } = telling();
		peer.setBusy(true);
		pass(EVERY_MS);
		peer.setStep("read");
		pass(5_000);
		const usage = {
			...noUsage(localDay(new Date(clock))),
			turns: { today: 7 },
		};
		peer.setUsage(usage);
		peer.setStep("bash");
		expect(seen()?.step, "the step is held").toBe("read");

		last(peer);

		expect(seen()).toMatchObject({ step: "bash", usage });
		expect(vi.getTimerCount()).toBe(0);
	});

	it("holds nothing of a session that parked or ended", () => {
		const { peer, told } = telling();
		peer.setBusy(true);
		peer.setStep("read");
		peer.park("/run/wake");
		const parked = told.length;

		pass(1_000);
		peer.setStep("bash");

		expect(told.length, "told at once, since no clock of its runs on").toBe(
			parked + 1,
		);
		expect(vi.getTimerCount()).toBe(0);
	});

	it("tells the whole of it at once when its file was written by another or swept away", () => {
		const { peer, told, seen } = telling();
		peer.setFooter(line("12%"));
		pass(1_000);
		peer.setFooter(line("13%"));
		const held = told.length;

		// As a refresh finds nobody of its session in the folder.
		peer.refresh([]);

		expect(told.length).toBe(held + 1);
		expect(seen()?.footer?.right[0]?.text).toBe("13%");
	});
});
