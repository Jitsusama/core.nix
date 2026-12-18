/**
 * What a cell that ends unfinished leaves to the cells of its mission:
 * its remains.
 *
 * A cell's end is autolysis, what it held returning to its work (core's
 * glossary). Until 16 December 2026 a cell that had not finished ended
 * on a lead's order or by a hand and what it held went nowhere: four
 * cells closed that week with something the person had asked for
 * undelivered, each judging itself alone. So a cell that ends itself
 * first puts what it holds, as one question, to the cells live on its
 * mission, and ends once one of them answers: the web takes it up, or
 * says the cell should carry on. Here are the words of that question,
 * what the cell keeps of having put it, who took it up, and the line
 * its end is kept as.
 *
 * The person has their say first where the record says the work was
 * theirs and nothing is known to have reached them (Joel, 14 December:
 * «i just don't like undelivered things being closed without me having
 * a say»). A record that names nobody is read as theirs only where no
 * cell is live on the mission to answer for it: a cell another cell
 * started keeps no asker in its record yet, and a row for every such
 * end would be noise where its web can judge. A row the cell laid
 * while its record named nobody is its own to take back once the
 * record names a cell, by an `asker` line or the cell its work split
 * from: the work was then never the person's, and the row would hold
 * a session on a say they owe nobody (17 December, a cell another
 * cell had sprouted, held by a row for work the person never asked
 * for). So the row's mark keeps who the record named as it was laid.
 *
 * The question's words are the cell's own beside counts of its record;
 * nothing a stranger wrote goes in.
 *
 * Nothing here is taken on the cell's own word alone. The person's say
 * is read from what the session was told when their row settled, never
 * from the row being gone, which a session's own hand also brings. An
 * answer counts only from a cell the remains were put to. What was
 * kept of an end the cell walked away from goes stale in a day.
 */

import { readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { automatedHeader, automatedReasonOf } from "../internal/automated.ts";
import { isRecord } from "../internal/record.ts";
import { writeWhole } from "../internal/write-whole.ts";
import { isAddress } from "./address.ts";
import { asksNamed, type PersonAsk } from "./asks-ended.ts";
import { saidGroups } from "./group.ts";
import type { Message } from "./message.ts";
import type { OpenOnQuest } from "./open-on-quest.ts";
import { flowFile } from "./own-flow.ts";
import type { OwnReading } from "./own-reading.ts";

/** The most cells of its web a cell's remains are put to. */
export const MOST_PUT_TO = 3;

/** How long remains wait on an answer before they are read as untaken. */
export const UNTAKEN_AFTER_MS = 2 * 60 * 60_000;

/**
 * How long what a cell kept of putting its remains stands for an end:
 * a cell that put them and then worked on a day holds other remains,
 * and an answer to the old ones says nothing of those.
 */
export const REMAINS_GOOD_MS = 24 * 60 * 60_000;

/** How long after its end's line a session's carrying on is of that end. */
export const ENDED_LATELY_MS = 30 * 60_000;

/** How many of its own lines a cell's remains carry, and how long each. */
const MOST_OWN_LINES = 5;
const MOST_LINE_CHARS = 300;

/** How remains open, which a reader tells them by. */
const REMAINS_OPEN = "REMAINS OF A CELL ENDING UNFINISHED. ";

/** What a cell holds as it ends unfinished. */
export interface Remains {
	/** The address it signs with. */
	readonly cell: string;
	/** Its quest, where it is on one. */
	readonly quest?: string;
	/** What its quest's record holds open, by kind, where it is on one. */
	readonly open?: Pick<
		OpenOnQuest,
		"planUnchecked" | "liveChildren" | "changes" | "waiting" | "undelivered"
	>;
	/** What it learnt that no record says, in its own words. */
	readonly learnt: readonly string[];
	/** What it leaves undone and where each stands, in its own words. */
	readonly undone: readonly string[];
	/**
	 * What it asks the person as it ends, which only it could take an
	 * answer to and which leaves their list with it (asks-ended.ts).
	 */
	readonly asks?: readonly PersonAsk[];
}

/**
 * What a cell's remains say of what it asks the person, or nothing
 * where it asks nothing: the asks leave the person's list as it ends,
 * so a cell that takes its work up is told what to ask again.
 */
function asksSaid(asks: readonly PersonAsk[] | undefined): string | false {
	if (asks === undefined || asks.length === 0) return false;
	const things = asks.length === 1 ? "1 thing" : `${asks.length} things`;
	return `It asks the person ${things} that only it could take an answer to, gone from their list as it ends: ${asksNamed(asks)}. A cell that takes its work up asks again what still needs their word.`;
}

/**
 * A count and its noun, as «1 open change» or «3 open changes»; one
 * that could not be read is said as not known, never as none.
 */
const counted = (count: number | undefined, one: string, many: string) =>
	count === undefined
		? `${many} not known`
		: `${count} ${count === 1 ? one : many}`;

/** A cell's own lines as they are carried: on one line each, cut to their bound. */
export function ownLines(lines: readonly string[] | undefined): string[] {
	return (lines ?? [])
		.map((line) => line.replace(/\s+/gu, " ").trim())
		.filter((line) => line !== "")
		.slice(0, MOST_OWN_LINES)
		.map((line) =>
			line.length > MOST_LINE_CHARS
				? `${line.slice(0, MOST_LINE_CHARS - 1)}…`
				: line,
		);
}

/** The cell's own words, each kind under its name, or that it left none. */
function ownWords(remains: Remains): string {
	const learnt = ownLines(remains.learnt);
	const undone = ownLines(remains.undone);
	if (learnt.length === 0 && undone.length === 0) {
		return "It left no words of its own.";
	}
	return [
		learnt.length > 0 && `What it learnt: ${learnt.join(" | ")}`,
		undone.length > 0 && `What it leaves undone: ${undone.join(" | ")}`,
	]
		.filter((one) => one !== false)
		.join(" ");
}

/**
 * A cell's remains as the one question it puts to its web: who ends,
 * on which quest, what its record holds open, its own words, and what
 * an answer means.
 */
export function remainsSaid(remains: Remains): string {
	const open = remains.open;
	// Said only where the realm's builds were read: unread, nothing is
	// known of it, and a count of none would say it was all delivered.
	const unreached =
		open?.undelivered === undefined
			? ""
			: `, with ${counted(open.undelivered, "change merged and on no machine of the person's", "changes merged and on no machine of the person's")}`;
	const record =
		remains.quest === undefined
			? "It is on no hypha, so no record holds anything of it."
			: `Its hypha ${remains.quest} holds open ${counted(open?.planUnchecked, "unchecked plan item", "unchecked plan items")}, ${counted(open?.liveChildren, "live hypha under it", "live hyphae under it")}, ${counted(open?.changes, "open change", "open changes")} and ${counted(open?.waiting, "row waiting on the person", "rows waiting on the person")}${unreached}; the hypha is left open, not sealed.`;
	return [
		`${REMAINS_OPEN}${remains.cell} means to end itself with its work unfinished: nothing flows to it and nothing holds it.`,
		record,
		ownWords(remains),
		asksSaid(remains.asks),
		"ONE ANSWER: say what of this you take up, or that it should carry on and with what. It ends once one cell answers; with no answer in two hours it puts this to the network as a need.",
	]
		.filter((part) => part !== false)
		.join(" ");
}

/** Whether `text` opens as a cell's remains do. */
export function isRemainsSaid(text: string): boolean {
	return text.startsWith(REMAINS_OPEN);
}

/**
 * Whether the person has their say before the session `reading`
 * counts ends unfinished, with `web` cells live on its mission: where
 * its record names the person and not every landing it holds is known
 * as reached, and where it names nobody and no cell is live to answer
 * for it. Never for a cell's ask, nor for a session on no quest, whose
 * record holds nothing of the person's. `whose` is whose the work is
 * as the one judge reads it (whose-work.ts), where the caller asked:
 * left out, the record's own line stands for it.
 */
export function hisSayFirst(
	reading: OwnReading,
	web: number,
	whose: "person" | "cell" | "nobody" = reading.asker.by === "no-quest"
		? "cell"
		: reading.asker.by,
): boolean {
	// No record says yet which landing reached a machine of theirs
	// (own-record.ts counts every one as unknown), so until one does the
	// person's ask always has their say first.
	const { reached, mergedOnly, unknown } = reading.landed;
	const all = reached + mergedOnly + unknown;
	const delivered = all > 0 && reached === all;
	if (delivered || whose === "cell" || reading.asker.by === "no-quest") {
		return false;
	}
	return reading.asker.by !== "nobody" || web === 0;
}

/** What a cell keeps of having put its remains. */
export interface RemainsKept {
	/** The id of the question they went as. */
	readonly id: string;
	/** The cells they were put to, by address. */
	readonly to: readonly string[];
	/** When, as a UTC ISO time. */
	readonly at: string;
	/** Whether its web was asked, or the network as a need. */
	readonly by: "web" | "need";
	/** The remains as they were put, which a later need says again. */
	readonly said: string;
}

/** Whether what was `kept` still stands for an end at `now`. */
export function remainsStand(kept: RemainsKept, now: number): boolean {
	const age = now - Date.parse(kept.at);
	return age >= 0 && age < REMAINS_GOOD_MS;
}

/** A session's id as a file is named by it: nothing a path is read from. */
const SESSION = /^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/u;

/** The file of `dir` a session's remains are kept in, or none for no plain id. */
function remainsFile(dir: string, session: string): string | undefined {
	return SESSION.test(session)
		? join(dir, "remains", `${session}.json`)
		: undefined;
}

/**
 * Keep that `session` put its remains, in `dir`, written whole.
 * Whether it was kept.
 */
export function keepRemains(
	dir: string,
	session: string,
	kept: RemainsKept,
): boolean {
	const file = remainsFile(dir, session);
	if (file === undefined) return false;
	try {
		writeWhole(file, `${JSON.stringify(kept)}\n`);
		return true;
	} catch {
		// A folder that can't be written keeps nothing, and the caller
		// puts no remains it could not find again.
		return false;
	}
}

/**
 * What `session` kept of having put its remains, or nothing where it
 * kept none or the file holds what such a record never does.
 */
export function remainsKept(
	dir: string,
	session: string,
): RemainsKept | undefined {
	const file = remainsFile(dir, session);
	if (file === undefined) return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// None kept, or a torn file: nothing was put that can be found.
		return undefined;
	}
	if (!isRecord(kept)) return undefined;
	const { id, to, at, by, said } = kept;
	// One with no id was written only to learn the folder keeps.
	if (typeof id !== "string" || id === "") return undefined;
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	if (by !== "web" && by !== "need") return undefined;
	if (!Array.isArray(to)) return undefined;
	return {
		id,
		to: to.filter(
			(address): address is string =>
				typeof address === "string" && isAddress(address),
		),
		at,
		by,
		said: typeof said === "string" ? said : "",
	};
}

/** Why a session is told its remains went unanswered, as the header says it. */
export const UNANSWERED_REASON =
	"its remains had no answer. Nobody wrote it and it orders nothing";

/** A time as the hour and minute of its UTC day, as «08:00Z». */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/**
 * What a session is told once the remains it `kept` putting to its web
 * have gone two hours unanswered: nothing else would start the turn in
 * which it puts them to the network, since a session at rest takes
 * none.
 */
export function unansweredSaid(kept: RemainsKept): string {
	return [
		automatedHeader(UNANSWERED_REASON),
		`The remains this session put to ${saidGroups(kept.to)} at ${clock(kept.at)} as [${kept.id.slice(-8)}] have had no answer in two hours.`,
		"What it does on reading this is its own. mesh_end on its own address now puts them to the network as a need and ends this session; with carryOn it carries on instead. Answer from what this session holds; run no search.",
	].join("\n");
}

/** Whether `text` opens as that telling does. */
export function isUnansweredSaid(text: string): boolean {
	return automatedReasonOf(text) === UNANSWERED_REASON;
}

/** One such telling, as the machine's fallow record keeps it. */
export interface UnansweredLine {
	readonly kind: "unanswered";
	readonly session: string;
	readonly cell: string;
	readonly at: string;
	/** The id of the question its remains went as. */
	readonly remains: string;
}

/** What a session keeps a time of, beside its remains. */
type Mark = "row" | "said";

/**
 * Keep the time `at` as `session`'s `mark`, with a `word` on the
 * line under it where one is given. Whether it was kept.
 */
function keepMark(
	dir: string,
	session: string,
	mark: Mark,
	at: string,
	word?: string,
): boolean {
	const file = remainsFile(dir, session);
	if (file === undefined) return false;
	try {
		const under = word === undefined ? "" : `${word}\n`;
		writeWhole(`${file}.${mark}`, `${at}\n${under}`);
		return true;
	} catch {
		// Unkept, what the mark stands for is taken as not having been.
		return false;
	}
}

/**
 * The lines kept as `session`'s `mark`, the time first: none where no
 * mark is kept or its first line is no time.
 */
function markLines(dir: string, session: string, mark: Mark): string[] {
	const file = remainsFile(dir, session);
	if (file === undefined) return [];
	try {
		const lines = readFileSync(`${file}.${mark}`, "utf8").trim().split("\n");
		return Number.isNaN(Date.parse(lines[0] ?? "")) ? [] : lines;
	} catch {
		// None kept.
		return [];
	}
}

/** The time kept as `session`'s `mark`, or nothing where none is. */
function markOf(dir: string, session: string, mark: Mark): string | undefined {
	return markLines(dir, session, mark)[0];
}

/** Who a record can name as asker when a row is laid for the person's say. */
const NAMED_AT_ROW: readonly string[] = ["person", "nobody", "cell"];

/**
 * Keep that `session` laid the row for the person's say `at`, a UTC
 * ISO time, so a row they settled is told from one never laid, and
 * who its record `named` as asker then, so a row laid for a record
 * that named the person is never taken for one that named nobody.
 * Whether it was kept: unkept, the row is laid again at the next
 * call, under the same name, so the person still reads one.
 */
export function keepRowLaid(
	dir: string,
	session: string,
	at: string,
	named: OwnReading["asker"]["by"],
): boolean {
	return keepMark(dir, session, "row", at, named);
}

/** When `session` laid the row for the person's say, or nothing where it laid none. */
export function rowLaid(dir: string, session: string): string | undefined {
	return markOf(dir, session, "row");
}

/**
 * Who the record named as asker when `session` laid the row for the
 * person's say: nothing where it laid none, or where its mark says
 * no such word, as one kept before 17 December 2026 does.
 */
export function rowLaidOn(dir: string, session: string): string | undefined {
	const named = markLines(dir, session, "row")[1];
	return named !== undefined && NAMED_AT_ROW.includes(named)
		? named
		: undefined;
}

/**
 * Forget that `session` laid the row for the person's say, and
 * nothing else it keeps: for a row it took back because its record
 * came to name a cell as who asked for its work, so no later call
 * reads a row as laid that was never the person's to settle.
 */
export function dropRowLaid(dir: string, session: string): void {
	const file = remainsFile(dir, session);
	if (file !== undefined) rmSync(`${file}.row`, { force: true });
}

/** That a session was told the person has their say before it ends. */
export interface ToldTheirs {
	/** When it was told, as a UTC ISO time. */
	readonly at: string;
	/** Who its hypha's record named as asker then. */
	readonly named: "person" | "nobody" | "cell";
	/** The hypha it was on. */
	readonly quest: string;
	/** Whether the hypha's title or summary then named a session it serves. */
	readonly serves: boolean;
	/** Whether it has said since that it carries on. */
	readonly carried: boolean;
	/**
	 * What held work a cell asked for as theirs: a `line` they typed
	 * that has no finished reply, or a `start` its node names no cell
	 * for. Nothing where the record named the person or nobody.
	 */
	readonly held?: "line" | "start";
}

/**
 * Keep that `session` was `told` the person has their say first, so a
 * line it writes into its own record since frees nothing alone
 * (whose-work.ts). Whether it was kept: unkept, a later call reads the
 * record as it then stands.
 */
export function keepTold(
	dir: string,
	session: string,
	told: ToldTheirs,
): boolean {
	const file = remainsFile(dir, session);
	if (file === undefined) return false;
	try {
		writeWhole(`${file}.told`, `${JSON.stringify(told)}\n`);
		return true;
	} catch {
		// Unkept, the session is read as never told.
		return false;
	}
}

/**
 * What `session` keeps of being told the person has their say first,
 * on whatever hypha it was told: nothing where it was never told, or
 * the mark holds what such a mark never does. The mark is the
 * session's and not its hypha's, so it stands through a hypha put
 * down (told-put-down.ts).
 */
export function toldOnAny(
	dir: string,
	session: string,
): ToldTheirs | undefined {
	const file = remainsFile(dir, session);
	if (file === undefined) return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(`${file}.told`, "utf8"));
	} catch {
		// None kept, or a torn mark.
		return undefined;
	}
	if (!isRecord(kept)) return undefined;
	const { at, named, quest: on } = kept;
	if (typeof on !== "string") return undefined;
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	if (named !== "person" && named !== "nobody" && named !== "cell") {
		return undefined;
	}
	return {
		at,
		named,
		quest: on,
		serves: kept.serves === true,
		carried: kept.carried === true,
		...(kept.held === "line" || kept.held === "start"
			? { held: kept.held }
			: {}),
	};
}

/**
 * What `session` keeps of being told the person has their say first
 * on the hypha `quest`: nothing where it was never told, was told on
 * another hypha, or the mark holds what such a mark never does.
 */
export function toldTheirs(
	dir: string,
	session: string,
	quest: string | undefined,
): ToldTheirs | undefined {
	const told = toldOnAny(dir, session);
	return told?.quest === quest ? told : undefined;
}

/**
 * Forget that `session` was told the person has their say first: as
 * it ends, or once what it did not write says a cell asked for its
 * work.
 */
export function dropTold(dir: string, session: string): void {
	const file = remainsFile(dir, session);
	if (file !== undefined) rmSync(`${file}.told`, { force: true });
}

/**
 * Forget that `session` put its remains and laid its row, and the say
 * the person gave on it, as it ends or carries on: one say stands for
 * one end. That it was told the say is theirs is kept: carrying on
 * unsays nothing of whose its work is.
 */
export function dropRemains(dir: string, session: string): void {
	const file = remainsFile(dir, session);
	if (file === undefined) return;
	rmSync(file, { force: true });
	rmSync(`${file}.row`, { force: true });
	rmSync(`${file}.said`, { force: true });
}

/** How the name of every row laid for the person's say opens. */
const OWN_END_ROW = "ends-unfinished-";

/**
 * The name of the one row the person has their say from, within a
 * quest: the cell's own, so two cells ending on one quest lay a row
 * each, and neither's taking back reads as the other's say.
 */
export const rowName = (cell: string) => `${OWN_END_ROW}${cell.toLowerCase()}`;

/**
 * Whether `id` names such a row. The name is the end's alone: a
 * session that could say the row again, with a check of its own that
 * passes, would give itself the person's say.
 */
export function isOwnEndRow(id: string): boolean {
	return id.trim().startsWith(OWN_END_ROW);
}

/**
 * Keep that the person settled the row `session` laid, `at` a UTC
 * ISO time: their say, kept where it is given (the road their own
 * answer to a row comes by, extensions/mesh-workflow/wait.ts) and not
 * where a session hears of it, since a row goes by other hands too
 * and a session not running when they answered hears nothing.
 * Whether it was kept: unkept, their answer is not taken and the row
 * still waits.
 */
export function keepSaid(dir: string, session: string, at: string): boolean {
	return keepMark(dir, session, "said", at);
}

/** When the person gave `session` their say, in milliseconds, or nothing. */
export function saidAt(dir: string, session: string): number | undefined {
	const at = markOf(dir, session, "said");
	return at === undefined ? undefined : Date.parse(at);
}

/**
 * The cell that took up the remains `kept`, among `messages`: whoever
 * of the cells they were put to first answered their question with
 * more than a proposal. `aliases` gives every address a peer goes by,
 * since an answer is signed with one and the remains reached another.
 * No other cell's word under the question ends anything.
 */
export function takenBy(
	messages: readonly Message[],
	kept: Pick<RemainsKept, "id" | "to">,
	aliases: (address: string) => readonly string[] = (address) => [address],
): string | undefined {
	const put = new Set(kept.to);
	return messages.find(
		(message) =>
			message.re === kept.id &&
			message.proposes !== true &&
			isAddress(message.from) &&
			[message.from, ...aliases(message.from)].some((one) => put.has(one)),
	)?.from;
}

/** A cell's end by its own hand, as the machine's record keeps it. */
export interface EndLine {
	readonly kind: "end";
	readonly session: string;
	readonly cell: string;
	/** When it ended itself: a UTC ISO time. */
	readonly at: string;
	readonly by: "itself";
	readonly quest: string | null;
	/** Who its quest's record names as asker, as a kind. */
	readonly asker: OwnReading["asker"]["by"];
	/** How many things its quest's record held open. */
	readonly open: number;
	/** The id of the question its remains went as. */
	readonly remains: string | null;
	readonly put_to: readonly string[];
	readonly put_by: RemainsKept["by"] | null;
	/** The cell that answered them. */
	readonly taken_by: string | null;
	/** One, where the person had their say before it ended. */
	readonly his_say: number;
}

/** The line the end of `ended.session` is kept as. */
export function endLine(ended: {
	readonly session: string;
	readonly cell: string;
	/** When, in milliseconds. */
	readonly at: number;
	readonly quest: string | undefined;
	readonly reading: OwnReading;
	readonly kept: RemainsKept | undefined;
	readonly takenBy: string | undefined;
	readonly hisSay: boolean;
}): EndLine {
	return {
		kind: "end",
		session: ended.session,
		cell: ended.cell,
		at: new Date(ended.at).toISOString(),
		by: "itself",
		quest: ended.quest ?? null,
		asker: ended.reading.asker.by,
		open: Math.max(0, Math.trunc(ended.reading.open)),
		// A need no cell works on went as no message, so it names none.
		remains: ended.kept?.id || null,
		put_to: ended.kept?.to ?? [],
		put_by: ended.kept?.by ?? null,
		taken_by: ended.takenBy ?? null,
		his_say: ended.hisSay ? 1 : 0,
	};
}

/**
 * That a session whose end the record holds did not close after all,
 * as the record keeps it: words came before its turn was over, its
 * close failed, or it said it carries on. Whoever counts ends reads
 * the later of the two lines.
 */
export interface CarriedOnLine {
	readonly kind: "carried-on";
	readonly session: string;
	readonly cell: string;
	readonly at: string;
	/** Why it did not close, in a few words. */
	readonly why: string;
}

/** The line `session` carrying on past its end at `at` is kept as. */
export function carriedOnLine(
	session: string,
	cell: string,
	at: number,
	why: string,
): CarriedOnLine {
	return {
		kind: "carried-on",
		session,
		cell,
		at: new Date(at).toISOString(),
		why,
	};
}

/**
 * Whether the record in `dir` holds an end `session` made of itself
 * lately before `now` that no later line takes back: the end a close
 * still to come, or one just failed, belongs to. A record that can't
 * be read holds none.
 */
export function endedLately(
	dir: string,
	session: string,
	now: number,
): boolean {
	let ended: number | undefined;
	const days = [now - ENDED_LATELY_MS, now].map((at) =>
		flowFile(dir, new Date(at).toISOString()),
	);
	for (const file of new Set(days)) {
		let text: string;
		try {
			text = readFileSync(file, "utf8");
		} catch {
			// A day nothing was kept on.
			continue;
		}
		for (const raw of text.split("\n")) {
			if (!raw.includes(session)) continue;
			let line: unknown;
			try {
				line = JSON.parse(raw);
			} catch {
				// A torn line says nothing.
				continue;
			}
			if (!isRecord(line) || line.session !== session) continue;
			const at = typeof line.at === "string" ? Date.parse(line.at) : Number.NaN;
			if (Number.isNaN(at)) continue;
			if (line.kind === "end") ended = at;
			else if (line.kind === "carried-on") ended = undefined;
		}
	}
	return ended !== undefined && now - ended < ENDED_LATELY_MS && now >= ended;
}
