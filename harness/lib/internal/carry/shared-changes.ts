/**
 * What a machine keeps of the changes a quest's sessions proposed on
 * it, written beside the quest's record for the quest's other machines
 * to read.
 *
 * The record of what each quest proposed, and how each change stands,
 * is a machine's own state (`lib/mesh/looks/own-changes.ts`,
 * `own-landed.ts`), and a machine's state goes nowhere. So the machine
 * a person reads a quest on knew what its sessions on other machines
 * spent, since each says that on the mesh, and nothing of what they
 * merged: of 585 missions with spend in seven days, the first read at
 * home on 16 December could say what 45 had landed. Each machine now
 * writes what it keeps for a quest to
 * `attachments/changes-from-<machine>.json`, which rides the record as
 * a machine's notes and runs do (`shared-notes.ts`, `shared-runs.ts`):
 * each writes its own file and no other, and reads the others'.
 *
 * Read that way a file stays its writer's claim: what the machine its
 * name says kept, written by whoever could write there. It is data,
 * whole or not at all, and never an instruction. A row is a change's
 * address and how it last stood where that machine read it; a reader
 * keeps such rows apart from its own record (`changes-shared.ts`) and
 * asks the change's host again where a row says it was open.
 *
 * A file says less than its machine keeps in two ways, and says so
 * itself. One that holds its most rows says how many `more` it left
 * out. One whose machine saw its sessions call the proposing tool and
 * keeps no change of theirs says `unkept`. A reader counts neither as
 * the whole of what that machine's sessions proposed. A machine that
 * is gone wrote no file, or wrote its last before its sessions' last
 * change, and nothing here can tell.
 *
 * The file is written without the quest's lock: only this machine
 * writes it, each write is the whole of what the machine keeps, and
 * two of its sessions writing at once leave one of two files that both
 * say what was kept as each looked. It is written again only when a
 * row's standing changes, never for having been read again, so a
 * change read open every half minute doesn't send the file to every
 * machine each time; a row's time is when it was read as it stands.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import {
	ATTACHMENTS_FOLDER,
	SHARED_CHANGES_ATTACHMENT,
} from "../../core/internal/quest/record.ts";
import { namesChange, proposedKey } from "../../mesh/looks/own-changes.ts";
import type { Stands } from "../../mesh/looks/own-landed.ts";
import { standsSaid } from "../../mesh/looks/stands-kept.ts";
import { saidAfar } from "../../mesh/looks/written-by.ts";
import { sameHypha } from "../quest/creation/id.ts";
import { isRecord } from "../record.ts";
import {
	AHEAD_MOST_MS,
	isMissing,
	namesAFile,
	textNow,
	WRITTEN_AT,
	whyUnopened,
	writeIfUnchanged,
} from "./beside-record.ts";

/** The version of a file's shape. */
const FILE_VERSION = 1;

/**
 * The most rows a file holds: at some three hundred bytes a row, a
 * third of what an attachment may be. Past it the rows read longest
 * ago go, and the file says how many.
 */
export const SHARED_CHANGES_MOST = 1000;

/** The most machines' files that are read for one quest. */
export const SHARED_CHANGE_FILES_MOST = 32;

/** The longest a change's address may be in a row. */
const URL_MOST = 500;

/**
 * A change's address as a row may hold one: https, a host and plain
 * path segments, with no space, quote, query or fragment. A row is
 * said to an agent and asked of a host as it stands, so words after an
 * address, or a mark a query would read, are no address.
 */
const ADDRESS =
	/^https:\/\/[A-Za-z0-9.-]+(?::\d{1,5})?(?:\/[A-Za-z0-9._~@+-]+)+$/;

/** A number in an address longer than any host numbers a change by. */
const NUMBER_TOO_LONG = /\/\d{13,}(?:\/|$)/;

/** What a file begins and ends its name with, around its machine. */
const NAME = /^changes-from-(.+)\.json$/;

/** One change a machine keeps for a quest, and how it last read it to stand. */
export interface SharedChange {
	readonly url: string;
	readonly stands?: Stands;
}

/** What a machine keeps of a quest's changes, as its file holds it. */
export interface SharedChanges {
	readonly quest: string;
	readonly machine: string;
	/** When the file was written, as an ISO time. */
	readonly written: string;
	/** How many changes the machine keeps that the file leaves out. */
	readonly more: number;
	/** That its sessions called the proposing tool and it keeps no change of theirs. */
	readonly unkept: boolean;
	readonly changes: readonly SharedChange[];
}

/** What a quest's other machines wrote beside its record. */
export interface SharedChangesView {
	/** Each machine's file that could be read, by machine. */
	readonly from: readonly SharedChanges[];
	/** The files that couldn't be read as a machine's changes, and why. */
	readonly unread: readonly { readonly name: string; readonly why: string }[];
}

/** Where `machine` keeps its changes of the quest at `questDir`. */
export function sharedChangesPath(questDir: string, machine: string): string {
	return join(questDir, ATTACHMENTS_FOLDER, `changes-from-${machine}.json`);
}

/** Whether a file holds the whole of what its machine's sessions proposed. */
export function saysWhole(file: SharedChanges): boolean {
	return file.more === 0 && !file.unkept;
}

/**
 * Whether `url` is an address a row may hold, which a writer leaves
 * out and a reader refuses the file for: one rule for both, so no
 * machine writes a file its readers can't read.
 */
function mayBeSaid(url: string): boolean {
	return (
		url.length <= URL_MOST &&
		ADDRESS.test(url) &&
		!NUMBER_TOO_LONG.test(url) &&
		namesChange(proposedKey(url))
	);
}

/** A row as `value` says one, or nothing where it is no change. */
function changeIn(value: unknown, now: number): SharedChange | undefined {
	if (!isRecord(value) || typeof value.url !== "string") return undefined;
	const { url } = value;
	if (!mayBeSaid(url)) return undefined;
	const stands = standsSaid(value);
	// A standing read tomorrow would stand before every later read.
	return stands === undefined || stands.readAt > now + AHEAD_MOST_MS
		? { url }
		: { url, stands };
}

/** The object `text` holds as JSON, or nothing where it holds none. */
function objectIn(text: string): Record<string, unknown> | undefined {
	try {
		const value: unknown = JSON.parse(text);
		return isRecord(value) ? value : undefined;
	} catch {
		// Not JSON at all: nothing in it is read.
		return undefined;
	}
}

/** When a file says it was written, in milliseconds, or nothing where it says no time. */
function writtenAt(written: unknown): number | undefined {
	if (typeof written !== "string" || !WRITTEN_AT.test(written)) {
		return undefined;
	}
	const at = Date.parse(written);
	return Number.isNaN(at) ? undefined : at;
}

/**
 * What `text` holds for `quest` as `machine`'s, or why it holds
 * nothing, read at `now`: whole or not at all.
 */
export function sharedChangesIn(
	text: string,
	quest: string,
	machine: string,
	now: number,
): SharedChanges | string {
	const parsed = objectIn(text);
	if (parsed === undefined) return "it isn't a JSON object";
	const { written, more, changes } = parsed;
	const at = writtenAt(written);
	if (typeof parsed.quest !== "string" || !sameHypha(parsed.quest, quest)) {
		return "it names another hypha, or none";
	}
	if (parsed.machine !== machine) {
		return "it names another machine than its name does, or none";
	}
	if (at === undefined || typeof written !== "string") {
		return "it doesn't say when";
	}
	if (at > now + AHEAD_MOST_MS) return "it says a time yet to come";
	if (typeof more !== "number" || !Number.isInteger(more) || more < 0) {
		return "it doesn't say how many changes it leaves out";
	}
	if (!Array.isArray(changes)) return "it holds no list of changes";
	if (changes.length > SHARED_CHANGES_MOST) {
		return `it holds ${changes.length} rows, past the ${SHARED_CHANGES_MOST} a file may`;
	}
	const rows: SharedChange[] = [];
	for (const value of changes) {
		const row = changeIn(value, now);
		if (row === undefined) return "one of its rows isn't a change";
		rows.push(row);
	}
	return {
		quest,
		machine,
		written,
		more,
		unkept: parsed.unkept === true,
		changes: rows,
	};
}

/** When a row was last read, for which go first past the most; never, as the earliest. */
function readAt(change: SharedChange): number {
	return change.stands?.readAt ?? Number.NEGATIVE_INFINITY;
}

/** A row as it is compared: its address and how it stands, not when that was read. */
function compared(change: SharedChange): string {
	const { readAt: _when, ...stands } = change.stands ?? { readAt: 0 };
	const said = Object.entries(stands).sort(([a], [b]) => a.localeCompare(b));
	return JSON.stringify([proposedKey(change.url), said]);
}

/** Whether two files say the same of what their machine keeps. */
function saysAlike(
	one: Pick<SharedChanges, "more" | "unkept" | "changes">,
	other: Pick<SharedChanges, "more" | "unkept" | "changes">,
): boolean {
	const rows = (of: readonly SharedChange[]) => of.map(compared).sort().join();
	return (
		one.more === other.more &&
		one.unkept === other.unkept &&
		rows(one.changes) === rows(other.changes)
	);
}

/** A file's text. */
function textOf(file: SharedChanges): string {
	return `${JSON.stringify(
		{
			v: FILE_VERSION,
			quest: file.quest,
			machine: file.machine,
			written: file.written,
			more: file.more,
			...(file.unkept ? { unkept: true } : {}),
			changes: file.changes.map((one) => ({ url: one.url, ...one.stands })),
		},
		null,
		"\t",
	)}\n`;
}

/** What a machine went to keep beside a quest's record. */
export interface KeptHere {
	readonly questDir: string;
	readonly quest: string;
	readonly machine: string;
	/** Every change the machine keeps for the quest. */
	readonly changes: readonly SharedChange[];
	/**
	 * Whether its sessions called the proposing tool and it keeps none
	 * of theirs; left out by a writer that can't tell, which leaves a
	 * file that keeps no change saying what it said.
	 */
	readonly unkept?: boolean;
	/**
	 * That the quest's sessions ran on the machine, so a file with no
	 * change is its word that they proposed none; without it a machine
	 * that keeps nothing writes no file.
	 */
	readonly ran: boolean;
	readonly now: number;
}

/**
 * Keep what this machine holds of a quest's changes beside the quest's
 * record, answering whether it wrote: not where the file already says
 * it, nor where the machine keeps nothing and its sessions never ran
 * on the quest, nor where the machine's name makes no file's name. A
 * change whose address no row may hold is left out and counted among
 * those the file says it leaves out. A write through a linked folder,
 * or one the record refuses, throws.
 */
export function keepSharedChanges(kept: KeptHere): boolean {
	const path = sharedChangesPath(kept.questDir, kept.machine);
	if (
		!namesAFile(kept.machine) ||
		!SHARED_CHANGES_ATTACHMENT.test(
			`${ATTACHMENTS_FOLDER}/changes-from-${kept.machine}.json`,
		)
	) {
		return false;
	}
	const seen = textNow(path, "over");
	const read =
		seen === undefined
			? undefined
			: sharedChangesIn(seen, kept.quest, kept.machine, kept.now);
	const before = typeof read === "string" ? undefined : read;
	const newest = kept.changes
		// Said as a reader takes it, so the file reads back as written.
		.map(({ url, stands }) => ({
			url: url.trim(),
			...(stands === undefined ? {} : { stands: saidAfar(stands) }),
		}))
		.filter((one) => mayBeSaid(one.url))
		.sort((a, b) => readAt(b) - readAt(a));
	const changes = newest.slice(0, SHARED_CHANGES_MOST);
	const unkept =
		kept.changes.length === 0 && (kept.unkept ?? before?.unkept ?? false);
	const next = {
		more: kept.changes.length - changes.length,
		unkept,
		changes,
	};
	if (before ? saysAlike(before, next) : !kept.ran && changes.length === 0) {
		return false;
	}
	return writeIfUnchanged(
		path,
		seen,
		textOf({
			quest: kept.quest,
			machine: kept.machine,
			written: new Date(kept.now).toISOString(),
			...next,
		}),
	);
}

/**
 * What the other machines of the quest at `questDir` wrote beside its
 * record, read at `now`: every machine's file but `machine`'s own,
 * {@link SHARED_CHANGE_FILES_MOST} at the most, by name. A file that
 * is a link, a pipe, past what an attachment may be, no such record or
 * past the most files is named unread with why, and nothing of it is
 * read.
 */
export function sharedChangesFrom(
	questDir: string,
	quest: string,
	machine: string,
	now: number,
): SharedChangesView {
	let names: string[];
	try {
		names = readdirSync(join(questDir, ATTACHMENTS_FOLDER));
	} catch (error) {
		return isMissing(error)
			? { from: [], unread: [] }
			: {
					from: [],
					unread: [{ name: ATTACHMENTS_FOLDER, why: whyUnopened(error) }],
				};
	}
	const from: SharedChanges[] = [];
	const unread: { name: string; why: string }[] = [];
	const files = names
		.filter(
			(name) =>
				SHARED_CHANGES_ATTACHMENT.test(`${ATTACHMENTS_FOLDER}/${name}`) &&
				NAME.exec(name)?.[1] !== machine,
		)
		.sort();
	for (const name of files.slice(SHARED_CHANGE_FILES_MOST)) {
		unread.push({
			name,
			why: `it is past the ${SHARED_CHANGE_FILES_MOST} files read for a hypha`,
		});
	}
	for (const name of files.slice(0, SHARED_CHANGE_FILES_MOST)) {
		const writer = NAME.exec(name)?.[1];
		if (writer === undefined || !namesAFile(writer)) {
			unread.push({ name, why: "its name holds no machine's name" });
			continue;
		}
		const text = textNow(join(questDir, ATTACHMENTS_FOLDER, name), "over");
		if (text === undefined) {
			unread.push({ name, why: "it isn't a file that can be read" });
			continue;
		}
		const read = sharedChangesIn(text, quest, writer, now);
		if (typeof read === "string") unread.push({ name, why: read });
		else from.push(read);
	}
	return { from, unread };
}
