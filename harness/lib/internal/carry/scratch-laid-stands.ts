/**
 * Where a laying of several archives stands between two of them.
 *
 * A scratch that came in parts is laid a part at a time and each
 * part is taken away once it is laid (scratch-parts-laid.ts), so a
 * laying that is cut short, or asked again, can't begin again from
 * the first: it is taken up where it stood. What it needs for that
 * is what one archive hands the next (scratch-laid.ts): what was
 * laid and what stayed, each folder that stays, each folder a tag
 * marked, and the session's list as the first archive brought it.
 */

import { isRecord } from "../record.ts";
import type { Stayed } from "./scratch-goes.ts";

/** A folder a tag marked, and the bytes of it that were not laid. */
export interface Passed {
	readonly path: string;
	readonly bytes: number;
}

/** Where a laying stands once an archive is laid to its end. */
export interface Stands {
	/** How many archives were laid to their end. */
	readonly archives: number;
	/** How many files stand as they came, and their bytes. */
	readonly files: number;
	readonly bytes: number;
	/** What stayed, as it is said. */
	readonly stayed: readonly Stayed[];
	/** Each folder of the scratch that stays. */
	readonly stays: readonly string[];
	/** Each folder a tag marked, of which nothing more is laid. */
	readonly caches: readonly Passed[];
	/** The session's list as the first archive brought it, in base64. */
	readonly keep?: string;
}

/** Whether `value` is a count: a whole number from none up. */
const isCount = (value: unknown): value is number =>
	typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/** Whether `value` is a list whose every entry `is` one. */
function listOf<T>(
	value: unknown,
	is: (one: unknown) => one is T,
): value is readonly T[] {
	return Array.isArray(value) && value.every(is);
}

/** Whether `value` is something that stayed, as a laying says one. */
export function isStayed(value: unknown): value is Stayed {
	if (!isRecord(value)) return false;
	const { path, why, needed, bytes } = value;
	if (typeof path !== "string" || typeof why !== "string") return false;
	if (needed !== undefined && typeof needed !== "boolean") return false;
	return bytes === undefined || isCount(bytes);
}

const isPassed = (value: unknown): value is Passed =>
	isRecord(value) && typeof value.path === "string" && isCount(value.bytes);

const isPath = (value: unknown): value is string => typeof value === "string";

/** `value` as where a laying stands, or nothing where it is none. */
export function standsIn(value: unknown): Stands | undefined {
	if (!isRecord(value)) return undefined;
	const { archives, files, bytes, stayed, stays, caches, keep } = value;
	if (!(isCount(archives) && isCount(files) && isCount(bytes))) {
		return undefined;
	}
	if (!(listOf(stayed, isStayed) && listOf(stays, isPath))) return undefined;
	if (!listOf(caches, isPassed)) return undefined;
	if (keep !== undefined && typeof keep !== "string") return undefined;
	return {
		archives,
		files,
		bytes,
		stayed,
		stays,
		caches,
		...(keep === undefined ? {} : { keep }),
	};
}
