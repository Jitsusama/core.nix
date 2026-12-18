/**
 * The record a refused machine keeps of each ask it made of the
 * person's own machine for a review: a JSON line an ask, appended to
 * `<state>/review/asked-home.jsonl`, saying when, from which session,
 * of which pull at which head, which draft, and how the ask ended.
 *
 * On 18 December a review was asked eighteen times of a node that
 * refused each alike, and nothing on the asking machine said so: the
 * count was read from the node's journal on another machine. So each
 * ask is a line here, and the asks of one review are counted by its
 * page. `asked.ts` reads it too: a draft the node refused for a
 * reason is asked once at its next publish, however that ask ends.
 *
 * It holds no word of the draft, which is named by a digest, and is
 * kept from other accounts as the session's logs are (0600). It is no
 * proof of what was asked: any process of the account can append to
 * it. A line that can't be written is dropped, never failing the ask
 * it is of, and a record that can't be read says nothing ended.
 * Nothing prunes it.
 */

import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { stateDir } from "../../../../internal/paths.ts";
import { isRecord } from "../../../../internal/record.ts";

/** One ask of the person's own machine, and how it ended. */
export interface HomeAsk {
	/** The pull's page. */
	readonly page: string;
	/** The commit the review read, by its whole name. */
	readonly head: string;
	/** The draft, by its digest ({@link draftDigest}). */
	readonly draft: string;
	/** Which ask of its publish this was, from one. */
	readonly ask: number;
	/** Its exit code, or nothing where a signal ended it or none did. */
	readonly code: number | null;
	/** How it ended: `posted`, `stopped`, or why nothing was posted. */
	readonly ended: string;
}

/** The record of asks, as `asked.ts` writes and reads it. */
export interface AsksKept {
	/** Keep `ask` as one line. Never throws. */
	wrote(ask: HomeAsk): void;
	/** How each ask kept of the draft `draft` on `page` ended, oldest first. */
	ended(page: string, draft: string): readonly string[];
}

/** The digest a draft is kept by: SHA-256 of it as it crosses, in hex. */
export function draftDigest(written: string): string {
	return createHash("sha256").update(written).digest("hex");
}

/** Where the record is kept. */
function asksFile(): string {
	return join(stateDir("review"), "asked-home.jsonl");
}

/** The record's line `line` as what it says, or nothing where it is no line of it. */
function said(line: string): Record<string, unknown> | undefined {
	try {
		const parsed: unknown = JSON.parse(line);
		return isRecord(parsed) ? parsed : undefined;
	} catch {
		// A line cut short by a crash says nothing.
		return undefined;
	}
}

/**
 * The record at `file`, written as the session of id `session`, where
 * it has one, at the time `now` says.
 */
export function asksKept(
	file: string = asksFile(),
	session: string | undefined = process.env.PI_SESSION_ID,
	now: () => number = Date.now,
): AsksKept {
	return {
		wrote: (ask) => {
			try {
				mkdirSync(dirname(file), { recursive: true });
				appendFileSync(
					file,
					`${JSON.stringify({
						at: new Date(now()).toISOString(),
						...(session === undefined ? {} : { session }),
						...ask,
					})}\n`,
					{ mode: 0o600 },
				);
			} catch {
				// The ask was made whether or not its line is kept.
			}
		},
		ended: (page, draft) => {
			let lines: string[];
			try {
				lines = readFileSync(file, "utf8").split("\n");
			} catch {
				// No record yet, or none that reads: nothing is known to have ended.
				return [];
			}
			return lines.flatMap((line) => {
				const ask = line === "" ? undefined : said(line);
				return ask !== undefined &&
					ask.page === page &&
					ask.draft === draft &&
					typeof ask.ended === "string"
					? [ask.ended]
					: [];
			});
		},
	};
}
