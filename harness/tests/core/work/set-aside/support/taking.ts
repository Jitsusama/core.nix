/**
 * What the cases of a sweep's count and take share: a bench whose
 * folders go when its case ends, a paced sweep's ask over it, and a
 * clock a day past the days a tree set aside stands.
 */

import { existsSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach } from "vitest";
import type { SetAsideAsk } from "../../../../../lib/core/work/set-aside/taken.ts";
import { SWEEP_NUMBERS } from "../../../../../lib/core/work/sweep-numbers.ts";
import { disposeRepo } from "../../../../support/git-fixture.ts";
import { type Bench, bench, cutTree, DAY_MS } from "./cut-aside.ts";

/**
 * The maker of a file's benches: each call gives a bench and a tree
 * cut from it, not yet set aside, and both go when the case ends.
 */
export function benches(): (
	files?: Record<string, string>,
) => Promise<{ at: Bench; tree: string }> {
	const made: Bench[] = [];
	afterEach(() => {
		for (const at of made.splice(0)) {
			disposeRepo(at.repo);
			rmSync(at.root, { recursive: true, force: true });
		}
	});
	return async (files) => {
		const at = await bench(files);
		made.push(at);
		return { at, tree: await cutTree(at, "snapshot-a") };
	};
}

/** Whether anything stands at `path`, in a word a failure can say. */
export function there(path: string): "there" | "gone" {
	return existsSync(path) ? "there" : "gone";
}

/** A day past the days a tree set aside stands. */
export const PAST = (): number =>
	Date.now() + (SWEEP_NUMBERS.setAsideDays + 1) * DAY_MS;

/** A paced sweep's ask over the bench's folders, past the days, nothing busy. */
export function ask(at: Bench, over: Partial<SetAsideAsk> = {}): SetAsideAsk {
	return {
		dir: at.stranded,
		keptOut: at.keptOut,
		takes: true,
		now: PAST(),
		// The first tree by name first, whatever the hour.
		turn: 0,
		busyAmong: async () => new Set<string>(),
		...over,
	};
}

/** Where what the tree at `stands` held that was no checkout's goes. */
export function outOf(at: Bench, stands: string): string {
	return join(at.keptOut, basename(stands));
}
