/**
 * A folder set aside with a repository deep in it, the ask a keep of
 * its git work is made with, and what was kept read back: what the
 * tests of the keep share.
 */

import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach } from "vitest";
import { spawnExec } from "../../../../../lib/core/exec/index.ts";
import {
	type AsideWork,
	KEEP_NOTE,
	type WorkAsking,
	type WorkKeep,
} from "../../../../../lib/internal/room/lane-aside-work.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	lies,
	removeAll,
} from "../../carry/support/machines.ts";

export const NAME = "abc123-1205082752-3b885b54";
export const NOW = Date.parse("2026-12-19T09:00:00Z");
export const DAY = 24 * 60 * 60 * 1000;
export const NOTE = {
	stood: `/room/trees/${NAME}`,
	machine: "kestrel",
	session: "01a24551-25de-7528-af05-ab00eba482f1",
};

/**
 * A folder set aside holding a build, and a clone nine folders deep
 * that holds what its origin does; `made` takes what to remove after.
 */
async function asideIn(made: string[]) {
	const at = join(folder(made, "aside"), NAME);
	mkdirSync(join(at, ".tmp"), { recursive: true });
	writeFileSync(join(at, "build.bin"), "12345");
	writeFileSync(join(at, ".tmp", "x"), "abc");
	const origin = await bareOrigin(made);
	const clone = await cloneAt(
		origin,
		join(at, "a", "b", "c", "d", "e", "f", "g", "h", "clone"),
	);
	const kept = join(folder(made, "kept"), ".lanes-kept");
	const asking: WorkAsking = {
		exec,
		inNone: spawnExec({ cwd: "/" }),
		kept,
		now: () => NOW,
		// The sweeper's own environment, which names no repository.
		env: {},
	};
	return { at, origin, clone, kept, asking, rel: "a/b/c/d/e/f/g/h/clone" };
}

/**
 * What a file of the keep's tests sets up once: the folders its
 * tests make, removed after each, and a folder set aside among them.
 */
export function asides() {
	const made: string[] = [];
	afterEach(() => removeAll(made));
	return { made, aside: () => asideIn(made) };
}

/** The keep `work` names, as its note says it; it throws where the work wasn't kept. */
export function keepOf(work: AsideWork | string): WorkKeep & { at: string } {
	if (typeof work === "string") throw new Error(work);
	if (work.keep === undefined) throw new Error("no work was kept");
	const note: WorkKeep = JSON.parse(
		readFileSync(join(work.keep.at, KEEP_NOTE), "utf8"),
	);
	return { ...note, at: work.keep.at };
}

/** The keeps that lie in the place for them, each by its folder's name and its own. */
export const keepsIn = (kept: string): string[] =>
	lies(kept) === "gone"
		? []
		: readdirSync(kept).flatMap((name) =>
				readdirSync(join(kept, name)).map((one) => `${name}/${one}`),
			);
