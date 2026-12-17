/**
 * What the person said to a session after an instant: the lines of
 * their own its log dates later, and the words of a start they asked
 * since.
 *
 * It reads a session as person-behind.ts does, by that file's own
 * readers, and lives apart from it so that what a later say of theirs
 * needs adds nothing to a file already long.
 */

import type { SessionRef } from "../../core/session/index.ts";
import type { PersonAsked, SaidBehind } from "../../mesh/started-own.ts";
import { zonedTimeOf } from "../../mesh/zoned-time.ts";
import { isRecord } from "../record.ts";
import { isPersonsOwnText, userTextOf } from "./driven.ts";
import { startWords } from "./first-prompt.ts";
import { noPersonHere } from "./no-person.ts";
import {
	askedOnce,
	type BehindReads,
	commandLine,
	handedIn,
	kept,
	nodeToAsk,
	ownLines,
} from "./person-behind.ts";

/**
 * When a log entry was written, in milliseconds, or nothing where its
 * date can't be read: pi has dated entries by a count of milliseconds
 * and by an ISO time, and a time with no zone is none, since two
 * machines would read it as different instants.
 */
export function writtenAt(entry: unknown): number | undefined {
	const dated = isRecord(entry) ? entry.timestamp : undefined;
	const at =
		typeof dated === "number" ? dated : Date.parse(zonedTimeOf(dated) ?? "");
	return Number.isFinite(at) ? at : undefined;
}

/**
 * The node's word of who asked `session`'s start: asked once, where a
 * node can be asked, and kept for the session's life in this process.
 * Nothing where none can be asked, or it says nobody it can name.
 */
async function startSaidOf(
	session: SessionRef,
	reads: BehindReads,
): Promise<PersonAsked | SaidBehind | undefined> {
	const state = kept(session);
	if (state.start === undefined) {
		const socket = nodeToAsk(reads.env ?? process.env);
		if (socket === undefined) return undefined;
		const ask = reads.ask ?? askedOnce;
		try {
			const said = await ask(socket);
			if ("who" in said) state.start = said.who;
		} catch {
			// A node that can't be asked says nothing of who asked.
		}
	}
	return state.start;
}

/**
 * The words a start after the instant `since` handed the session: by
 * pi's command line `args`, by each start the log `branch` kept
 * since, and the log's first line where it kept no start and that
 * line is dated since, which is the start's where a node says who
 * asked it.
 */
function startSaid(
	branch: readonly unknown[],
	args: readonly string[],
	since: number,
): string[] {
	const later = branch.filter((entry) => (writtenAt(entry) ?? 0) > since);
	const handed = [startWords(args), ...handedIn(later)].flatMap((start) => [
		...(start.first === undefined ? [] : [start.first]),
		...start.later,
	]);
	if (handedIn(branch).length > 0) return handed;
	const first = branch.find((entry) => {
		const text = userTextOf(entry);
		return text !== undefined && isPersonsOwnText(text);
	});
	const text = later.includes(first) ? userTextOf(first) : undefined;
	return text === undefined ? handed : [...handed, text];
}

/**
 * Whether what the person said to `session` after the instant
 * `since`, in milliseconds, is what `says` hears, given oldest first:
 * each line of their own in its log dated later, read as
 * `personSpokeIn` reads one, and before those the words of its
 * start where they asked it themselves, counted later by the node
 * that says so. A line whose date can't be read is not after
 * anything, and a start a cell said they were behind is that cell's
 * word, so neither is given.
 *
 * What they bid of a post on a change holds until they say otherwise
 * of that change, and a line typed to the session since is their
 * newer say where it speaks of it
 * (extensions/review-integration/posting.ts).
 */
export async function personSaidSince(
	session: SessionRef,
	reads: BehindReads,
	since: number,
	says: (lines: readonly string[]) => boolean,
): Promise<boolean> {
	const env = reads.env ?? process.env;
	if (env.SUBAGENT_RUN_ID || noPersonHere()) return false;
	const args = reads.args ?? commandLine();
	const lines = ownLines(reads.branch, args, nodeToAsk(env) !== undefined)
		.filter((line) => (writtenAt(line.entry) ?? 0) > since)
		.map((line) => line.text);
	if (lines.length > 0 && says(lines)) return true;
	// Asked whatever the log holds: a start they asked since may be
	// newer than every line of theirs in it.
	const start = await startSaidOf(session, reads);
	if (start === undefined || "cell" in start || !(start.at > since)) {
		return false;
	}
	return says([...startSaid(reads.branch, args, since), ...lines]);
}
