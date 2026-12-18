/**
 * Which quests a worker machine left behind.
 *
 * Home's node takes up every quest a worker machine's sessions make,
 * and each stands in home's store by its README's priority whether or
 * not anything still works on it. A quest is left behind when it began
 * on a worker machine, no living session names it, and a day has passed
 * with no write to it. Each reader of quests asks {@link leftBehind},
 * so all draw the same ones apart, and no file of the quest changes.
 *
 * It rests on one read of the node's: for each quest it took up from a
 * worker, the machine it began on, when it was taken up, when a write
 * last crossed, and the living sessions that name it. Where the node
 * gives no such answer no quest is left behind, and each reader draws
 * as it did.
 */

import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { nodesMycelium } from "../../../mesh/nodes-program.ts";
import { isRecord } from "../../record.ts";

/**
 * The words after `mycelium` that print the node's answer as one line
 * of JSON. A node from before the command prints nothing and ends
 * non-zero, which reads as no answer.
 */
const NODE_SAYS: readonly string[] = ["taken-up"];

/** How long the node's answer is waited on. */
const ANSWERS_WITHIN_MS = 5_000;

/** Runs a program to its end and gives what it printed, or rejects. */
export type Prints = (
	program: string,
	words: readonly string[],
) => Promise<string>;

const byName: Prints = async (program, words) =>
	(
		await promisify(execFile)(program, [...words], {
			timeout: ANSWERS_WITHIN_MS,
		})
	).stdout;

/** How long a quest goes with no write before it counts as left. */
const LEFT_AFTER_MS = 24 * 60 * 60 * 1000;

/** One quest home's node took up from a worker machine. */
interface TakenUpQuest {
	/** The worker machine it began on, by the name the node's link knows. */
	readonly beganOn: string;
	/** When the node took it up, in milliseconds. */
	readonly takenUp: number;
	/** When a write last crossed; none where the node holds no ledger of it. */
	readonly lastWrite?: number;
	/** Whether a living session, on any machine, names it. */
	readonly named: boolean;
}

/** The node's answer: the quests it took up from workers, and when it said so. */
export interface TakenUp {
	/** When the answer was made, in milliseconds. */
	readonly made: number;
	readonly quests: ReadonlyMap<string, TakenUpQuest>;
}

/** A quest left behind: where it was found and when it last moved (ISO). */
export interface LeftBehind {
	/** The worker machine it began on. */
	readonly on: string;
	/** When a write to it last crossed, where the node still says. */
	readonly written?: string;
	/** When home's node took it up. */
	readonly takenUp: string;
}

/** A time the node says, in milliseconds, or nothing where it is none. */
function moment(said: unknown): number | undefined {
	const ms = typeof said === "string" ? Date.parse(said) : Number.NaN;
	return Number.isNaN(ms) ? undefined : ms;
}

/** One quest of the node's answer, or nothing where it is out of shape. */
function questFrom(said: unknown): TakenUpQuest | undefined {
	if (!isRecord(said)) return undefined;
	const takenUp = moment(said.taken_up);
	const lastWrite = moment(said.last_write);
	if (typeof said.began_on !== "string" || takenUp === undefined)
		return undefined;
	if (said.last_write !== null && lastWrite === undefined) return undefined;
	if (!Array.isArray(said.named_by)) return undefined;
	return {
		beganOn: said.began_on,
		takenUp,
		...(lastWrite === undefined ? {} : { lastWrite }),
		named: said.named_by.length > 0,
	};
}

/**
 * The node's answer read from a plain object, as its command prints
 * it: `made` and, under `quests`, each quest by its id with `began_on`,
 * `taken_up`, `last_write` (or null) and `named_by`, times RFC 3339.
 * Nothing where it is no such answer; a quest said out of shape is
 * left out, and so drawn as it was.
 */
export function takenUpFrom(answer: unknown): TakenUp | undefined {
	if (!isRecord(answer) || !isRecord(answer.quests)) return undefined;
	const made = moment(answer.made);
	if (made === undefined) return undefined;
	const quests = new Map<string, TakenUpQuest>();
	for (const [id, said] of Object.entries(answer.quests)) {
		const quest = questFrom(said);
		if (quest) quests.set(id, quest);
	}
	return { made, quests };
}

/**
 * What this machine's node says of the quests it took up from worker
 * machines, asked of it now, or nothing where it doesn't say: no
 * mycelium, a node from before the command, or no answer in time.
 */
export async function askTakenUp(
	prints: Prints = byName,
): Promise<TakenUp | undefined> {
	try {
		return takenUpFrom(JSON.parse(await prints(nodesMycelium(), NODE_SAYS)));
	} catch {
		// Nothing ran to its end, or what it printed is no JSON.
		return undefined;
	}
}

/**
 * Where and when a quest was left behind, or nothing where it wasn't:
 * it began here, a living session names it, it was written within a day
 * of the node's answer, or the node gave no answer. A quest whose
 * ledger the node no longer holds is judged by when it was taken up.
 */
export function leftBehind(
	taken: TakenUp | undefined,
	questId: string,
): LeftBehind | undefined {
	const quest = taken?.quests.get(questId);
	if (!taken || !quest || quest.named) return undefined;
	const moved = quest.lastWrite ?? quest.takenUp;
	if (taken.made - moved < LEFT_AFTER_MS) return undefined;
	return {
		on: quest.beganOn,
		...(quest.lastWrite === undefined
			? {}
			: { written: said(quest.lastWrite) }),
		takenUp: said(quest.takenUp),
	};
}

/**
 * The marks a written list of open quests holds, by quest id: what the
 * last pass the node answered said, for a pass it gives no answer to.
 * None where it is no such list; a mark out of shape is left out.
 */
export function marksIn(list: unknown): ReadonlyMap<string, LeftBehind> {
	const marks = new Map<string, LeftBehind>();
	if (!isRecord(list) || !Array.isArray(list.quests)) return marks;
	for (const entry of list.quests) {
		if (!isRecord(entry) || typeof entry.id !== "string") continue;
		const mark = entry.leftBehind;
		if (!isRecord(mark)) continue;
		const { on, written, takenUp } = mark;
		if (typeof on !== "string" || typeof takenUp !== "string") continue;
		if (written !== undefined && typeof written !== "string") continue;
		marks.set(entry.id, {
			on,
			...(written === undefined ? {} : { written }),
			takenUp,
		});
	}
	return marks;
}

/** A moment as the node says one: RFC 3339 UTC to the second. */
function said(ms: number): string {
	return `${new Date(ms).toISOString().slice(0, 19)}Z`;
}
