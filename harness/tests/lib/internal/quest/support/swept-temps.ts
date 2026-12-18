/**
 * A machine that keeps hyphae's temporary folders apart from their
 * scratches, and one pass of the sweep over them
 * (lib/internal/quest/workspace/temps-swept.ts), for the tests of
 * what that pass takes and of what its node's word keeps.
 */

import * as disk from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { onTestFinished } from "vitest";
import type { Standing } from "../../../../../lib/core/work/node-stands.ts";
import {
	type HyphaRead,
	TEMP_QUIET_MS,
	type TempsSight,
	type TempsSweptAsking,
	tempsSweptPass,
} from "../../../../../lib/internal/quest/workspace/temps-swept.ts";

/** A sealed hypha, and another beside it. */
export const SEALED = "QEST-20261203-AAAAAA";
export const OTHER = "QEST-20261203-BBBBBB";

/** A session of a hypha, and one whose record comes after it. */
export const SESSION = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";
export const LATER = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5c";

/** A time well past the day a folder must lie quiet. */
export const LONG_AGO = new Date(Date.now() - 3 * TEMP_QUIET_MS);

/**
 * A machine: its temporary folders apart, its hyphae's records and
 * what it keeps. It is removed once the test that made it is done.
 */
export function machine() {
	const home = disk.realpathSync(
		disk.mkdtempSync(join(tmpdir(), "temps-swept-")),
	);
	onTestFinished(() => disk.rmSync(home, { recursive: true, force: true }));
	const at = {
		home,
		temps: join(home, "temps"),
		records: join(home, "hyphae"),
		registry: join(home, "sessions"),
		root: join(home, "scratch"),
		state: join(home, "state"),
		hyphae: new Map<string, HyphaRead>(),
	};
	for (const dir of [at.temps, at.registry, at.root, at.state]) {
		disk.mkdirSync(dir);
	}
	// A pass of the sweep before these listed one that would go.
	disk.writeFileSync(join(at.state, ".listed-by-sweep"), "");
	return at;
}

export type Machine = ReturnType<typeof machine>;

/** Writes a hypha's record on the machine, saying `status`, and has the pass read it. */
export function hypha(
	at: Machine,
	id: string,
	status: string,
	trees: readonly string[] = [],
): void {
	disk.mkdirSync(join(at.records, id), { recursive: true });
	disk.writeFileSync(
		join(at.records, id, "README.md"),
		`---\nid: ${id}\nstatus: ${status}\n---\n\n# A Hypha\n`,
	);
	at.hyphae.set(id, { status, records: at.records, trees });
}

/** A hypha's temporary folder holding 4 bytes, nothing of it written since long ago. */
export function temp(at: Machine, id: string): string {
	const folder = join(at.temps, id);
	disk.mkdirSync(join(folder, "lab"), { recursive: true });
	disk.writeFileSync(join(folder, "lab", "core"), "dump");
	for (const one of [
		join(folder, "lab", "core"),
		join(folder, "lab"),
		folder,
	]) {
		disk.utimesSync(one, LONG_AGO, LONG_AGO);
	}
	return folder;
}

/** Writes a session's record naming `quest`, closed on purpose unless `open`. */
export function session(
	at: Machine,
	quest: string,
	open = false,
	id = SESSION,
): void {
	disk.writeFileSync(
		join(at.registry, `${id}.json`),
		JSON.stringify({
			sessionId: id,
			instanceId: "i-1",
			cwd: at.home,
			openedAt: "2026-12-03T10:00:00.000Z",
			quest,
			...(open ? {} : { closedAt: "2026-12-03T11:00:00.000Z" }),
		}),
	);
}

/** A node's word that every session it is asked of ended. */
export const allEnded = (ids: readonly string[]): Map<string, Standing> =>
	new Map(ids.map((id): [string, Standing] => [id, "ended"]));

/** One pass over the machine; answers what it said and what it logged. */
export async function pass(
	at: Machine,
	over: Partial<TempsSweptAsking> = {},
	sight: TempsSight = {},
): Promise<{ lines: string[]; logged: Record<string, unknown>[] }> {
	const lines: string[] = [];
	const logged: Record<string, unknown>[] = [];
	await tempsSweptPass({
		temps: at.temps,
		listOnly: false,
		tell: (line) => lines.push(line),
		log: (line) => logged.push(line),
		hyphae: async () => at.hyphae,
		nodeSays: async (ids) => allEnded(ids),
		stoodIn: async () => undefined,
		...over,
		sight: {
			registries: [at.registry],
			runs: () => "gone",
			parked: () => [],
			roots: [at.root],
			owed: () => ({ owed: [], unread: 0 }),
			state: at.state,
			working: () => [],
			...sight,
		},
	});
	return { lines, logged };
}

/** Whether anything lies at `path`, said so a failed expect names which. */
export const lies = (path: string): string =>
	disk.existsSync(path) ? "there" : "gone";

/** How a line names the sealed hypha's folder. */
export const named = (folder: string, id = SEALED): string =>
	`temporary folders: ${folder}, of hypha ${id}, autolysed`;

/** The line of counts a pass over `at` ends on. */
export const counts = (at: Machine, took: string, rest: string): string =>
	`temporary folders: under ${at.temps} this machine ${took}; ${rest}`;

/** How that line ends where every folder there is a sealed hypha's. */
export const SEALED_ONLY =
	"of a hypha under way, never taken, 0; of a hypha no record here names 0; not a hypha's folder 0";
