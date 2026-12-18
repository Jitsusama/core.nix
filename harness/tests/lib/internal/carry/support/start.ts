/**
 * A checkout a session was started in, under a home's `src`, where
 * the fence keeps its git settings, for the tests of what a carry
 * takes of the files never added in it: the places it is judged
 * against, files written into it, and a moment to weigh them by.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { StartPlaces } from "../../../../../lib/internal/carry/start-folder.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAt, folder } from "./machines.ts";

/** A checkout on a branch under a home's `src`, where the fence keeps its settings, and the places it is judged against; `made` keeps its folders for removal. */
export async function started(made: string[], largest?: number) {
	const home = folder(made, "home");
	const trees = join(home, "state", "work", "trees");
	const tree = await cloneAt(await bareOrigin(made), join(home, "src", "app"));
	await git(tree, "checkout", "-q", "-b", "topic");
	const places: StartPlaces = {
		home,
		trees,
		...(largest === undefined ? {} : { largest }),
	};
	return { tree, places, home };
}

/**
 * A moment after every file made so far and before any made after
 * it. It waits on either side: a file's change time is stamped from
 * the kernel's coarse clock, a tick behind the clock this reads, so
 * a file made in the same few milliseconds could fall on either side.
 */
export async function moment(): Promise<number> {
	// A real pause is the point: the kernel stamps a file's times from
	// its own clock, which no timer a test drives moves.
	const tick = () => new Promise((done) => setTimeout(done, 25));
	await tick();
	const now = Date.now();
	await tick();
	return now;
}

/** Writes each of `names` in `tree`, making the folder it lies in. */
export function write(tree: string, ...names: string[]): void {
	for (const name of names) {
		mkdirSync(join(tree, name, ".."), { recursive: true });
		writeFileSync(join(tree, name), `${name}\n`);
	}
}
