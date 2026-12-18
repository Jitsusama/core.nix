/**
 * A machine for the cases of the sweep's pass over the trees a carry
 * brought (`lib/core/work/carried-swept.ts`): a checkout, a folder of
 * the work tool's records, what its node and its hyphae say, and a
 * pass over them, shared by the files those cases are told in.
 */

import { existsSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, beforeEach } from "vitest";
import { spawnExec } from "../../../../lib/core/exec/index.ts";
import type {
	CarriedSight,
	HyphaeWord,
	HyphaOfCarried,
} from "../../../../lib/core/work/carried-judged.ts";
import {
	type CarriedAsking,
	carriedTreesPass,
} from "../../../../lib/core/work/carried-swept.ts";
import { LISTED_FIRST_MS } from "../../../../lib/core/work/listed-first.ts";
import type { Standing } from "../../../../lib/core/work/node-stands.ts";
import { standsAs } from "../../../../lib/internal/carry/stands-as.ts";
import type { NestedProcess } from "../../../../lib/internal/process/nested.ts";
import { MACHINES_OWN } from "../../../../lib/internal/process/pid-namespace.ts";
import type { TickFacts } from "../../../../lib/internal/process-ticks.ts";
import { CARRIED } from "../../../../lib/internal/work-records.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";

/** The session each case's tree was carried for. */
export const SESSION = "01a289a6-0000-7000-8000-000000000001";

/** When each case's first pass runs. */
export const MADE = Date.parse("2026-12-18T12:00:00Z");

/** A day after it, when a tree listed then is due. */
export const A_DAY_ON = MADE + LISTED_FIRST_MS;

/** A pid namespace of a seat, as a record names one. */
export const A_SEAT = "pid:[4026532857]";

/** A commit's author, where a tree has none of its own. */
export const AS = [
	"-c",
	"user.name=Test",
	"-c",
	"user.email=test@example.com",
	"-c",
	"commit.gpgsign=false",
];

export let root = "";
export let checkout = "";
export let records = "";
/** How the node says each session stands; one unnamed stands `unknown`. */
export let stands = new Map<string, Standing>();
/** What the hyphae say, as a case sets it. */
export let hyphae = {
	naming: new Map<string, HyphaOfCarried[]>(),
	listing: new Map<string, HyphaOfCarried[]>(),
	present: new Set<string>(),
};
/** Each git the pass ran, as its words. */
export let ran: string[][] = [];

/** Makes each case of the file that calls it a machine of its own, and clears it after. */
export function carriedPassRig(): void {
	const scratch = scratchFolder("carried-swept-");
	beforeEach(async () => {
		// As the disk has it, which is how git names a worktree's folder.
		root = realpathSync(scratch());
		records = join(root, "cut");
		mkdirSync(records);
		checkout = await freshRepo("checkout");
		stands = new Map([[SESSION, "ended"]]);
		hyphae = { naming: new Map(), listing: new Map(), present: new Set() };
		ran = [];
	});

	afterEach(() => {
		disposeRepo(checkout);
	});
}

/** Where a record of the tree at `path` is kept, under `key`. */
export const recordAt = (key: string): string => join(records, `${key}.json`);

/**
 * File the tree at `path` as an arrival does: the carry's own, held by
 * `sessions` and no process, in the folder that stands there now, and
 * whatever `more` says besides.
 */
export function filed(
	path: string,
	sessions: readonly string[] = [SESSION],
	more: Record<string, unknown> = {},
): string {
	const key = `carried-${basename(path)}`;
	writeFileSync(
		recordAt(key),
		JSON.stringify({
			identity: { key, shareable: false },
			path,
			providerId: CARRIED,
			sessions,
			arrived: { stood: standsAs(path), carries: ["a-carry"] },
			...more,
		}),
	);
	return recordAt(key);
}

/**
 * File the tree at `path` as the work tool does too, under a name of
 * that tool's own, held by `sessions`.
 */
export function twinFiled(
	path: string,
	sessions: readonly string[] = [SESSION],
): string {
	const key = "worktree-app";
	writeFileSync(
		recordAt(key),
		JSON.stringify({
			identity: { key, shareable: false },
			path,
			providerId: "git-worktree",
			sessions,
		}),
	);
	return recordAt(key);
}

/**
 * A worktree of the checkout at `name`, on a branch of that name its
 * remote holds, filed as carried.
 */
export async function carriedTree(name = "app"): Promise<string> {
	const path = join(root, name);
	await git(checkout, "worktree", "add", "-q", "-b", name, path);
	await git(checkout, "update-ref", `refs/remotes/origin/${name}`, name);
	filed(path);
	return path;
}

/** The machine's own account of its processes, where only `running` run. */
export function facts(
	running: readonly NestedProcess[] = [],
	whole = true,
): TickFacts {
	return {
		startedAt: async () => undefined,
		alive: () => false,
		pidSpace: () => MACHINES_OWN,
		nested: async () => ({
			began: Date.now() + 1,
			processes: running,
			whole,
		}),
	};
}

/** What one pass said and wrote. */
export interface Passed {
	readonly told: string[];
	readonly logged: Record<string, unknown>[];
	readonly journaled: [string, string][];
}

/** One pass at `at`, asked as `more` says over a machine that reads whole. */
export async function pass(
	at: number,
	more: Partial<CarriedAsking> & { sight?: CarriedSight } = {},
): Promise<Passed> {
	const told: string[] = [];
	const logged: Record<string, unknown>[] = [];
	const journaled: [string, string][] = [];
	const exec = spawnExec({ timeoutMs: 60_000 });
	const { sight, ...asked } = more;
	const said: HyphaeWord = {
		naming: (session) => hyphae.naming.get(session) ?? [],
		listing: (path) => hyphae.listing.get(path) ?? [],
		present: hyphae.present,
	};
	await carriedTreesPass({
		listOnly: false,
		tell: (line) => told.push(line),
		log: (line) => logged.push(line),
		journal: (dir, line) => journaled.push([dir, line]),
		node: async (sessions) =>
			new Map(sessions.map((one) => [one, stands.get(one) ?? "unknown"])),
		hyphae: async () => said,
		listedAt: join(root, "carried-trees-listed.json"),
		lockAt: join(root, "carried-trees.lock"),
		records,
		...asked,
		sight: {
			now: () => at,
			seesAll: async () => true,
			busy: async () => new Set(),
			facts: facts(),
			git: {
				exec: (command, args) => {
					ran.push([command, ...args]);
					return exec(command, args);
				},
				fenced: false,
			},
			...sight,
		},
	});
	return { told, logged, journaled };
}

/** A pass that lists, then one a day on that takes what it listed. */
export async function listedThenDue(
	more: Partial<CarriedAsking> & { sight?: CarriedSight } = {},
): Promise<Passed> {
	await pass(MADE, more);
	return pass(A_DAY_ON, more);
}

/** Whether something stands at `path` or it is gone. */
export const standing = (path: string): string =>
	existsSync(path) ? "stands" : "gone";

/** The line a pass said of the tree at `path`. */
export const lineOf = (told: readonly string[], path: string): string =>
	told.find((line) => line.includes(path)) ?? "";

/** A hypha of a tree, ended where `ended` says why. */
export const hypha = (id: string, ended?: string): HyphaOfCarried => ({
	id,
	dir: join(root, "hyphae", id),
	...(ended === undefined ? {} : { ended }),
});
