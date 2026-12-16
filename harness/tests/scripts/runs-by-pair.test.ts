import { describe, expect, it } from "vitest";
import {
	formatRuns,
	named,
	reason,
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
		].join("\n");

		const { rows, failed: reasons, unread } = runsByPair(record, DAY, NEXT);

		expect(rows).toEqual([
			{
				from: "skiff",
				on: "tern",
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
		const record = [ok.line, ended(ok.id, { Exited: 0 })].join("\n");

		const section = runsSection(
			NEXT + 3_600_000,
			() => record,
			(since, until) =>
				since === DAY && until === NEXT
					? "a run is refused: nowhere: no machine takes it"
					: undefined,
		);

		expect(section).toContain("## Runs Across Machines, 2026-12-15");
		expect(section).toContain("| skiff | a made machine | 1 | 1 | 0 |");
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
});
