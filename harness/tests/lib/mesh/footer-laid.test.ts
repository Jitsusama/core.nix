/**
 * Whether a session's windows draw its line, told only by what its
 * own node is read to hold: the read of a node's answer, and the
 * watcher that tells.
 */

import { describe, expect, it } from "vitest";
import { laidWatcher, windowsDrawFrom } from "../../../lib/mesh/footer-laid.ts";
import { TONE_READS, TONE_WAITS } from "../../../lib/mesh/footer-tone.ts";

describe("what a node's answer says of who draws a session's line", () => {
	const answer = (footer?: object, id = "own") =>
		JSON.stringify({
			records: [{ key: "cell:AAAAAA", id, ...(footer ? { footer } : {}) }],
		});
	const rows: [string, string, boolean | undefined][] = [
		[
			"a footer that has its windows draw",
			answer({ drawn: false, left: [], right: [] }),
			true,
		],
		["a footer no window would read", answer({ drawn: false }), false],
		[
			"a footer that has pi draw",
			answer({ drawn: true, left: [], right: [] }),
			false,
		],
		["a footer that says neither", answer({ left: [] }), false],
		["a cell with no footer", answer(), false],
		["another session's cell", answer({ drawn: false }, "other"), false],
		["no answer that lists records", '{"error":{}}', undefined],
	];

	it.each(rows)("reads %s", (_what, line, windows) => {
		expect(windowsDrawFrom(line, ["AAAAAA"], "own")).toBe(windows);
	});
});

/** One act on a watcher, or on what stands behind it. */
type Step = "windows" | "pi" | "look" | "pass" | "stop" | `node:${string}`;

describe("who draws a session's line, told by what its node holds", () => {
	/**
	 * Run `steps` on a watcher whose reads answer `cells` in order, the
	 * last standing: what it told, in order, and how many reads it made.
	 */
	async function watched(
		cells: (boolean | undefined | Error)[],
		steps: Step[],
	) {
		const told: boolean[] = [];
		let due: (() => void)[] = [];
		let reads = 0;
		let behind: string | undefined = "1:1";
		const watcher = laidWatcher({
			read: () => {
				reads += 1;
				const cell = cells.length > 1 ? cells.shift() : cells[0];
				return cell instanceof Error
					? Promise.reject(cell)
					: Promise.resolve(cell);
			},
			node: () => behind,
			later: (_afterMs, run) => {
				due.push(run);
				return () => {
					due = due.filter((one) => one !== run);
				};
			},
			tell: (drawn) => told.push(drawn),
		});
		const heard = () => new Promise<void>((done) => setImmediate(done));
		for (const step of steps) {
			if (step === "windows") watcher.said(false);
			else if (step === "pi") watcher.said(true);
			else if (step === "look") watcher.look();
			else if (step === "stop") watcher.stop();
			else if (step === "pass") {
				await heard();
				for (let next = due.shift(); next; next = due.shift()) {
					next();
					await heard();
				}
			} else behind = step === "node:none" ? undefined : step.slice(5);
		}
		return { told, reads };
	}

	const never = Array.from({ length: TONE_WAITS + 1 }, () => [
		"windows" as const,
		"pass" as const,
	]).flat();
	/** Reads nobody answers, `waits` waits of them. */
	const unanswered = (waits: number) =>
		Array.from({ length: waits * TONE_READS }, () => undefined);
	const rows: [
		string,
		(boolean | undefined | Error)[],
		Step[],
		boolean[],
		number,
	][] = [
		["tells that pi draws at once, reading nothing", [true], ["pi"], [true], 0],
		[
			"tells that windows draw only once the cell is read to hold it",
			[false, false, true],
			["windows", "pass"],
			[false],
			3,
		],
		[
			"tells nothing while the cell never holds it, to its last read",
			[false],
			["windows", "pass"],
			[],
			TONE_READS,
		],
		[
			"takes a read nobody answers, or one that fails, as no verdict",
			[undefined, new Error("no node"), true],
			["windows", "pass"],
			[false],
			3,
		],
		[
			"says it again, reading nothing, each time the footer is said once told",
			[true],
			["windows", "pass", "windows", "pass"],
			[false, false],
			1,
		],
		[
			"reads another node at once for a footer said once it stands there",
			[true],
			["windows", "pass", "node:2:2", "windows", "pass"],
			[false, true, false],
			2,
		],
		[
			"begins no wait beside one under way, said or looked at",
			[false],
			["windows", "look", "windows", "pass"],
			[],
			TONE_READS,
		],
		[
			"counts no wait nobody answered, and waits again only at a look",
			[...unanswered(TONE_WAITS + 1), true],
			[
				"windows",
				"pass",
				"windows",
				"pass",
				...Array.from({ length: TONE_WAITS + 1 }, () => [
					"look" as const,
					"pass" as const,
				]).flat(),
			],
			[false],
			(TONE_WAITS + 1) * TONE_READS + 1,
		],
		[
			"reads a node no more that never showed it in its waits",
			[false],
			never,
			[],
			TONE_WAITS * TONE_READS,
		],
		[
			"reads another node that comes to stand there after such a one",
			[false],
			[...never, "node:2:2", "windows", "pass"],
			[],
			(TONE_WAITS + 1) * TONE_READS,
		],
		[
			"takes it back at a look that reads the cell to hold it no more",
			[true, false],
			["windows", "pass", "look", "pass"],
			[false, true],
			2,
		],
		[
			"takes it back at a look nobody answers, and reads again at the next",
			[true, undefined, true],
			["windows", "pass", "look", "pass", "look", "pass"],
			[false, true, false],
			3,
		],
		[
			"reads nothing at a look once pi was said to draw",
			[true],
			["windows", "pass", "pi", "look", "pass"],
			[false, true],
			1,
		],
		[
			"takes it back at a look where another node stands, and reads that one",
			[true],
			["windows", "pass", "node:2:2", "look", "pass"],
			[false, true, false],
			2,
		],
		[
			"takes it back at a look where no socket is there, reading nothing",
			[true],
			["windows", "pass", "node:none", "look", "pass"],
			[false, true],
			1,
		],
		[
			"waits again at a look for a footer its node was slow to show",
			[false, false, false, false, false, false, true],
			["windows", "pass", "look", "pass"],
			[false],
			TONE_READS + 1,
		],
		[
			"takes it back at once for a footer that has pi draw",
			[true],
			["windows", "pass", "pi"],
			[false, true],
			1,
		],
		[
			"takes no verdict from a read asked before pi was said to draw",
			[true],
			["windows", "pi", "pass"],
			[true],
			1,
		],
		[
			"takes no verdict from a read answered once another node stands",
			[true],
			["windows", "node:2:2", "pass"],
			[],
			1,
		],
		[
			"reads nothing where no socket is there",
			[true],
			["node:none", "windows", "pass", "look", "pass"],
			[],
			0,
		],
		[
			"tells and reads nothing more once stopped",
			[true],
			["windows", "stop", "pass", "windows", "look", "pass"],
			[],
			1,
		],
	];

	it.each(rows)("%s", async (_name, cells, steps, told, reads) => {
		const seen = await watched(cells, steps);

		expect(seen).toEqual({ told, reads });
	});
});
