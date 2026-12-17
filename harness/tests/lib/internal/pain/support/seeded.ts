/**
 * What the tests of a machine's own pains share: a pain as a session
 * keeps it, at a time counted back from one noon, and the lines of the
 * file kept in a folder. Beside it, the pain a program says of itself:
 * a machine's update whose first copy failed.
 */

import { readFileSync } from "node:fs";
import {
	type Pain,
	PROGRAM,
	PROGRAM_NAMED,
	painsFile,
} from "../../../../../lib/internal/pain/kept.ts";
import { signOf } from "../../../../../lib/internal/pain/met.ts";

export const HOUR = 60 * 60_000;
export const NOON = Date.parse("2026-12-16T12:00:00.000Z");

/** What the seeded pain's answers open with. */
export const BODY_WORDS = "⊘ This pull request body is";

/** The seeded pain's signature. */
export const BODY_SIGN = signOf("refused", "review_offer", BODY_WORDS);

/** The seeded pain, met `hoursAgo` before noon. */
export const pain = (hoursAgo: number, more: Partial<Pain> = {}): Pain => ({
	at: new Date(NOON - hoursAgo * HOUR).toISOString(),
	kind: "refused",
	tool: "review_offer",
	words: BODY_WORDS,
	sign: BODY_SIGN,
	session: "session-a",
	...more,
});

/** What the seeded program says each time its first copy fails. */
export const COPY_WORDS = "The first copy failed: a path";

/** What the seeded program's lines are kept under, where a tool's name is. */
export const COPY_PROGRAM = `${PROGRAM_NAMED}machine-update`;

/** The seeded program's pain's signature. */
export const COPY_SIGN = signOf("failed", COPY_PROGRAM, COPY_WORDS);

/** The pain a program `named` says of itself, `hoursAgo` before noon. */
export const saidBy = (named: string, hoursAgo: number): Pain =>
	pain(hoursAgo, {
		kind: "failed",
		tool: `${PROGRAM_NAMED}${named}`,
		words: COPY_WORDS,
		sign: signOf("failed", `${PROGRAM_NAMED}${named}`, COPY_WORDS),
		session: PROGRAM,
	});

/** The seeded program's pain, said `hoursAgo` before noon. */
export const copyFailed = (hoursAgo: number): Pain =>
	saidBy("machine-update", hoursAgo);

/** The pains file in `folder`, a pain a line; none where it isn't. */
export function painsIn(folder: string): Record<string, unknown>[] {
	let text = "";
	try {
		text = readFileSync(painsFile(folder), "utf8");
	} catch {
		// Nothing has been kept yet.
	}
	return text
		.split("\n")
		.filter((line) => line !== "")
		.map((line) => JSON.parse(line));
}
