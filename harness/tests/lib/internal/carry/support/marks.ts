/**
 * The mark of a hypha's tree on a room, planted and read as a case
 * needs it: a file in the folder a tree's `src` lies in.
 */

import { mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { MARK } from "../../../../../lib/internal/carry/tree-mark.ts";

/** The mark another hypha's cut left. */
export const ANOTHERS = "qest-20261107-other1";

/** Writes `said` as the mark in `top`, making the folder where none stands. */
export function plantMark(top: string, said: string): void {
	mkdirSync(top, { recursive: true });
	writeFileSync(join(top, MARK), said);
}

/** Makes the mark in `top` a link to `led`, making the folder where none stands. */
export function linkMark(top: string, led: string): void {
	mkdirSync(top, { recursive: true });
	symlinkSync(led, join(top, MARK));
}

/** What the mark in `top` holds. */
export const markIn = (top: string): string =>
	readFileSync(join(top, MARK), "utf8");
