/**
 * What stands cut ahead on a machine, over every session
 * (trees-ahead-cut.ts): how many trees, held to a count, and those
 * of a session no pass has named for a day, which are taken away.
 *
 * A tree cut ahead is taken up by its session's arrival, or taken
 * away by a later pass that names it no more or that drops the
 * landing. A session that ends where it runs, or whose machine is
 * lost, sends neither, and on a cloud machine the ask that cuts
 * trees can be put by any fenced session there, naming a session
 * that never was. Each tree is still only a clean checkout of a
 * commit its remote holds, so none of that harms anybody's work,
 * but it would hold disk for good. So every ask first takes away
 * the trees of each record no pass has written for
 * {@link AHEAD_KEPT_MS}, and cuts none past {@link AHEAD_STAND_MOST}
 * standing on the machine. No timer and no other program sweeps
 * them: the next ask does, whoever's it is, and a machine nobody
 * asks holds what it held.
 *
 * Both read the records, {@link RECORDS_READ_MOST} of them at an
 * ask. A record stands only while a tree it names does
 * (trees-ahead-record.ts), so an ask that cuts nothing adds none,
 * and the records never pass the trees that stand: the count is
 * reached long before the reading's bound is.
 *
 * A tree a record no pass writes any more names may be named by a
 * newer one all the same, as after its session changed machine,
 * since a record is kept by the machine a session runs on. Such a
 * tree stays: only the old record goes.
 */

import { readdirSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { aheadTakenOut, goingAhead, standsAhead } from "./trees-ahead-mark.ts";
import { cutAheadForgotten, cutAheadRead } from "./trees-ahead-record.ts";

/** The most trees that stand cut ahead on a machine, over every session. */
export const AHEAD_STAND_MOST = 256;

/** How long a session's trees stay cut ahead with no pass naming them. */
export const AHEAD_KEPT_MS = 24 * 60 * 60_000;

/** The most records read at one ask. */
const RECORDS_READ_MOST = 1024;

/** The names in `folder`, none where it can't be listed. */
function namesIn(folder: string): string[] {
	try {
		return readdirSync(folder).sort();
	} catch {
		// Gone, or no folder: it holds no record.
		return [];
	}
}

/**
 * The records under `records`, each at
 * `<machine>/<hypha>/<session>.json`, the first
 * {@link RECORDS_READ_MOST} of them.
 */
function recordsUnder(records: string): string[] {
	const files: string[] = [];
	for (const machine of namesIn(records)) {
		for (const hypha of namesIn(join(records, machine))) {
			for (const name of namesIn(join(records, machine, hypha))) {
				if (!name.endsWith(".json")) continue;
				if (files.length === RECORDS_READ_MOST) return files;
				files.push(join(records, machine, hypha, name));
			}
		}
	}
	return files;
}

/** How many trees the records under `records` name that stand cut ahead in `home` now. */
export function aheadStanding(records: string, home: string): number {
	let standing = 0;
	for (const file of recordsUnder(records)) {
		for (const one of cutAheadRead(file)) {
			if (standsAhead(one.path, home) !== undefined) standing += 1;
		}
	}
	return standing;
}

/** When the record at `file` was last written, in milliseconds; nothing where it is gone. */
function writtenAt(file: string): number | undefined {
	try {
		return statSync(file).mtimeMs;
	} catch {
		// Taken away since it was listed.
		return undefined;
	}
}

/**
 * Takes away the trees of each record under `at.records` that no
 * pass has written for {@link AHEAD_KEPT_MS}, the record at `but`
 * apart, which is the asking session's own. A tree that holds a
 * file git doesn't stays with its record, as a pass leaves it, one
 * an arrival took up is its session's, and one a record written
 * since names is that record's. Answers how many trees it took
 * away.
 */
export async function aheadAgedOut(
	at: {
		readonly exec: Exec;
		readonly records: string;
		readonly home: string;
		readonly now: number;
	},
	but: string,
): Promise<number> {
	let taken = 0;
	const aged: string[] = [];
	const named = new Set<string>();
	for (const file of recordsUnder(at.records)) {
		const written = writtenAt(file);
		if (written === undefined) continue;
		if (file !== but && at.now - written > AHEAD_KEPT_MS) {
			aged.push(file);
			continue;
		}
		for (const one of cutAheadRead(file)) named.add(one.path);
	}
	for (const file of aged) {
		const session = basename(file, ".json");
		let stay = 0;
		for (const one of cutAheadRead(file)) {
			if (named.has(one.path)) continue;
			const stands =
				standsAhead(one.path, at.home) ?? goingAhead(one.path, at.home);
			// Gone, an arrival's, or cut for another session since.
			if (stands === undefined || stands.session !== session) continue;
			const out = await aheadTakenOut(at.exec, stands, one.path);
			if (out === "gone") taken += 1;
			else if (out !== "another's") stay += 1;
		}
		if (stay === 0) cutAheadForgotten(file);
	}
	return taken;
}
