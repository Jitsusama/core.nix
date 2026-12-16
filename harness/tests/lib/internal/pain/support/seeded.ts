/**
 * What the tests of a machine's own pains share: a pain as a session
 * keeps it, at a time counted back from one noon, and the lines of the
 * file kept in a folder.
 */

import { readFileSync } from "node:fs";
import { type Pain, painsFile } from "../../../../../lib/internal/pain/kept.ts";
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
