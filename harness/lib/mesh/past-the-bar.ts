/**
 * When a quest has spent past a bar with nothing of it on a machine
 * the person works at, and the one line said of it: to the sessions
 * on the quest as they next work, and to the quest's own web.
 *
 * Joel, 16 December: «every time i try we make tiny progress and then
 * burn tokens on not delivering anything». A session read what its
 * quest landed only in the answer to a landing, so a quest that spent
 * and landed nothing was never told what it had spent, and one whose
 * merges were on no machine of theirs carried on as if they were
 * delivered. The line is a reading and no more: it asks nothing and
 * holds nothing back, since what a cell does about its own row is the
 * cell's to decide.
 *
 * The bars double from {@link FIRST_BAR}, so a quest hears the line
 * once at each and not as every turn moves its spend. It is said only
 * of what is known: a quest whose merges are in a repository no
 * machine of theirs is built from, or one read where no node answers,
 * has merges nothing here can place, and is told nothing rather than
 * that none is live. What a quest merged is read from this machine's
 * own record of what it proposed, which no other machine's sessions
 * write to, and the line says so.
 *
 * What is kept is the bar a line was last said at and the line, a
 * file a quest, so every session on the quest on one machine hears
 * the same words once. A line stands until something the quest merged
 * is on a machine of theirs or its spend falls under the first bar,
 * and is then taken back; the bar it was said at is kept, so the next
 * line waits for a higher one.
 *
 * A quest's web is the group its work puts its sessions in,
 * `#quest/<id>` (scope.ts), which reaches every session on the quest
 * and on the quests under it, on any machine, and nobody wider. The
 * line goes there and nowhere else: never to the person, who reads
 * each quest's row where they already look, and never up to an
 * orchestrator, since a quest's row is its own cell's and its web's
 * to act on (FZ9MFJ's "A Web, Not a Funnel"). It is an fyi, so it
 * starts no turn, and it says who did not write it: a peer reads it
 * as a count the mesh read, not as its sender's judgement.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import type { PastBar } from "../internal/session/past-bar.ts";
import type { QuestSpent } from "../internal/session/quest-spent.ts";
import { writeWhole } from "../internal/write-whole.ts";
import { count } from "../ui/count.ts";
import { notOnSaid, type Undelivered } from "./looks/undelivered.ts";
import type { Message } from "./message.ts";
import { senderIdentity } from "./message.ts";
import type { Peer } from "./peer.ts";
import type { Transport } from "./transport.ts";

/** What every quest's group opens with (scope.ts). */
const QUEST_GROUP = "#quest/";

/** The dollars in seven days at which a line is first said. */
export const FIRST_BAR = 100;

/** The span a quest's spend and its merges are counted over. */
export const BAR_WINDOW_MS = 7 * 24 * 60 * 60_000;

/** The version of the file a quest's bar is kept in. */
const KEPT_VERSION = 1;

/** A quest's id, which names the file its bar is kept in. */
const QUEST_ID = /^[A-Z]+-\d{8}-[A-Z0-9]+$/;

/** What a quest spent in the window and what it merged and proposed. */
export interface BarRow {
	readonly quest: string;
	readonly spent: QuestSpent;
	/** What it merged in the window, held against the person's machines. */
	readonly undelivered: Undelivered;
	/** Changes it proposed that may be open; nothing where not known. */
	readonly open: number | undefined;
}

/** The bar a line was last said at, and the line where it stands. */
export interface BarKept {
	readonly bar: number;
	/** The line as it was said, or null once it was taken back. */
	readonly said: string | null;
	readonly at: number;
}

/** Where this machine keeps each quest's bar. */
export function barDir(): string {
	return stateDir("past-the-bar");
}

/**
 * The highest bar `spent` dollars is at or past: the first, or one
 * double another; nothing under the first, or for no amount.
 */
export function barAt(spent: number): number | undefined {
	if (!Number.isFinite(spent) || spent < FIRST_BAR) return undefined;
	return FIRST_BAR * 2 ** Math.floor(Math.log2(spent / FIRST_BAR));
}

/**
 * Whether anything `undelivered` looked at is on a machine: `none`
 * where each is on no machine whose build holds its repository, or
 * there is none; `some` where one is on a machine; `unknown` where
 * one is in a repository no machine holds and none is known to be on
 * one.
 */
export function liveOf(undelivered: Undelivered): "none" | "some" | "unknown" {
	const { notOn, unread, landed } = undelivered;
	const nowhere = notOn.filter((one) => one.nowhere).length;
	if (landed - unread - nowhere > 0) return "some";
	return unread > 0 ? "unknown" : "none";
}

const dollars = (amount: number) => `$${amount.toFixed(2)}`;

/**
 * The one line said of `row`, a quest known to have nothing of the
 * window on a machine: what it spent, and what it merged that is on
 * none or that it merged nothing, with what it has open.
 */
export function barSaid(row: BarRow): string {
	const { quest: hypha, spent, undelivered, open } = row;
	const all = dollars(spent.here + spent.said);
	const from =
		spent.said > 0
			? ` (${dollars(spent.said)} of it said from other machines)`
			: "";
	const merged =
		undelivered.landed === 0
			? "it merged nothing in them"
			: `nothing it merged in them is on a machine of the person's: ${notOnSaid(undelivered.notOn).join("; ")}`;
	const left =
		open !== undefined && open > 0
			? ` ${count(open, "change")} it proposed may be open.`
			: "";
	return `${hypha} has spent ${all} in seven days${from}, and by this machine's record ${merged}.${left}`;
}

/**
 * What is kept of `row` after what was `kept`, and whether its line
 * is new and so told to the quest's web: nothing where nothing
 * changes. A line is said at a bar higher than the one kept, or at
 * any bar once the last was taken back for less than a bar; it is
 * taken back once something is on a machine or the spend is under the
 * first bar; and what can't be placed changes nothing.
 */
export function barNext(
	kept: BarKept | undefined,
	row: BarRow,
	now: number,
): { readonly kept: BarKept; readonly tell: boolean } | undefined {
	const bar = barAt(row.spent.here + row.spent.said);
	const live = liveOf(row.undelivered);
	if (live === "unknown") return undefined;
	if (bar === undefined || live === "some") {
		if (kept === undefined || kept.said === null) return undefined;
		return { kept: { bar: kept.bar, said: null, at: now }, tell: false };
	}
	if (kept !== undefined && bar <= kept.bar) return undefined;
	return { kept: { bar, said: barSaid(row), at: now }, tell: true };
}

/** The file `quest`'s bar is kept in, or nothing for no quest's id. */
function keptFile(dir: string, quest: string): string | undefined {
	return QUEST_ID.test(quest) ? join(dir, `${quest}.json`) : undefined;
}

/**
 * What is kept of `quest`'s bar in `dir`: nothing where none is, or
 * where the file is torn or another version's.
 */
export function barKeptIn(dir: string, quest: string): BarKept | undefined {
	const file = keptFile(dir, quest);
	if (file === undefined) return undefined;
	let parsed: unknown;
	try {
		parsed = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		return undefined;
	}
	if (!isRecord(parsed) || parsed.v !== KEPT_VERSION) return undefined;
	const { bar, said, at } = parsed;
	if (typeof bar !== "number" || typeof at !== "number") return undefined;
	if (said !== null && typeof said !== "string") return undefined;
	return { bar, said, at };
}

/** Keep `kept` as `quest`'s bar in `dir`, whole. Whether it was written. */
export function keepBar(dir: string, quest: string, kept: BarKept): boolean {
	const file = keptFile(dir, quest);
	if (file === undefined) return false;
	try {
		writeWhole(file, `${JSON.stringify({ v: KEPT_VERSION, ...kept })}\n`);
		return true;
	} catch {
		return false;
	}
}

/**
 * Tell the web of `peer`'s own quest the line `past` carries, as an
 * fyi signed by `peer`: nothing where `past` is another session's, or
 * where the peer's work puts it in no quest's group. A session on no
 * quest has no web and tells nobody.
 */
export function tellQuestWeb(
	peer: Pick<Peer, "signature" | "session" | "scopes">,
	transport: Pick<Transport, "send">,
	past: PastBar,
): Message | undefined {
	if (past.session !== peer.session) return undefined;
	const group = peer.scopes.find((scope) => scope.startsWith(QUEST_GROUP));
	if (!group) return undefined;
	return transport.send({
		from: peer.signature,
		to: [group],
		intent: "fyi",
		text: `${past.said} Read by the mesh from the ledger and the node, not written by ${peer.signature}; it asks nothing.`,
		...senderIdentity(),
	});
}
