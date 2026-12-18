/**
 * What crosses for a close of a hypha asked from another machine: the
 * ask the asking machine feeds the act, the answer the keeping machine
 * writes, and how the program there ends. Both ends read these, so
 * they hold one form, and each is read whole or not at all.
 *
 * What crosses toward the keeping machine is data alone: which hypha,
 * which close, why, and whether only to say what would change. Who
 * asks is never in it. That is the node's word, handed to the program
 * as its one last word (the act's `asker`), so nothing a session says
 * of itself lets a close go.
 */

import { isHyphaId } from "../../../../../lib/internal/quest/creation/id.ts";
import { isRecord } from "../../../../../lib/internal/record.ts";

/** The act a machine declares for closing a hypha it keeps, for another. */
export const CLOSE_ACT = "hypha-close";

/** The most bytes an ask is: its row feeds the program no more. */
export const ASK_MOST_BYTES = 4096;

/** The most letters of a reason an ask carries. */
export const REASON_MOST = 2000;

/** What is asked of the hypha: one of the two closes, or the undo of one. */
export type CloseVerb = "autolyse" | "regress" | "undo";

/** One ask, as the asking machine writes it on one line. */
export interface CloseAsk {
	readonly id: string;
	readonly act: CloseVerb;
	/** Why, which a regress needs. */
	readonly reason?: string;
	/** Say what would change, and change nothing. */
	readonly dryRun?: boolean;
}

/**
 * How the program ends: 0 with its answer; `shape` where its word or
 * what it was fed is in no shape it reads; `none` where this machine
 * holds no such hypha, or no close of it to undo; `held` where this
 * machine's own judgement closes nothing; `failed` where it could not
 * be done.
 */
export const ENDS = { failed: 1, shape: 3, none: 4, held: 5 } as const;

/** What was done, in one word. */
export type Did = "autolysed" | "regressed" | "undone" | "would" | "already";

/** The keeping machine's answer, one JSON object on one line. */
export interface CloseAnswer {
	readonly did: Did;
	/** What that machine says of it, in its own words. */
	readonly said: string;
}

const VERBS: readonly string[] = ["autolyse", "regress", "undo"];
const DID: readonly string[] = [
	"autolysed",
	"regressed",
	"undone",
	"would",
	"already",
];

/** `ask` as the one line the act is fed. */
export function askLine(ask: CloseAsk): string {
	return `${JSON.stringify(ask)}\n`;
}

/**
 * The ask `fed` holds, or nothing where it is not one line of JSON
 * naming a hypha by its long id and a verb, a regress with its reason.
 * Another machine wrote it, so each field is the kind of word it
 * should be or the whole is no ask.
 */
export function askFrom(fed: string): CloseAsk | undefined {
	if (Buffer.byteLength(fed) > ASK_MOST_BYTES) return undefined;
	let said: unknown;
	try {
		said = JSON.parse(fed.trim());
	} catch {
		// No JSON is no ask.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const { id, act, reason, dryRun } = said;
	if (typeof id !== "string" || !isHyphaId(id)) return undefined;
	if (typeof act !== "string" || !VERBS.includes(act)) return undefined;
	if (reason !== undefined && typeof reason !== "string") return undefined;
	if (dryRun !== undefined && typeof dryRun !== "boolean") return undefined;
	const why = reason?.replace(/\s+/g, " ").trim().slice(0, REASON_MOST);
	if (act === "regress" && !why) return undefined;
	return {
		id,
		act: act as CloseVerb,
		...(why ? { reason: why } : {}),
		...(dryRun === true ? { dryRun: true } : {}),
	};
}

/** `answer` as the one line the program writes. */
export function answerLine(answer: CloseAnswer): string {
	return `${JSON.stringify(answer)}\n`;
}

/** The answer `written` holds, or nothing where it did not arrive whole. */
export function answerFrom(written: string): CloseAnswer | undefined {
	if (!written.endsWith("\n")) return undefined;
	let said: unknown;
	try {
		said = JSON.parse(written);
	} catch {
		// Cut short, or no answer at all.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const { did, said: words } = said;
	if (typeof did !== "string" || !DID.includes(did)) return undefined;
	if (typeof words !== "string" || words.trim() === "") return undefined;
	return { did: did as Did, said: words };
}
