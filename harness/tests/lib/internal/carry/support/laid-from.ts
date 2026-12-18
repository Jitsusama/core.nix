/**
 * A session whose scratch was laid from its archive after it came,
 * the archive standing beside its done file: for the tests of what
 * takes that archive away (scratch-taken.ts), with what they read
 * and rewrite of its record and its done file.
 */

import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { newestArrival } from "../../../../../lib/internal/carry/arrival-from.ts";
import {
	type ArrivalRecord,
	recordArrival,
	recordRead,
} from "../../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../../lib/internal/carry/handover.ts";
import { laysLate } from "../../../../../lib/internal/carry/scratch-late.ts";
import {
	standsLaid,
	takeLaid,
	takesLaid,
} from "../../../../../lib/internal/carry/scratch-taken.ts";
import { QUEST, SESSION } from "./arriving.ts";
import { cameWithout } from "./came-without.ts";
import { folder } from "./machines.ts";
import { writtenAt, wrote } from "./scratch-archive.ts";

export const ARCHIVE = `${SESSION}.scratch.tar`;

/** When the arrival ended, when its archive was laid, and a look after. */
export const CAME = Date.parse("2026-12-16T12:00:00.000Z");
export const LAID = CAME + 5 * 60_000;
export const AFTER = LAID + 60_000;
export const iso = (at: number) => new Date(at).toISOString();

/** A time a file was written that is later than any a carry packed here. */
export const LATER = Math.floor(Date.now() / 1000) + 3600;
/** One earlier than any. */
export const EARLIER = 1_000_000_000;
/** When the files a case names were written where they left: before it came. */
export const WRITTEN = CAME / 1000 - 3600;

/**
 * A session whose scratch was laid from its archive after it came,
 * in folders of `made`: the scratch it left held `files` beside
 * `labs/out.txt`, and `before` is done to the scratch here before
 * the archive is laid. Its archive crossed gzipped where `gzipped`
 * says so.
 */
export async function laidFrom(
	made: string[],
	files: Readonly<Record<string, string>> = {},
	before: (scratch: string) => void = () => {},
	gzipped = false,
) {
	const left = folder(made, "left");
	for (const [path, holds] of Object.entries(files)) {
		writtenAt(wrote(left, path, holds), WRITTEN);
	}
	const one = await cameWithout({
		workspaces: folder(made, "workspaces"),
		left,
		held: folder(made, "held"),
		session: SESSION,
		quest: QUEST,
		came: CAME,
		gzipped,
	});
	before(one.scratch);
	one.lands();
	const { workspaces } = one;
	laysLate({ workspaces, session: SESSION, now: LAID, room: false });
	const standing = (again = false) => {
		const newest = newestArrival(SESSION, workspaces, AFTER);
		if (newest === undefined) throw new Error("no arrival is recorded");
		return standsLaid(newest, workspaces, SESSION, again);
	};
	const packed = readFileSync(one.archive);
	return {
		...one,
		bytes: packed.length,
		sha256: createHash("sha256").update(packed).digest("hex"),
		standing,
		/** Takes what stands, which a case that takes is owed. */
		take: (at: Partial<Parameters<typeof takeLaid>[2]> = {}) => {
			const stands = standing(true);
			if (stands === undefined) throw new Error("no archive stands");
			return takeLaid(stands, SESSION, { now: AFTER, ...at });
		},
		takes: (now = AFTER) => takesLaid({ workspaces, session: SESSION, now }),
	};
}

/** {@link laidFrom} in folders of `made`, for a file whose every case lays one. */
export const laidWith =
	(made: string[]) =>
	(
		files?: Readonly<Record<string, string>>,
		before?: (scratch: string) => void,
	) =>
		laidFrom(made, files, before);

/** The session's arrival as its record under `scratch` says it now. */
export const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

/** The record under `scratch` written anew as `change` makes it. */
export function recordedAnew(
	scratch: string,
	change: (record: Record<string, unknown>) => Record<string, unknown>,
): void {
	const anew = change(recorded(scratch)) as unknown as ArrivalRecord;
	recordArrival(scratch, SESSION, anew);
}

/** The done file beside `archive`, written anew as `change` makes it. */
export function doneAnew(
	archive: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
): void {
	const file = doneFileOf(dirname(archive), SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify(change(done)));
}
