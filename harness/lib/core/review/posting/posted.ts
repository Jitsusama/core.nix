/**
 * One record of what sessions posted in the person's name: each review
 * and each remark that landed on a change, when, from which session,
 * on whose change, with what verdict where it is a review, and on what
 * it went.
 *
 * A post once waited on the person's word each time, and that word
 * was what told them of it. Now a session they are behind posts
 * without it (extensions/review-integration/posting.ts), so what went
 * is written here instead, for them to read after:
 * `<state>/review/posted.jsonl`, a JSON line a post, appended. Nothing
 * is told as it is written: no notice and no row, since a post they
 * asked for is no news to ring them with. The verdict and the author
 * are kept so that what reads the record can tell an approval of
 * another's change from a comment.
 *
 * It holds no word of what was posted, which the change's own page
 * shows, and is kept from other accounts as the session's logs are
 * (0600). It is no proof of who posted: any process of the account
 * can append to it. A line that can't be written is dropped, never
 * failing a post that has landed. Nothing prunes it.
 *
 * It is read once, by the posting gate ({@link pressPostedBy}): a
 * press of the person's is their word for one review from one
 * session, and what a publish left of it is kept in that session's
 * log alone, so only this record tells a second session on the
 * machine that the press has posted already.
 */

import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { stateDir } from "../../../internal/paths.ts";
import { isRecord } from "../../../internal/record.ts";
import { sessionAddress } from "../../../mesh/address.ts";
import type { BiddenOn } from "./bidden.ts";

/** What a post went on, as the record says it. */
export type PostedOn =
	/** The change is the person's own. */
	| { readonly by: "own" }
	/** Its author is on their list, or nothing was kept of what let it go. */
	| { readonly by: "list" }
	/** A line of theirs in the session's log. */
	| { readonly by: "line" }
	/** Their arrangement with the change's author, kept by their node. */
	| BiddenOn
	/** Their ask of the session's start, as a node says it. */
	| {
			readonly by: "start";
			readonly from: string;
			readonly cell?: string;
			/** Which of their own programs asked, where a node proved one. */
			readonly surface?: string;
			/** The word was read from the session's log, which kept it. */
			readonly kept?: true;
	  };

/** One post that landed. */
export interface Posted {
	/** The change it landed on, by its label. */
	readonly change: string;
	/** The change's page, where its host gives one. */
	readonly url?: string;
	/** A review, or a remark outside one: a comment, a reply, a reaction. */
	readonly what: "review" | "remark";
	/** How many sends of it landed. */
	readonly landed: number;
	/** What it went on. */
	readonly on: PostedOn;
	/** Who wrote the change, as its host names them, where it was read. */
	readonly author?: string;
	/** The verdict a review was sent under, where its host takes one. */
	readonly verdict?: string;
}

/** Where the record is kept. */
export function postedFile(): string {
	return join(stateDir("review"), "posted.jsonl");
}

/**
 * The folder this machine keeps what it wrote for other machines in,
 * and nothing else. It is a folder of its own because a node lets an
 * act it runs in a fence write whole folders only: let write
 * review's state, an act fed by another machine could write the
 * councils' ledgers and the record above, which a posting gate
 * trusts. Let write this folder, it can write only its own record.
 */
function forMachinesDir(): string {
	return join(stateDir("review"), "for-machines");
}

/**
 * Where this machine keeps the reviews it posted for a machine the
 * change's host refuses (home/at-home.ts writes and reads it): a
 * record of its own, since no session of this machine posted them.
 */
export function postedForMachinesFile(): string {
	return join(forMachinesDir(), "posted.jsonl");
}

/**
 * Where this machine keeps what it wrote to a host for a machine the
 * host refuses, other than a review: a pull's branch brought up and a
 * push to one (home/update.ts, home/push-at-home.ts), every pass and
 * every refusal a line, beside the reviews posted for one.
 */
export function writtenForMachinesFile(): string {
	return join(forMachinesDir(), "written.jsonl");
}

/**
 * The writer of one line of the record at `file`, which makes the
 * record's folder where it is absent.
 *
 * @throws Where the line can't be written, so its act says so.
 */
export function recordedIn(
	file: string,
): (line: Record<string, unknown>) => void {
	return (line) => {
		mkdirSync(dirname(file), { recursive: true });
		appendFileSync(file, `${JSON.stringify(line)}\n`, { mode: 0o600 });
	};
}

/**
 * Write down that the session of id `id` posted `post`, where
 * anything of it landed. Never throws.
 */
export function keepPosted(
	id: string,
	post: Posted,
	now: number = Date.now(),
): void {
	if (post.landed <= 0) return;
	try {
		const file = postedFile();
		mkdirSync(stateDir("review"), { recursive: true });
		appendFileSync(
			file,
			`${JSON.stringify({
				at: new Date(now).toISOString(),
				session: id,
				address: sessionAddress(id),
				...post,
			})}\n`,
			{ mode: 0o600 },
		);
	} catch {
		// The post has landed, and its change's page shows it.
	}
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
 * Whether this machine's record says a session other than the one of
 * id `id` posted a review of the change spelled `change`, its page or
 * else its label, by the person's press made at `pressed`. A record
 * that can't be read says no such post, as one never written does:
 * the press then goes by what the session's own log keeps. It reads
 * this machine's record alone, so a session on another machine that
 * showed the same review is not held by it.
 */
export function pressPostedBy(
	change: string,
	pressed: number,
	id: string,
): boolean {
	let lines: string[];
	try {
		lines = readFileSync(postedFile(), "utf8").split("\n");
	} catch {
		// No record yet: nothing was posted from this machine.
		return false;
	}
	return lines.some((line) => {
		const post = line === "" ? undefined : said(line);
		if (post === undefined || post.what !== "review") return false;
		if (post.session === id || !isRecord(post.on)) return false;
		return (
			(post.url || post.change) === change &&
			post.on.by === "bidding" &&
			typeof post.on.at === "string" &&
			Date.parse(post.on.at) === pressed
		);
	});
}
