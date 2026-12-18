/**
 * The rounds another machine holds on one change, asked of that
 * machine at the moment they are wanted.
 *
 * A council counts wherever in the realm it ran, and a machine's
 * rounds live in its own ledger, a file a change. Until now another
 * machine's ledger was seen here only through a folder something
 * outside the harness copied it into, and on 17 December nothing did:
 * a round written on one machine was unseen on another eight minutes
 * on, and the file crossed by hand. One realm holds one body of
 * information, so the machine that wants a change's rounds asks the
 * machines that may hold them, through its node, for the act a machine
 * declares: `mycelium act council-rounds --on MACHINE -- WORD`. That
 * machine's node runs the program the act names
 * (`scripts/pi-rounds-here.ts`), which prints the ledgers it holds for
 * the change, or nothing.
 *
 * An act takes one word, an https address. The word is the change's
 * own page, and where its head commit is known, that commit under it
 * (`PAGE/commits/COMMIT`), since a council is as often held on a range
 * before the change is put up as on the change itself, and a range's
 * ledger names no page. So the machine asked hands back the ledger of
 * the change the page names and each ledger of that repository with a
 * round that read the commit.
 *
 * Both ends are here so they hold one form: `heldHere` finds the
 * ledgers on the machine asked and `answered` writes them, and
 * `ledgersOf` reads the answer on the machine that asked, holding each
 * ledger to what was asked. What crosses toward the other machine is
 * the word and nothing else; what comes back is council ids, commit
 * ids, reviewers' names and findings, and no word the person typed.
 *
 * An answer is a claim of the machine that gave it, as a mirrored
 * ledger is: it is laid beside the mirrors and never into this
 * machine's own ledger, and a council entry carries no proof it ran.
 */

import { readdir, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { isRecord } from "../../../internal/record.ts";
import type { ChangeRef } from "../change.ts";

/** The act a machine declares for saying the rounds it holds on a change. */
export const ROUNDS_ACT = "council-rounds";

/** The most an answer may be, every ledger of it together. */
export const ANSWER_MOST_BYTES = 4 * 1024 * 1024;

/** The most ledgers one answer holds. */
const LEDGERS_MOST = 8;

/** A commit under a change's page, as the word names it. */
const COMMIT_UNDER = /\/commits\/([0-9a-f]{40})$/;

/** A change as its host labels it: its repository, then its number. */
const LABEL = /^([^#\s]+)#(\d+)$/;

/** A ledger as a machine holds it for one change: whose it is, and all of it. */
export interface HeldLedger {
	readonly change: ChangeRef;
	/** The ledger whole, as its file's JSON reads. */
	readonly ledger: unknown;
}

/** What a machine is asked: a change's page, and its head commit where known. */
interface Asked {
	readonly page: URL;
	readonly head?: string;
}

/** The word that asks for the change at `page`, whose head commit is `head`. */
export function wordFor(page: string, head?: string): string {
	return head === undefined || !/^[0-9a-f]{40}$/.test(head)
		? page
		: `${page.replace(/\/+$/, "")}/commits/${head}`;
}

/** What the act's program is asked: a change's page, and what it answers for. */
export interface ProgramAsked {
	readonly page: string;
	/** The repositories it may answer for ({@link answersFor}); none is any. */
	readonly of: readonly string[];
}

/**
 * What the words given to the act's program ask: its last word, an
 * https address, and before it any `--of REPOSITORY` words. Nothing
 * for any other words, which the program refuses.
 */
export function programAsked(
	words: readonly string[],
): ProgramAsked | undefined {
	const page = words.at(-1);
	const before = words.slice(0, -1);
	const shaped = before.every((word, at) =>
		at % 2 === 0 ? word === "--of" : word !== "",
	);
	if (
		page === undefined ||
		before.length % 2 === 1 ||
		!shaped ||
		askedBy(page) === undefined
	) {
		return undefined;
	}
	return { page, of: before.filter((_, at) => at % 2 === 1) };
}

/**
 * Whether a ledger of the repository `key` may be handed back by a
 * program held to `of`. Each is a repository's key as a ledger spells
 * it (`github:example/tools`), whole and in its exact case, or, where
 * it ends in `/` or `:`, a start of one (`github:example/`), so a
 * word never names more than it reads as naming. Held to none, it
 * answers for any.
 *
 * It is the ledger that is judged and never the word asked: a word's
 * path names a repository without its host, and a commit names none,
 * so a word under an address a machine answers for can name a ledger
 * of a repository it doesn't.
 */
function answersFor(of: readonly string[], key: string): boolean {
	return (
		of.length === 0 ||
		of.some((one) => (/[/:]$/.test(one) ? key.startsWith(one) : key === one))
	);
}

/** What `word` asks, or nothing where it is no https address. */
function askedBy(word: string): Asked | undefined {
	const head = COMMIT_UNDER.exec(word)?.[1];
	try {
		const page = new URL(word.replace(COMMIT_UNDER, ""));
		if (page.protocol !== "https:") return undefined;
		return head === undefined ? { page } : { page, head };
	} catch {
		// No address: nothing is asked.
		return undefined;
	}
}

/** A page's path as its parts, in small letters. */
function partsOf(page: URL): string[] {
	return page.pathname.toLowerCase().split("/").filter(Boolean);
}

/** The change's number, as the page's last part that is one. */
function numberAt(page: URL): string | undefined {
	return partsOf(page)
		.filter((part) => /^\d+$/.test(part))
		.at(-1);
}

/**
 * Whether `label`, a change as its host names it (`owner/name#12`), is
 * the change at `page`: the page's path holds the repository whole, in
 * any case, and its last part that is a number is the change's. No
 * host is in a label, so two hosts' changes of one name read as one:
 * what is kept by it errs toward one change, never toward two.
 */
function names(page: URL, label: string): boolean {
	const said = LABEL.exec(label.trim());
	if (said === null) return false;
	const number = numberAt(page);
	const path = `/${partsOf(page).join("/")}/`;
	const repo = (said[1] ?? "").toLowerCase();
	return number === said[2] && path.includes(`/${repo}/`);
}

/** The change a ledger says it is of, where it says one in full. */
function changeOf(ledger: unknown): ChangeRef | undefined {
	if (!isRecord(ledger) || !Array.isArray(ledger.runs)) return undefined;
	const { change } = ledger;
	if (!isRecord(change) || !isRecord(change.repo)) return undefined;
	const { provider, id, label } = change;
	const { key } = change.repo;
	if (
		typeof provider !== "string" ||
		typeof id !== "string" ||
		typeof label !== "string" ||
		typeof key !== "string"
	) {
		return undefined;
	}
	return { provider, repo: { key }, id, label };
}

/** Whether a round of `ledger` read the commit `head`. */
function readAt(ledger: unknown, head: string): boolean {
	const runs =
		isRecord(ledger) && Array.isArray(ledger.runs) ? ledger.runs : [];
	return runs.some(
		(run: unknown) =>
			isRecord(run) &&
			(run.witness === head ||
				(Array.isArray(run.witnesses) && run.witnesses.includes(head))),
	);
}

/**
 * The ledger `value` is where it answers `asked`: the page's change,
 * or a round at its head, of a repository `of` lets it answer for.
 */
function held(
	value: unknown,
	asked: Asked,
	of: readonly string[] = [],
): HeldLedger | undefined {
	const change = changeOf(value);
	if (change === undefined || !answersFor(of, change.repo.key)) {
		return undefined;
	}
	const answers =
		names(asked.page, change.label) ||
		(asked.head !== undefined && readAt(value, asked.head));
	return answers ? { change, ledger: value } : undefined;
}

/** What reading an answer gave: the ledgers that answer the word, and why any other didn't. */
export interface Answered {
	readonly ledgers: readonly HeldLedger[];
	readonly refused: readonly string[];
}

/**
 * The ledgers an answer holds, each held to what `word` asked: the
 * ledger of the change its page names, or one with a round that read
 * its commit. Any other is refused, since the machine was asked of
 * this change and what it hands back is laid as it names itself.
 */
export function ledgersOf(answer: string, word: string): Answered {
	const asked = askedBy(word);
	if (asked === undefined)
		return { ledgers: [], refused: ["no change was asked of"] };
	if (Buffer.byteLength(answer) > ANSWER_MOST_BYTES) {
		return {
			ledgers: [],
			refused: [`it is more than ${ANSWER_MOST_BYTES} bytes`],
		};
	}
	let parsed: unknown;
	try {
		parsed = JSON.parse(answer);
	} catch {
		// No JSON: said as that, since a parser's own words name an
		// offset in text the reader never sees.
		return { ledgers: [], refused: ["it is no JSON"] };
	}
	if (!Array.isArray(parsed) || parsed.length > LEDGERS_MOST) {
		return {
			ledgers: [],
			refused: [`it is no list of at most ${LEDGERS_MOST} ledgers`],
		};
	}
	const ledgers: HeldLedger[] = [];
	const refused: string[] = [];
	for (const one of parsed) {
		const read = held(one, asked);
		if (read !== undefined) ledgers.push(read);
		else {
			const of = changeOf(one)?.label;
			refused.push(
				of === undefined
					? "one of it is no ledger of a change"
					: `its ledger of ${of} is not of the change asked of`,
			);
		}
	}
	return { ledgers, refused };
}

/** The answer that hands `ledgers` back, or nothing where there are none. */
export function answered(ledgers: readonly HeldLedger[]): string {
	return ledgers.length === 0
		? ""
		: JSON.stringify(ledgers.map((one) => one.ledger));
}

/**
 * The ledgers the folder `runs` holds that answer `word`: that of the
 * change its page names and, where it names a commit, each with a
 * round that read it, each of a repository `of` lets it answer for
 * ({@link answersFor}), at most {@link LEDGERS_MOST} and
 * {@link ANSWER_MOST_BYTES} together. A ledger's file is named for its
 * change, a hosted one's ending in its number and a range's in its
 * two ends, so only files whose names end in the page's number or
 * hold the commit are opened, of the thousands a machine keeps; one
 * that won't open or is no ledger is passed over, as the store passes
 * over it. A range whose council read an earlier commit of the change
 * and not its head is so not found.
 */
export async function heldHere(
	runs: string,
	word: string,
	of: readonly string[] = [],
): Promise<HeldLedger[]> {
	const asked = askedBy(word);
	if (asked === undefined) return [];
	const number = numberAt(asked.page);
	const named = (file: string) =>
		file.endsWith(".json") &&
		((number !== undefined && file.endsWith(`_${number}.json`)) ||
			(asked.head !== undefined && file.includes(asked.head)));
	let files: string[];
	try {
		files = await readdir(runs);
	} catch {
		// No ledger folder, or one that won't list: this machine holds
		// no round to say.
		return [];
	}
	const found: HeldLedger[] = [];
	let bytes = 0;
	for (const file of files.filter(named).sort()) {
		if (found.length >= LEDGERS_MOST) break;
		const path = join(runs, file);
		try {
			const size = (await stat(path)).size;
			if (bytes + size > ANSWER_MOST_BYTES) continue;
			const read = held(JSON.parse(await readFile(path, "utf8")), asked, of);
			if (read === undefined) continue;
			found.push(read);
			bytes += size;
		} catch {
			// Gone, unreadable or torn since the listing: passed over.
		}
	}
	return found;
}
