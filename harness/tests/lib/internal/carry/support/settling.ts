/**
 * One session's carry away from a machine and the settle of it, for
 * the tests of what a settle lets go beyond a worktree: a tree a hypha
 * cut on a room, and its temporary folder.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { carryAway } from "../../../../../lib/internal/carry/carry-away.ts";
import {
	type SettleLine,
	type Settling,
	settle,
} from "../../../../../lib/internal/carry/settle.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAt, exec, folder } from "./machines.ts";

/** The session each of these carries is of. */
export const SESSION = "s-1";

/** Where a carry leaves from: the machine's home and its handover folder. */
export interface Left {
	readonly home: string;
	readonly from: string;
}

/**
 * A room whose folder of trees holds one tree cut for `hypha`: a
 * folder right in it named for the hypha, marked with `mark` (the
 * hypha's id in small letters unless one is named, none where it is
 * null), with the checkout under it as `src`; and the home and
 * handover folder its session is carried from.
 */
export async function roomTree(
	made: string[],
	hypha: string,
	mark: string | null = `${hypha.toLowerCase()}\n`,
) {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const trees = join(folder(made, "room"), "trees");
	const top = join(trees, `w-${hypha.toLowerCase()}`);
	const tree = await cloneAt(origin, join(top, "src"));
	if (mark !== null) writeFileSync(join(top, ".quest"), mark);
	const from = join(folder(made, "scratch"), hypha, "handover", "kestrel");
	return { origin, home, trees, top, tree, from };
}

/**
 * A worktree on `topic` at `~/trees/app-topic` of a checkout made at
 * `~/src/app` in `home`; answers the worktree's folder.
 */
export async function worktreeIn(
	made: string[],
	home: string,
): Promise<string> {
	const checkout = await cloneAt(
		await bareOrigin(made),
		join(home, "src", "app"),
	);
	const tree = join(home, "trees", "app-topic");
	await git(checkout, "worktree", "add", "-q", "-b", "topic", tree);
	return tree;
}

/**
 * Carries `trees` away for {@link SESSION} of `hypha` into the
 * handover, with what of `scratch` goes where one is named.
 */
export async function carriedAway(
	at: Left,
	hypha: string,
	trees: readonly string[],
	scratch?: string,
): Promise<void> {
	await carryAway({
		exec,
		into: at.from,
		home: at.home,
		quest: hypha,
		session: { id: SESSION, cwd: trees[0] ?? at.home },
		trees,
		...(scratch === undefined ? {} : { scratch }),
	});
}

/** Where a settle of a carry from `at` writes down what goes, unless told. */
export const stateOf = (at: Left): string =>
	join(at.home, ".state", "carry-settle");

/** What the record under `state` holds: each line's folder and what was done. */
export function recordedIn(state: string): { path: string; did: string }[] {
	return readFileSync(join(state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line))
		.map(({ path, did }) => ({ path, did }));
}

/**
 * Settles that carry on a machine where nothing live stands in its
 * trees, no other session of its hypha runs and no scratch is kept,
 * but for what `over` says of it; answers what it said, the trees
 * whose record it dropped, and whether it settled.
 */
export async function settledSaid(
	at: Left,
	over: Partial<Settling> = {},
): Promise<{ whole: boolean; lines: SettleLine[]; forgot: string[] }> {
	const lines: SettleLine[] = [];
	const forgot: string[] = [];
	const whole = await settle({
		exec,
		from: at.from,
		session: SESSION,
		home: at.home,
		runsHere: false,
		holderOf: async () => undefined,
		forget: (gone) => forgot.push(gone),
		say: (line) => lines.push(line),
		temp: { roots: [], state: stateOf(at) },
		...over,
		seated: over.seated ?? (() => undefined),
	});
	return { whole, lines, forgot };
}
