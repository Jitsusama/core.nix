import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	formatRuns,
	named,
	nothingMatched,
	reason,
	recordSince,
	refusedByReason,
	runsByPair,
	runsSection,
} from "../../scripts/runs-by-pair.ts";

const DAY = Date.parse("2026-12-15T00:00:00Z");
const NEXT = DAY + 86_400_000;
const MADE = "kestrel-osprey-1796403372";

let sequence = 0;

/** The line a node keeps as a run begins, `minutes` into the day. */
function began(
	minutes: number,
	from: string,
	on: string,
	more: Record<string, unknown> = {},
): { id: string; line: string } {
	sequence += 1;
	const id = `skiff.${sequence}`;
	const at = new Date(DAY + minutes * 60_000).toISOString();
	const line = JSON.stringify({
		run: id,
		at,
		by: { Agent: "fence" },
		sessions: [],
		from,
		on,
		folder: null,
		command: ["true"],
		...more,
	});
	return { id, line };
}

/** The line a node keeps as the run `id` ends. */
function ended(id: string, how: unknown): string {
	return JSON.stringify({ run: id, at: "2026-12-15T12:00:00Z", ended: how });
}

describe("the runs one machine asked of another", () => {
	it("counts a day's runs by pair and by how each ended", () => {
		const ok = began(1, "skiff", MADE);
		const again = began(2, "skiff", "kestrel-osprey-1796442102");
		const letGo = began(3, "skiff", MADE);
		const fenced = began(4, "skiff", "tern");
		const exited = began(5, "skiff", "tern");
		const stopped = began(6, "skiff", "tern");
		const failed = began(7, "skiff", "tern");
		const open = began(8, "skiff", "skiff");
		const act = began(9, "skiff", "tern", {
			act: "restarts-file-events",
			command: undefined,
		});
		const before = began(-1, "skiff", "tern");
		const after = began(24 * 60, "skiff", "tern");
		const record = [
			before.line,
			ok.line,
			again.line,
			letGo.line,
			ended(ok.id, { Exited: 0 }),
			ended(again.id, { Exited: 0 }),
			ended(letGo.id, { Stopped: "its asker let go" }),
			fenced.line,
			ended(fenced.id, { Exited: 126 }),
			exited.line,
			ended(exited.id, { Exited: 1 }),
			stopped.line,
			ended(stopped.id, { Stopped: "it ran longer than two hours" }),
			failed.line,
			ended(failed.id, {
				Failed:
					'tern refused the run: tern declares no act named "nothing-such"',
			}),
			open.line,
			act.line,
			ended(act.id, { Exited: 0 }),
			ended(before.id, { Exited: 0 }),
			after.line,
			"not a line of the record",
			"",
		];

		const { rows, failed: reasons, unread } = runsByPair(record, DAY, NEXT);

		expect(rows).toEqual([
			{
				from: "skiff",
				on: "tern",
				through: "",
				began: 5,
				acts: 1,
				ok: 1,
				letGo: 0,
				fenced: 1,
				exited: 1,
				stopped: 1,
				failed: 1,
				open: 0,
			},
			{
				from: "skiff",
				on: "a made machine",
				through: "",
				began: 3,
				acts: 0,
				ok: 2,
				letGo: 1,
				fenced: 0,
				exited: 0,
				stopped: 0,
				failed: 0,
				open: 0,
			},
			{
				from: "skiff",
				on: "skiff",
				through: "",
				began: 1,
				acts: 0,
				ok: 0,
				letGo: 0,
				fenced: 0,
				exited: 0,
				stopped: 0,
				failed: 0,
				open: 1,
			},
		]);
		expect([...reasons]).toEqual([
			['tern refused the run: tern declares no act named "…"', 1],
		]);
		expect(unread).toBe(1);
	});

	// Joel, 4 December 2026: "mycelium cannot be a hub and spoke". A
	// worker's run of a machine its node can't reach is asked through
	// the machine that made it, and how much goes that way is counted.
	it("counts a run that went through a third machine apart from the pair's direct ones", () => {
		const direct = began(1, "skiff", "gull");
		const asked = began(2, "skiff", "gull", { through: "kestrel" });
		const placed = began(3, MADE, "gull", { run: "kestrel.41" });
		const byMade = began(4, "skiff", "tern", { run: `${MADE}.42` });
		const record = [
			direct.line,
			asked.line,
			placed.line,
			byMade.line,
			ended("kestrel.41", { Exited: 0 }),
		];

		const tally = runsByPair(record, DAY, NEXT);

		expect(
			tally.rows.map((row) => [
				row.from,
				row.on,
				row.through,
				row.began,
				row.ok,
			]),
		).toEqual([
			["a made machine", "gull", "kestrel", 1, 1],
			["skiff", "gull", "", 1, 0],
			["skiff", "gull", "kestrel", 1, 0],
			["skiff", "tern", "a made machine", 1, 0],
		]);
		const section = formatRuns({ ...tally, refused: new Map() }, "2026-12-15");
		expect(section).toContain("| From | On | Through | Began |");
		expect(section).toContain("| skiff | gull | kestrel | 1 | 0 |");
		expect(section).toContain(
			"Through a third machine: 3 of the 4 that began; the rest went direct.",
		);
	});

	it("says a machine made by number as one, and keeps every other name", () => {
		expect(named(MADE)).toBe("a made machine");
		expect(named("tern")).toBe("tern");
		expect(named("skiff-2")).toBe("skiff-2");
	});

	it("counts one refusal met on many machines as one reason", () => {
		const one = `${MADE} refused the run: 4 runs for "skiff" go here already`;
		const other =
			'kestrel-osprey-1796442102 refused the run: 3 runs for "tern" go here already';
		expect(reason(one)).toBe(reason(other));
		expect(reason(one)).toBe(
			'MADE refused the run: N runs for "…" go here already',
		);
		expect(reason("x".repeat(400))).toHaveLength(140);
	});

	// The laptop's first real count, 16 December 2026, said a quest's
	// folder as "quest-workspace/MADE-VVNWMB": the date in a quest's id
	// was read as a made machine's number, so each quest was a reason of
	// its own under a name no machine has.
	it("says a quest's id in a reason as a quest, and as no made machine", () => {
		const lacks = (quest: string) =>
			`${MADE} refused the run: ${MADE} has no folder /home/gull/quest-workspace/${quest}, which the run names`;
		const one = reason(lacks("QEST-20261215-VVNWMB"));
		expect(one).toBe(reason(lacks("QEST-20261106-KP0L6A")));
		expect(one).toBe(
			"MADE refused the run: MADE has no folder /home/gull/quest-workspace/QUEST, which the run names",
		);
	});

	it("counts the refusals a node's log says, by reason", () => {
		const log = [
			"a run is refused: this asks as a strict agent, so it runs here only in that fence: it declares none",
			"a run is refused: this asks as a strict agent, so it runs here only in that fence: it declares none",
			"run: refused a run tern, a worker this machine dialled, asked: it names a folder to run in",
			'run: let tern, a worker this machine dialled, run as a strictly fenced agent\'s: "true"',
			"the link to tern rests",
		].join("\n");

		expect([...refusedByReason(log)]).toEqual([
			[
				"this asks as a strict agent, so it runs here only in that fence: it declares none",
				2,
			],
			["it names a folder to run in", 1],
		]);
	});

	it("writes the day before as a section, saying what it can't see", () => {
		const ok = began(1, "skiff", MADE);
		const record = [ok.line, ended(ok.id, { Exited: 0 })];

		const section = runsSection(
			NEXT + 3_600_000,
			() => record,
			(since, until) =>
				since === DAY && until === NEXT
					? "a run is refused: nowhere: no machine takes it"
					: undefined,
		);

		expect(section).toContain("## Runs Across Machines, 2026-12-15");
		expect(section).toContain("| skiff | a made machine |  | 1 | 1 | 0 |");
		expect(section).toContain(
			"Through a third machine: 0 of the 1 that began; the rest went direct.",
		);
		expect(section).toContain("Began and failed, by reason: none.");
		expect(section).toContain("- 1: nowhere: no machine takes it");
		expect(section).toContain("Known wrong: only this machine's record");
	});

	it("says so where the log can't be read or no record is kept", () => {
		const unread = formatRuns(
			{ rows: [], failed: new Map(), refused: undefined, unread: 0 },
			"2026-12-15",
		);
		expect(unread).toContain("This machine's node began no run that day.");
		expect(unread).toContain("this node's log couldn't be read");
		expect(runsSection(NEXT, () => undefined)).toContain(
			"This machine keeps no record of runs",
		);
	});

	// The first read on the person's machine, 16 December 2026: its
	// record was 940 MB, more than one string holds, the read threw,
	// and the day's measure would have been lost with it.
	it("says a record it can't read in the section, and why, and throws nothing", () => {
		const section = runsSection(NEXT + 3_600_000, () => {
			throw new Error(
				"Cannot create a string longer than 0x1fffffe8 characters",
			);
		});

		expect(section).toContain("## Runs Across Machines, 2026-12-15");
		expect(section).toContain(
			"record of runs couldn't be read, so no run of the day is counted: Cannot create a string longer than",
		);
	});

	it("reads no refusal where the journal says none matched, and can't where it says why", () => {
		expect(
			[
				nothingMatched({ status: 1, stderr: "" }),
				nothingMatched({ status: 1, stderr: "No journal files\n" }),
				nothingMatched({ status: 127, stderr: "" }),
				nothingMatched(new Error("spawn journalctl ENOENT")),
			],
			"ended 1 saying nothing; ended 1 saying why; ended otherwise; never began",
		).toEqual([true, false, false, false]);
	});
});

describe("a record of runs nothing cuts", () => {
	/** How much of the file a read takes here: less than three lines. */
	const PIECE = 512;
	let dir: string | undefined;

	afterEach(() => {
		if (dir !== undefined) rmSync(dir, { recursive: true, force: true });
		dir = undefined;
	});

	/** A record holding `lines`, each ended by a newline but for `tail`. */
	function kept(lines: readonly string[], tail = ""): string {
		dir = mkdtempSync(join(tmpdir(), "runs-by-pair-"));
		const path = join(dir, "runs.jsonl");
		writeFileSync(path, `${lines.map((line) => `${line}\n`).join("")}${tail}`);
		return path;
	}

	/** A run begun and ended each of `count` minutes from `minutes` into the day. */
	function minutesOf(minutes: number, count: number): string[] {
		const lines: string[] = [];
		for (let minute = minutes; minute < minutes + count; minute++) {
			const run = began(minute, "skiff", "tern", { command: ["écho", "…"] });
			const at = new Date(DAY + minute * 60_000 + 1_000).toISOString();
			lines.push(
				run.line,
				JSON.stringify({ run: run.id, at, ended: { Exited: 0 } }),
			);
		}
		return lines;
	}

	it("is read from near the day's first line, each line whole", () => {
		const before = minutesOf(-3 * 24 * 60, 600);
		const day = minutesOf(0, 40);
		const path = kept([...before, ...day]);

		const read = [...(recordSince(path, DAY, PIECE) ?? [])];

		expect(read.slice(-day.length)).toEqual(day);
		expect(read.length).toBeLessThan(day.length + 12);
		expect(before).toContain(read[0]);
		expect(runsByPair(read, DAY, NEXT).rows).toMatchObject([
			{ from: "skiff", on: "tern", began: 40, ok: 40, open: 0 },
		]);
	});

	it("reads whole a line longer than one read takes, and a last line no newline ends", () => {
		const long = began(1, "skiff", "tern", { command: ["x".repeat(5_000)] });
		const last = began(2, "skiff", "tern");
		const path = kept([...minutesOf(-60, 20), long.line], last.line);

		const read = [...(recordSince(path, DAY, PIECE) ?? [])];

		expect(read.slice(-2)).toEqual([long.line, last.line]);
	});

	it("reads from the top a record that holds the day alone", () => {
		const day = minutesOf(0, 30);

		expect([...(recordSince(kept(day), DAY, PIECE) ?? [])]).toEqual(day);
	});

	it("reads the part a node set aside before the file, and neither where none is kept", () => {
		const aside = minutesOf(-3 * 24 * 60, 300);
		const early = minutesOf(0, 10);
		const late = minutesOf(10, 10);
		const path = kept(late);
		writeFileSync(`${path}.1`, `${[...aside, ...early].join("\n")}\n`);

		const read = [...(recordSince(path, DAY, PIECE) ?? [])];

		expect(read.slice(-40)).toEqual([...early, ...late]);
		expect(read.length).toBeLessThan(40 + 12);
		expect(recordSince(`${path}.none`, DAY, PIECE)).toBeUndefined();
	});
});
