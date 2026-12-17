/**
 * What the cases of an ended owner row stand on: a fence's pi as its
 * row names it, the readers that judge it (the machine's own pid
 * namespace, another fence, a machine with no namespace), and a tree
 * whose record holds such rows.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { MACHINES_OWN } from "../../../../lib/internal/process/pid-namespace.ts";
import type {
	SpacedOwner,
	TickFacts,
} from "../../../../lib/internal/process-ticks.ts";
import { setUp } from "./sweep-live.ts";

const BOOT = "boot-a";
const FENCE = "pid:[4026533999]";
const BESIDE = "pid:[4026533008]";
/** When the machine booted: a start in ticks is ten milliseconds each on. */
export const BOOTED = Date.now() - 86_400_000;

/** A fence's pi as its row names it: pid 2, started at `ticks`. */
export const row = (ticks: number): SpacedOwner => ({
	pid: 2,
	startedAt: BOOTED + ticks * 10,
	bootId: BOOT,
	startTicks: ticks,
	pidSpace: FENCE,
});

/** A reader in `space` whose own pid 2 started at `own`. */
export const reader = (space: string | undefined, own: number): TickFacts => ({
	alive: (pid) => pid === 2,
	startedAt: async (pid) => (pid === 2 ? BOOTED + own * 10 : undefined),
	startTicks: async (pid) => (pid === 2 ? own : undefined),
	bootId: () => BOOT,
	...(space === undefined ? {} : { pidSpace: () => space }),
});

/**
 * The machine's own namespace, which sees every process when `whole`:
 * below it, in the fence, pid 2 runs at each of `running`'s ticks.
 */
export const above = (running: number[] = [], whole = true): TickFacts => ({
	...reader(MACHINES_OWN, 7),
	nested: async () => ({
		began: Date.now(),
		whole,
		processes: running.map((ticks) => ({ ...row(ticks), startTicks: ticks })),
	}),
});

/** A session's pi in another fence, which sees nothing of the first. */
export const beside = reader(BESIDE, 900);

/** The end a sweep at `at` writes on a row. */
export const endedAt = (at: number) => ({ at, from: MACHINES_OWN });

/** How a pass says the row started at `ticks` on the tree at `path`. */
export const said = (path: string, ticks = 500) => {
	const { pid, startedAt, pidSpace } = row(ticks);
	return { path, pid, startedAt, pidSpace };
};

/**
 * A tree on a branch of its own whose record names `owners`, with the
 * record's folder and file, its rows as the file holds them now, and
 * `forge`, which writes rows on the file as a fenced command could.
 */
export async function heldByRows(owners: readonly SpacedOwner[] = [row(500)]) {
	const made = await setUp();
	const tree = await made.cut("left", ["-b", "left", "@", "main"], owners);
	const records = join(made.state, "cut");
	const file = join(records, "left.json");
	const written = () => JSON.parse(readFileSync(file, "utf8"));
	const rows = (): Record<string, unknown>[] => written().owners;
	const forge = (forged: readonly SpacedOwner[]): void =>
		writeFileSync(file, JSON.stringify({ ...written(), owners: forged }));
	return { ...made, tree, records, file, rows, forge };
}
