/**
 * mesh_sense waiting on a node that restarts under the wait: the wait
 * is asked again once the node answers, from what the node then holds,
 * and where the node stays away the session is told once that the
 * wait is gone and how to lay it again.
 *
 * The node here is a stand-in behind the `mycelium sensed` command:
 * it holds a wait until a record moves, hangs up on it as a node that
 * stops does (the command then ends 69), answers nothing while it is
 * down, and comes back holding nothing, its count begun again.
 */
import { describe, expect, it } from "vitest";
import { commandTray } from "../../../lib/mesh/sensed.ts";
import type { Ran, RunProgram } from "../../../lib/mesh/sprout.ts";
import { until } from "../../support/until.ts";
import { cell, FIRST, UNIT, useCells } from "./support/sense.ts";

useCells();

const answered = (stdout: string): Ran => ({ code: 0, stdout, stderr: "" });

/** How the command ends where the node went while it was asked. */
const HUNG_UP: Ran = {
	code: 69,
	stdout: "",
	stderr:
		"mycelium: the node at /run/kestrel/node.sock hung up unanswered: unexpected end of file\n",
};

/** How it ends where no node is there to ask. */
const NOBODY: Ran = {
	code: 69,
	stdout: "",
	stderr: "mycelium: nothing answered at /run/kestrel/node.sock\n",
};

/** The number a command was asked past, or none. */
const pastOf = (args: readonly string[]): number =>
	args.includes("--after") ? Number(args[args.indexOf("--after") + 1]) : 0;

/** A node's tray behind `mycelium sensed`, which a test stops and starts. */
function node() {
	let up = true;
	let count = 0;
	let held: { seq: number; line: string } | undefined;
	let waiting: { past: number; answer: (ran: Ran) => void } | undefined;
	const waits: number[] = [];
	const moved = (past: number) =>
		// A number above the node's count is from before it began again,
		// and is answered with all it holds.
		held && (held.seq > past || past > count) ? `${held.line}\n` : "";
	const write = (told: unknown[]) => {
		count += 1;
		const line = JSON.stringify({
			cell: "7M6JKG",
			want: FIRST,
			said: UNIT,
			state: "taken",
			seq: count,
			told,
		});
		held = { seq: count, line };
		if (waiting && count > waiting.past) {
			waiting.answer(answered(`${line}\n`));
			waiting = undefined;
		}
	};
	const run: RunProgram = async (_program, args) => {
		if (!up) return NOBODY;
		const past = pastOf(args);
		if (!args.includes("--wait")) return answered(moved(past));
		waits.push(past);
		if (moved(past) !== "" || past > count) return answered(moved(past));
		return new Promise<Ran>((answer) => {
			waiting = { past, answer };
		});
	};
	return {
		run,
		/** The numbers each wait it was asked for was asked past. */
		waits,
		/** Whether it holds a wait now. */
		holds: () => waiting !== undefined,
		/** Take the cell's want, telling nothing of it yet. */
		takes: () => write([]),
		/** Tell the cell its unit's checks pass. */
		tells: () =>
			write([
				{
					unit: UNIT,
					at: "2026-12-04T23:50:00Z",
					changed: ["checks"],
					fields: { checks: "passing" },
				},
			]),
		/** Stop, hanging up on the wait it holds. */
		stops: () => {
			up = false;
			waiting?.answer(HUNG_UP);
			waiting = undefined;
		},
		/** Start again, holding nothing and counting from nothing. */
		starts: () => {
			up = true;
			count = 0;
			held = undefined;
		},
	};
}

/** A cell whose tray is the command asking `kestrel`, its want taken. */
async function waitingOn(kestrel: ReturnType<typeof node>, seconds?: number) {
	const one = cell({
		tray: commandTray(
			() => "7M6JKG",
			() => undefined,
			kestrel.run,
		),
	});
	await one.call({ action: "want", said: UNIT });
	kestrel.takes();
	await one.call({ action: "wait", ...(seconds ? { seconds } : {}) });
	await until("the node holds its wait", kestrel.holds);
	return one;
}

describe("a wait its node's restart cut", () => {
	it("is asked again once the node answers, from what the node then holds", async () => {
		const kestrel = node();
		const one = await waitingOn(kestrel);
		// Down for two reads a minute apart, then back.
		one.onPause(() => {
			if (one.paused.length === 2) kestrel.starts();
		});

		kestrel.stops();
		await until("the wait is asked again", kestrel.holds);
		const quiet = [...one.finished];
		kestrel.takes();
		kestrel.tells();
		await until("the wait's word", () => one.finished.length > 0);

		expect(quiet, "the restart itself is said to nobody").toEqual([]);
		expect(one.paused, "two reads a minute apart found it down").toEqual([
			60_000, 60_000,
		]);
		expect(
			kestrel.waits,
			"asked past what the node held, then past what it holds anew",
		).toEqual([1, 0, 1]);
		expect(one.finished).toHaveLength(1);
		expect(one.finished[0]?.failed, "no failure").toBeUndefined();
		expect(one.finished[0]?.summary).toContain("checks=passing");
		expect(one.finished[0]?.summary).not.toContain("tray");
	});

	it("counts each restart anew, so a long wait outlives every one of them", async () => {
		const kestrel = node();
		const one = await waitingOn(kestrel);
		one.onPause(() => kestrel.starts());

		for (let restart = 0; restart < 7; restart++) {
			kestrel.stops();
			await until(`the wait asked again after restart ${restart}`, () =>
				kestrel.holds(),
			);
			kestrel.takes();
			await until("the wait asked past its want taken", () => kestrel.holds());
		}
		const quiet = [...one.finished];
		kestrel.tells();
		await until("the wait's word", () => one.finished.length > 0);

		expect(quiet, "seven restarts end no wait").toEqual([]);
		expect(one.paused, "a minute's pause for each").toHaveLength(7);
		expect(one.finished[0]?.summary).toContain("checks=passing");
	});

	it("is laid again at once where the node is back before it is read", async () => {
		const kestrel = node();
		const one = await waitingOn(kestrel);

		kestrel.stops();
		kestrel.starts();
		await until("the wait is asked again", kestrel.holds);
		kestrel.takes();
		kestrel.tells();
		await until("the wait's word", () => one.finished.length > 0);

		expect(one.paused, "nothing to wait out").toEqual([]);
		expect(one.finished[0]?.summary).toContain("checks=passing");
		expect(
			one.finished[0]?.summary,
			"and the node is not read in its own place",
		).not.toContain("quarter minute");
	});

	it("says once that the wait is gone, and how to lay it again, where the node stays away", async () => {
		const kestrel = node();
		const one = await waitingOn(kestrel);

		kestrel.stops();
		await until("the wait's end", () => one.finished.length > 0);
		await one.settled();

		expect(one.paused, "a bound of reads ends the trying").toHaveLength(15);
		expect(one.finished, "said once").toHaveLength(1);
		expect(one.finished[0]).toMatchObject({ failed: true });
		const said = one.finished[0]?.summary ?? "";
		expect(said).toMatch(/^The wait for word of what this cell wants is gone/);
		expect(said).toContain("stopped answering while it waited");
		expect(said).toContain("answered none of the 16 reads");
		expect(said, "how to lay it again").toContain(
			"lay the wait again with mesh_sense wait",
		);
		expect(said, "a node that restarted keeps a tray").not.toContain(
			"keeps a tray",
		);
		expect(said).not.toContain("no word of it will come");
	});

	it("ends with its time where it named one and the node is still away", async () => {
		const kestrel = node();
		const one = await waitingOn(kestrel, 90);

		kestrel.stops();
		await until("the wait's end", () => one.finished.length > 0);

		expect(one.paused, "one minute, and under one left").toEqual([60_000]);
		const said = one.finished[0]?.summary ?? "";
		expect(said).toMatch(/is gone.*its time passed before the node answered/);
		expect(said).toContain("lay the wait again with mesh_sense wait");
		expect(said).not.toContain("keeps a tray");
	});

	it("ends a wait the node leaves unanswered again and again, though it answers each read", async () => {
		const kestrel = node();
		let one: Awaited<ReturnType<typeof waitingOn>> | undefined;
		let flaps = false;
		// Once it flaps, the node takes each wait and hangs up ten seconds on.
		const run: RunProgram = async (program, args, options) => {
			if (!(flaps && args.includes("--wait"))) {
				return kestrel.run(program, args, options);
			}
			one?.pass(10);
			return HUNG_UP;
		};
		one = cell({
			tray: commandTray(
				() => "7M6JKG",
				() => undefined,
				run,
			),
		});
		await one.call({ action: "want", said: UNIT });
		kestrel.takes();
		flaps = true;

		await one.call({ action: "wait" });
		await until("the wait's end", () => (one?.finished.length ?? 0) > 0);

		expect(one.finished[0]).toMatchObject({ failed: true });
		const said = one.finished[0]?.summary ?? "";
		expect(said).toMatch(/is gone.*left each of the 16 waits/);
		expect(said).toContain("lay the wait again with mesh_sense wait");
	});
});

describe("a tray read while its node is away", () => {
	it("is said as a node that didn't answer, never as one that keeps no tray", async () => {
		const kestrel = node();
		const one = cell({
			tray: commandTray(
				() => "7M6JKG",
				() => undefined,
				kestrel.run,
			),
		});
		await one.call({ action: "want", said: UNIT });
		kestrel.stops();

		const read = await one.call({ action: "read" });
		await one.call({ action: "wait" });
		await until("the wait's end", () => one.finished.length > 0);

		for (const said of [read, one.finished[0]?.summary ?? ""]) {
			expect(said).toContain("this machine's node didn't answer for the tray");
			expect(said).toContain("nothing answered at /run/kestrel/node.sock");
			expect(said).not.toContain("keeps a tray");
		}
	});
});
