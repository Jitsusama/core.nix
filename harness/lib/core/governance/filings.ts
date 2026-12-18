/**
 * The record of each learned rule filed or removed, and whether a
 * machine's rules are laid from another's.
 *
 * A rule rides every later session's prompt, so who filed it and on
 * which line of the person's is written down as it is done: a line an
 * act in one file beside the rules, the account's alone to read. It
 * holds the rule's sum and the time of their line, never the words
 * of either. Before it nothing said which session had filed a rule.
 *
 * Rules spread one way, from the machine that is their source to the
 * others, whole. A rule filed on a machine they are laid on never
 * reaches the source, and changes the file so that no newer text is
 * laid over it. Such a machine is told by what a lay leaves beside
 * the rules ({@link fedFromElsewhere}); the source holds neither.
 */

import { createHash } from "node:crypto";
import { appendFileSync, chmodSync, mkdirSync, readdirSync } from "node:fs";
import { basename, dirname } from "node:path";

/** One rule filed or removed. */
export interface Filing {
	/** When it was done, as an ISO time. */
	readonly at: string;
	readonly act: "filed" | "removed";
	/** The rule's id in the store. */
	readonly rule: string;
	/** The sha256 of the rule's words. */
	readonly sum: string;
	/** The session that did it. */
	readonly session: string;
	/** The hypha that session extended, where it extended one. */
	readonly hypha?: string;
	/**
	 * When the person typed the line it was done on, as an ISO time;
	 * left out where the log dates that line in no way that reads.
	 */
	readonly line?: string;
}

/** The sha256 of a rule's `words`, in hex. */
export function sumOf(words: string): string {
	return createHash("sha256").update(words, "utf8").digest("hex");
}

/** The record's mode: the account's alone. */
const OWN_ALONE = 0o600;

/** Add `filing` to the record at `path`, a line of its own. */
export function recordFiling(path: string, filing: Filing): void {
	mkdirSync(dirname(path), { recursive: true });
	appendFileSync(path, `${JSON.stringify(filing)}\n`, {
		encoding: "utf8",
		mode: OWN_ALONE,
	});
	// A file that stood before with a wider mode keeps it through an append.
	chmodSync(path, OWN_ALONE);
}

/** What a lay over an older text names the text it set aside, after the rules' own name. */
const SET_ASIDE = /^\.before-[0-9a-f]{8}$/;

/** What a signed lay names the words it took, after the rules' own name. */
const SIGNED = ".signed";

/**
 * Whether the rules at `path` are laid on this machine from another's:
 * their folder holds the words a lay took by their maker's signature,
 * or an older text a lay set aside. A machine whose one lay so far
 * went onto no file holds neither, and reads as the rules' source.
 */
export function fedFromElsewhere(path: string): boolean {
	const rules = basename(path);
	let names: string[];
	try {
		names = readdirSync(dirname(path));
	} catch {
		// No folder: nothing was ever laid here.
		return false;
	}
	return names.some((name) => {
		if (!name.startsWith(rules)) return false;
		const mark = name.slice(rules.length);
		return mark === SIGNED || SET_ASIDE.test(mark);
	});
}
