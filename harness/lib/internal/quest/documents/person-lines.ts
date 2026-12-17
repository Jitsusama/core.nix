/**
 * The lines the person typed that a quest holds, whole, in its own
 * record: each as the harness read it, never as a session summed it up,
 * with the one thing its cell may set beside it, a state.
 *
 * On 16 December 2026 the person asked where his repeated stated
 * desires had got lost. Each lived only in the session he typed it to:
 * that session reworded it smaller into a plan line, a compaction cut
 * it again, and done came to mean merged. Two keepers outside the
 * quests were tried and went quiet, so nothing system-wide is kept:
 * the quest whose work a line is holds it, and its own page counts how
 * many it holds and how many have nothing live against them.
 *
 * A line is kept in this machine's file for the day, beside the
 * Journey's files and for the Journey's reasons: two machines writing
 * one quest never write one file, and the README's line naming the
 * Journey's folder has the backup keep it. Each entry is the line's
 * sha256, when and to which session it was typed, how, by what it came
 * (a need, or the session's own judgement) and the words, fenced; a
 * line a need carried in says who the mesh says sent it as well, and
 * a line a machine's node was asked of says what it answered: its mark
 * of the line as typed at a terminal, that it doesn't vouch, or that
 * the line was typed on another machine and no node was asked
 * (lib/mesh/typed-mark.ts). A
 * state is an entry of its own naming the line by its sum, the newest
 * one read: `live` says the machine a behaviour was read on, when, and
 * the check that read it, which any cell can run again there; `dropped`
 * says why and by whose word. A line with neither has nothing live:
 * merged is no state.
 */

import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
	ATTACHMENTS_FOLDER,
	JOURNEY_FOLDER_NAME,
	PERSON_LINES_FILE_NAME,
} from "../../../core/internal/quest/record.ts";
import { type Vouch, vouchFrom, vouchSaid } from "../../../mesh/typed-mark.ts";
import { atomicWriteFile, withQuestLock } from "../io.ts";
import { journeyMachine } from "./journey.ts";

/** The title a machine's file of lines opens with. */
export const LINES_TITLE = "# Lines the Person Typed";

/** How a line came to the quest that holds it. */
export type LineCame =
	/** Carried to its cell as a need, by the need's id where one is known. */
	| { readonly need: string | undefined }
	/** Typed to a session of the quest and judged its own. */
	| "within"
	/** Typed to a session of the quest, asked beyond it, and went nowhere. */
	| "stayed"
	/** Typed to a session of the quest and judged by nothing. */
	| "unjudged";

/** A line as a quest holds it. */
export interface KeptLine {
	readonly sha: string;
	/** When it was typed. */
	readonly at: string;
	readonly how: string;
	/** The session it was typed to, where there was one. */
	readonly typedTo?: { readonly address: string; readonly session: string };
	/** The machine it was typed on. */
	readonly machine: string;
	readonly came: LineCame;
	/**
	 * The peer the mesh says sent the message that brought a carried
	 * line. The line's own text proves nothing of who typed it, since
	 * any session can send those words; who sent them is the mesh's word.
	 */
	readonly sentBy?: string;
	/**
	 * What a machine's node said when asked whether it holds the line's
	 * mark as typed at a terminal; left out where none was asked.
	 */
	readonly node?: Vouch;
	/** When the quest came to hold it. */
	readonly kept: string;
	readonly words: string;
}

/** A behaviour read on a machine, and the check that read it. */
export interface Live {
	readonly state: "live";
	readonly machine?: string;
	/** When it was read. */
	readonly read?: string;
	/** A command or a record any cell can run or read again there. */
	readonly check?: string;
}

/** A line let go, why, and by whose word. */
export interface Dropped {
	readonly state: "dropped";
	readonly why: string;
	readonly by: string;
}

/** What a quest's cell set beside a line, and when. */
export type LineState = (Live | Dropped) & {
	readonly sha: string;
	readonly set: string;
};

/** What a quest holds of the person's lines. */
export interface HeldLines {
	/** Each line once, the oldest typed first. */
	readonly lines: readonly KeptLine[];
	/** The newest state set beside each line, by its sum. */
	readonly states: ReadonlyMap<string, LineState>;
}

/** How many lines a quest holds, by what stands against each. */
export interface LinesCount {
	readonly held: number;
	/** Read live: a machine, a time and a check each. */
	readonly live: number;
	/** Said live with one of the three missing, so read by nobody. */
	readonly unread: number;
	readonly dropped: number;
	/** Neither live nor dropped. */
	readonly nothing: number;
}

const SHA = /^[0-9a-f]{64}$/;
const FIELD = /^- ([a-z-]+): (.*)$/;
const FENCE = /^(`{4,})text$/;
/** A peer's address as an entry may say it: one word, so it stays a field. */
const SENDER = /^\S{1,64}$/;

/** The sha256 of a line's words, as every keeper of it says it. */
function sumOf(words: string): string {
	return createHash("sha256").update(words, "utf8").digest("hex");
}

/** A value on one line: a state's reason or check never spans two. */
function oneLine(value: string): string {
	return value.replace(/\s+/g, " ").trim();
}

/** A fence no run of backticks in `words` can close. */
function fenceFor(words: string): string {
	const longest = Math.max(
		3,
		...[...words.matchAll(/`+/g)].map((run) => run[0].length),
	);
	return "`".repeat(longest + 1);
}

function cameSaid(came: LineCame): string {
	if (typeof came === "string") return came;
	return came.need === undefined ? "need" : `need ${came.need}`;
}

function cameFrom(said: string): LineCame | undefined {
	if (said === "within" || said === "stayed" || said === "unjudged") {
		return said;
	}
	if (said === "need") return { need: undefined };
	return said.startsWith("need ") ? { need: said.slice(5) } : undefined;
}

/** A line as its entry reads in a file. */
export function renderLine(line: KeptLine): string {
	const fence = fenceFor(line.words);
	const to = line.typedTo
		? `${line.typedTo.address} (session ${line.typedTo.session})`
		: "none";
	return [
		`## Line ${line.sha}`,
		"",
		`- at: ${line.at}`,
		`- how: ${line.how}`,
		`- typed-to: ${to}`,
		`- machine: ${line.machine}`,
		`- by: ${cameSaid(line.came)}`,
		...(line.sentBy !== undefined && SENDER.test(line.sentBy)
			? [`- sent-by: ${line.sentBy}`]
			: []),
		...(line.node !== undefined ? [`- node: ${vouchSaid(line.node)}`] : []),
		`- kept: ${line.kept}`,
		"",
		`${fence}text`,
		line.words,
		fence,
		"",
	].join("\n");
}

/** A state as its entry reads in a file. */
export function renderState(state: LineState): string {
	const said =
		state.state === "live"
			? [
					...(state.machine ? [`- machine: ${oneLine(state.machine)}`] : []),
					...(state.read ? [`- read: ${oneLine(state.read)}`] : []),
					...(state.check ? [`- check: ${oneLine(state.check)}`] : []),
				]
			: [`- why: ${oneLine(state.why)}`, `- by: ${oneLine(state.by)}`];
	return [
		`## State ${state.sha}`,
		"",
		`- state: ${state.state}`,
		`- set: ${state.set}`,
		...said,
		"",
	].join("\n");
}

/** The fields under a heading, from `from` on, and the line after them. */
function fieldsAt(
	rows: readonly string[],
	from: number,
): { fields: Map<string, string>; next: number } {
	const fields = new Map<string, string>();
	let next = from;
	while (next < rows.length && rows[next] === "") next++;
	for (; next < rows.length; next++) {
		const field = FIELD.exec(rows[next] ?? "");
		if (!field) break;
		fields.set(field[1] ?? "", field[2] ?? "");
	}
	return { fields, next };
}

function lineFrom(
	sha: string,
	fields: Map<string, string>,
	words: string,
): KeptLine | undefined {
	const at = fields.get("at");
	const how = fields.get("how");
	const machine = fields.get("machine");
	const came = cameFrom(fields.get("by") ?? "");
	const to = /^(\S+) \(session (\S+)\)$/.exec(fields.get("typed-to") ?? "");
	if (!at || !how || !machine || !came || sumOf(words) !== sha) {
		return undefined;
	}
	const sentBy = fields.get("sent-by");
	const node = vouchFrom(fields.get("node") ?? "");
	return {
		sha,
		at,
		how,
		...(to && { typedTo: { address: to[1] ?? "", session: to[2] ?? "" } }),
		machine,
		came,
		...(sentBy !== undefined && SENDER.test(sentBy) && { sentBy }),
		...(node !== undefined && { node }),
		kept: fields.get("kept") ?? at,
		words,
	};
}

function stateFrom(
	sha: string,
	fields: Map<string, string>,
): LineState | undefined {
	const set = fields.get("set");
	if (!set) return undefined;
	if (fields.get("state") === "dropped") {
		const why = fields.get("why");
		const by = fields.get("by");
		return why && by ? { sha, set, state: "dropped", why, by } : undefined;
	}
	if (fields.get("state") !== "live") return undefined;
	const machine = fields.get("machine");
	const read = fields.get("read");
	const check = fields.get("check");
	return {
		sha,
		set,
		state: "live",
		...(machine && { machine }),
		...(read && { read }),
		...(check && { check }),
	};
}

/**
 * The lines and states one file's text holds. An entry that doesn't
 * read whole, or whose words no longer sum to its heading, is passed
 * over: a line is held whole or not at all. The words' own lines are
 * never read for a heading, since they end only at their fence.
 */
export function parseLines(text: string): {
	lines: KeptLine[];
	states: LineState[];
} {
	const rows = text.split("\n");
	const lines: KeptLine[] = [];
	const states: LineState[] = [];
	let at = 0;
	while (at < rows.length) {
		const heading = /^## (Line|State) (\S+)$/.exec(rows[at] ?? "");
		at++;
		if (!heading || !SHA.test(heading[2] ?? "")) continue;
		const sha = heading[2] ?? "";
		const { fields, next } = fieldsAt(rows, at);
		at = next;
		if (heading[1] === "State") {
			const state = stateFrom(sha, fields);
			if (state) states.push(state);
			continue;
		}
		while (at < rows.length && rows[at] === "") at++;
		const fence = FENCE.exec(rows[at] ?? "")?.[1];
		if (fence === undefined) continue;
		const end = rows.indexOf(fence, at + 1);
		if (end < 0) break;
		const line = lineFrom(sha, fields, rows.slice(at + 1, end).join("\n"));
		if (line) lines.push(line);
		at = end + 1;
	}
	return { lines, states };
}

/** The folder a quest's lines are kept in: the Journey's. */
function linesFolder(questDir: string): string {
	return join(questDir, ATTACHMENTS_FOLDER, JOURNEY_FOLDER_NAME);
}

/** Every machine's files of lines in a quest, the oldest day first. */
function linesFiles(questDir: string): string[] {
	let names: string[];
	try {
		names = readdirSync(linesFolder(questDir));
	} catch {
		// No folder: a quest nothing has been kept in yet.
		return [];
	}
	return names
		.filter((name) => PERSON_LINES_FILE_NAME.test(name))
		.sort()
		.map((name) => join(linesFolder(questDir), name));
}

/** What the quest at `questDir` holds of the person's lines. */
export function readLines(questDir: string): HeldLines {
	const lines = new Map<string, KeptLine>();
	const states = new Map<string, LineState>();
	for (const file of linesFiles(questDir)) {
		let text: string;
		try {
			text = readFileSync(file, "utf8");
		} catch {
			// Gone between the listing and the read: it holds nothing now.
			continue;
		}
		const held = parseLines(text);
		for (const line of held.lines) {
			if (!lines.has(line.sha)) lines.set(line.sha, line);
		}
		for (const state of held.states) {
			const before = states.get(state.sha);
			if (!before || before.set <= state.set) states.set(state.sha, state);
		}
	}
	return {
		lines: [...lines.values()].sort((a, b) => a.at.localeCompare(b.at)),
		states,
	};
}

/** Whether a state says all a live one must: where, when and the check. */
export function isReadLive(state: LineState | undefined): boolean {
	return (
		state?.state === "live" &&
		state.machine !== undefined &&
		state.read !== undefined &&
		state.check !== undefined
	);
}

/** How many lines `held` is, by what stands against each. */
export function countLines(held: HeldLines): LinesCount {
	let live = 0;
	let unread = 0;
	let dropped = 0;
	for (const line of held.lines) {
		const state = held.states.get(line.sha);
		if (state?.state === "dropped") dropped++;
		else if (isReadLive(state)) live++;
		else if (state?.state === "live") unread++;
	}
	const held_ = held.lines.length;
	return {
		held: held_,
		live,
		unread,
		dropped,
		nothing: held_ - live - unread - dropped,
	};
}

/**
 * What a quest's page says of the lines it holds, or nothing where it
 * holds none: how many, and how many have nothing live against them.
 */
export function linesSaid(count: LinesCount): string | undefined {
	if (count.held === 0) return undefined;
	const unread =
		count.unread > 0 ? `, ${count.unread} said live with no check read` : "";
	const dropped = count.dropped > 0 ? `, ${count.dropped} dropped` : "";
	return `Lines of the person's: ${count.held} held whole, ${count.nothing} with nothing live against them, ${count.live} live${unread}${dropped}.`;
}

/** How many lines a machine's node marked, doesn't vouch for, or was not asked of. */
export interface MarksCount {
	/** The node holds the line's own mark as typed at a terminal. */
	readonly marked: number;
	/** The node was asked and doesn't vouch. */
	readonly unvouched: number;
	/** Typed on another machine, or kept with no node asked. */
	readonly unasked: number;
}

/** How many lines `held` is, by what a node said of each. */
export function countMarks(held: HeldLines): MarksCount {
	const of = (kind: Vouch["kind"]) =>
		held.lines.filter((line) => line.node?.kind === kind).length;
	const marked = of("marked");
	const unvouched = of("unvouched");
	return { marked, unvouched, unasked: held.lines.length - marked - unvouched };
}

/** What a listing says of the lines it holds, by what a node said of each. */
export function marksSaid(count: MarksCount): string {
	return `Of a machine's node: ${count.marked} marked as typed at a terminal, ${count.unvouched} it was asked of and doesn't vouch for, ${count.unasked} not asked.`;
}

/** What a machine's node said of a line, in a few words. */
export function nodeSaidOf(line: KeptLine): string {
	const { node } = line;
	if (node === undefined) return "no node asked";
	if (node.kind !== "marked") return vouchSaid(node);
	const { at, machine, joined, fenced } = node.mark;
	const counted = joined === null ? "not counted" : joined ? "yes" : "no";
	return `its node marked it typed at ${new Date(at).toISOString().slice(11, 19)}Z on ${machine} (a terminal joined: ${counted}; fenced: ${fenced ? "yes" : "no"})`;
}

/** What stands against a line, in a few words. */
export function stateSaid(state: LineState | undefined): string {
	if (state === undefined) return "nothing live";
	if (state.state === "dropped") {
		return `dropped by ${state.by}'s word: ${state.why}`;
	}
	if (!isReadLive(state)) return "said live, with no check read";
	return `live on ${state.machine}, read ${state.read} by: ${state.check}`;
}

/** How a line came to its quest, in a few words. */
export function cameSaidOf(line: KeptLine): string {
	const to = line.typedTo
		? `typed to ${line.typedTo.address}`
		: "typed to no session";
	if (typeof line.came !== "string") {
		const need =
			line.came.need === undefined ? "a need" : `need ${line.came.need}`;
		// Said beside the session the line names, never judged against
		// it: a session signs with its quest's address, the line names
		// the one its session always has, so the reader tells a relay or
		// a stranger from the session itself.
		const sender =
			line.sentBy === undefined
				? ""
				: line.sentBy === line.typedTo?.address
					? ", which that session sent"
					: `, which ${line.sentBy} sent`;
		return `${to} on ${line.machine}, carried here by ${need}${sender}`;
	}
	const judged = {
		within: "judged this hypha's own",
		stayed: "asked beyond this hypha and went nowhere",
		unjudged: "judged by nothing",
	}[line.came];
	return `${to} on ${line.machine}, ${judged}`;
}

/** Who writes, and when, injected so a test can pin the file. */
export interface KeepInto {
	readonly machine: string;
	readonly now?: () => Date;
}

/** Append `entry` to this machine's file of lines for the day. */
function append(questDir: string, entry: string, into: KeepInto): void {
	const now = (into.now ?? (() => new Date()))();
	const day = now.toISOString().slice(0, 10);
	const file = join(
		linesFolder(questDir),
		`lines-${day}-from-${journeyMachine(into.machine)}.md`,
	);
	const before = existsSync(file)
		? readFileSync(file, "utf8").replace(/\n*$/, "\n")
		: `${LINES_TITLE}\n`;
	atomicWriteFile(file, `${before}\n${entry}`);
}

/**
 * Keep `line` in the quest at `questDir`, once: a line the quest holds
 * already, by its sum, is left as it was first kept. False where it
 * held it, where the folder is no quest's, or where the words don't
 * sum to what the line says of them.
 */
export function keepLine(
	questDir: string,
	line: KeptLine,
	into: KeepInto,
): boolean {
	if (!existsSync(join(questDir, "README.md"))) return false;
	if (sumOf(line.words) !== line.sha) return false;
	return withQuestLock(questDir, () => {
		if (readLines(questDir).lines.some((held) => held.sha === line.sha)) {
			return false;
		}
		append(questDir, renderLine(line), into);
		return true;
	});
}

/** What setting a state came to: the line it was set beside, or why not. */
export type StateSet =
	| { readonly line: KeptLine }
	| { readonly refused: string };

/**
 * Set a state beside the one line of the quest at `questDir` whose sum
 * starts with `prefix`. The words are never written here: a state names
 * its line by its sum alone.
 */
export function setLineState(
	questDir: string,
	prefix: string,
	state: Live | Dropped,
	into: KeepInto,
): StateSet {
	const start = prefix.trim().toLowerCase();
	if (!/^[0-9a-f]{6,64}$/.test(start)) {
		return {
			refused:
				"A line is named by the start of its sha256, six characters or more.",
		};
	}
	return withQuestLock(questDir, () => {
		const named = readLines(questDir).lines.filter((line) =>
			line.sha.startsWith(start),
		);
		const [line, another] = named;
		if (line === undefined) {
			return { refused: `This hypha holds no line whose sum starts ${start}.` };
		}
		if (another !== undefined) {
			return {
				refused: `${named.length} lines here have a sum that starts ${start}; give more of it.`,
			};
		}
		const set = (into.now ?? (() => new Date()))().toISOString();
		append(questDir, renderState({ ...state, sha: line.sha, set }), into);
		return { line };
	});
}
