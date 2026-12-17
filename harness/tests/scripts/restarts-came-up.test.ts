/**
 * `scripts/restarts-came-up.ts` counts, for each harness laid, the
 * starts a folder's session logs asked for and what became of each.
 */

import { mkdirSync, mkdtempSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { CAME_UP } from "../../lib/internal/reload/came-up.ts";
import { RESTARTING } from "../../lib/internal/reload/started-again.ts";
import { main } from "../../scripts/restarts-came-up.ts";

const NOON = Date.parse("2026-12-17T12:00:00Z");
const NEW = "/store/abc-harness-0.1.0-57b8dfe4";
const at = (ms: number) => new Date(NOON + ms).toISOString();

/** The entry a session writes as it asks for its start, `ms` from noon. */
const asking = (ms: number) => ({
	type: "custom",
	customType: RESTARTING,
	data: { laid: NEW, at: at(ms) },
});

/** The mark the pi that came up writes four seconds after the ask at `ms`. */
const mark = (ms: number) => ({
	type: "custom",
	customType: CAME_UP,
	data: { laid: NEW, runs: NEW, asked: at(ms), at: at(ms + 4_000) },
});

/** A folder of logs, one for each named list of entries, each last written at noon. */
function logs(named: Record<string, readonly unknown[]>): string {
	const folder = mkdtempSync(join(tmpdir(), "restarts-"));
	mkdirSync(join(folder, "in-a-folder"));
	for (const [name, entries] of Object.entries(named)) {
		const log = join(folder, name);
		writeFileSync(
			log,
			entries.map((entry) => `${JSON.stringify(entry)}\n`).join(""),
		);
		utimesSync(log, NOON / 1000, NOON / 1000);
	}
	return folder;
}

/** What the script says of `folder` an hour after noon, asked with `args`. */
async function said(folder: string, ...args: string[]): Promise<string[]> {
	const lines: string[] = [];
	const code = await main(
		[...args, folder],
		(line) => lines.push(line),
		NOON + 3_600_000,
	);
	expect(code).toBe(0);
	return lines;
}

const HOUR_BEFORE = -3_600_000;

it("counts a folder's starts for each harness and names those that failed", async () => {
	const folder = logs({
		"t_one.jsonl": [asking(0), mark(0)],
		"in-a-folder/t_two.jsonl": [asking(1_000)],
		"t_old.jsonl": [asking(30 * HOUR_BEFORE), mark(30 * HOUR_BEFORE)],
		"notes.txt": [asking(0)],
	});

	expect(await said(folder)).toEqual([
		"57b8dfe4: 2 restarts begun: 1 came up on it, 1 never came up.",
		`  57b8dfe4 never: session two, asked ${at(1_000)}`,
	]);
});

it("says the same as one line of data for a program", async () => {
	const marked = logs({ "t_one.jsonl": [asking(0), mark(0)] });
	const unmarked = logs({ "t_one.jsonl": [asking(0)] });

	const [line] = await said(marked, "--json");
	const [none] = await said(unmarked, "--json");

	expect(JSON.parse(line ?? "")).toMatchObject({
		logs: 1,
		laid: [{ laid: "57b8dfe4", read: true, begun: 1, "came-up": 1, never: 0 }],
		wrong: [],
	});
	expect(JSON.parse(none ?? "")).toMatchObject({
		laid: [{ laid: "57b8dfe4", read: false, begun: 1 }],
		wrong: [],
	});
});

it("says so where no session asked for a start", async () => {
	expect(await said(logs({}), "--hours", "2")).toEqual([
		`No session asked to be started again since ${at(HOUR_BEFORE)}, in 0 logs read.`,
	]);
});

it("refuses hours that are no number above nought", async () => {
	expect(await main(["--hours", "none"], () => {}, NOON)).toBe(2);
});
