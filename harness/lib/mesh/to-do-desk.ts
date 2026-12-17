/**
 * The desktop's to-do daemon, asked from a pi window: what it tells of
 * each to-do, and the person's word on one given through it, as the
 * launcher's row gives it (core's modules/to-do, its README's Records
 * and Acts).
 *
 * The daemon serves a record for each to-do, `to-do:<quest>:<id>`,
 * with whether the person's done or put-off stands on it and, where
 * the launcher gave it its words, each act's ask whole. A to-do a
 * session on another machine says bears who says it, `of`, and its
 * acts' asks carry that and what its row showed. An ask is sent back
 * as the record gave it and nothing in it is read or made here, so
 * the daemon judges it as it judges the launcher's: it keeps the
 * word, and hands a done to the to-do's session through the node,
 * which takes the person's word from the daemon and from no session.
 *
 * A machine with no such daemon, as a Mac or a cloud machine, answers
 * nothing here, and that is no failure: the to-dos are still listed
 * from the node, and a done is said in the to-do's own session.
 */

import { join } from "node:path";
import { runtimeDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import { askDaemon } from "./node-daemon.ts";
import { oneLine } from "./one-line.ts";
import type { PersonToDo } from "./person-to-dos.ts";

/** How long the daemon has to list its to-dos: it answers from memory. */
const LIST_PATIENCE_MS = 2000;

/** How long it has to keep a word, which it writes before it answers. */
const ACT_PATIENCE_MS = 5000;

/** What a to-do's record key opens with, before the to-do's own key. */
const TO_DO_KEY = "to-do:";

/** The most of the daemon's own words said on. */
const MOST_WORDS = 200;

/** One ask of the to-do daemon, answering its line or nothing. */
export type AskDesk = (
	request: Record<string, unknown>,
	patience: number,
) => Promise<string | undefined>;

/** What the daemon tells of one to-do. */
export interface DeskToDo {
	/** Who says it, where a session on another machine does. */
	readonly of?: string;
	/** Whether the person's done, or the daemon's finding, stands on it. */
	readonly done: boolean;
	/** Whether the person's put-off stands on it as it is said now. */
	readonly putOff: boolean;
	/** The ask of each act its record offers, whole. */
	readonly asks: {
		readonly done?: Record<string, unknown>;
		readonly notNow?: Record<string, unknown>;
	};
}

/** What the daemon tells of every to-do, by the to-do's key. */
export type Desk = ReadonlyMap<string, DeskToDo>;

/** What an act came to: kept, or why not, with the refusal's code. */
export type Acted =
	| { readonly ok: true }
	| { readonly ok: false; readonly code?: string; readonly reason: string };

/** Where the to-do daemon serves, where this machine has a runtime folder. */
export function toDoSocket(
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	const base = runtimeDir(env);
	return base ? join(base, "daemons", "to-do.sock") : undefined;
}

/** What asks the to-do daemon this machine's environment names. */
export function deskAt(env: NodeJS.ProcessEnv = process.env): AskDesk {
	const socket = toDoSocket(env);
	return (request, patience) => askDaemon(socket, request, patience);
}

/** The record an answer's line holds, or nothing where it is none. */
function answered(
	line: string | undefined,
): Record<string, unknown> | undefined {
	if (line === undefined) return undefined;
	try {
		const answer: unknown = JSON.parse(line);
		return isRecord(answer) ? answer : undefined;
	} catch {
		// A line that is no JSON is no answer of the daemon's.
		return undefined;
	}
}

/** The ask of `record`'s act `act`, whole, where it offers that act. */
function askOf(
	record: Record<string, unknown>,
	act: string,
): Record<string, unknown> | undefined {
	const acts = Array.isArray(record.acts) ? record.acts : [];
	for (const one of acts) {
		const ask = isRecord(one) ? one.ask : undefined;
		if (isRecord(ask) && ask.ask === "act" && ask.act === act) return ask;
	}
	return undefined;
}

/** What one record tells of its to-do. */
function told(record: Record<string, unknown>): DeskToDo {
	const word = isRecord(record.joel) ? record.joel : {};
	const done = askOf(record, "done");
	const notNow = askOf(record, "notNow");
	return {
		...(typeof record.of === "string" ? { of: record.of } : {}),
		done: record.state === "done",
		putOff: word.said === "not now" && word.current === true,
		asks: {
			...(done ? { done } : {}),
			...(notNow ? { notNow } : {}),
		},
	};
}

/**
 * What the to-do daemon tells of every to-do, or nothing where none
 * answers `ask` in time or its answer lists no records.
 */
export async function deskRead(ask: AskDesk): Promise<Desk | undefined> {
	const answer = answered(
		await ask({ ask: "list", kind: "to-do" }, LIST_PATIENCE_MS),
	);
	if (!Array.isArray(answer?.records)) return undefined;
	const desk = new Map<string, DeskToDo>();
	for (const record of answer.records) {
		if (!isRecord(record) || typeof record.key !== "string") continue;
		if (!record.key.startsWith(TO_DO_KEY)) continue;
		desk.set(record.key.slice(TO_DO_KEY.length), told(record));
	}
	return desk;
}

/**
 * What `desk` tells of `toDo`: the record under its key, where that
 * is the folder's own or names the session that says the to-do. One
 * another session says under the same key is another to-do.
 */
export function deskTells(
	desk: Desk | undefined,
	toDo: PersonToDo,
): DeskToDo | undefined {
	const found = desk?.get(toDo.key);
	if (found === undefined || found.of === undefined) return found;
	const address = found.of.split("/")[0] ?? "";
	return address.toUpperCase() === toDo.saidBy.toUpperCase()
		? found
		: undefined;
}

/**
 * Give the daemon the person's word by `act`, an ask its own record
 * offered, sent back as given under this asker's id. Answers whether
 * the daemon kept it, or its refusal.
 */
export async function deskActs(
	ask: AskDesk,
	act: Record<string, unknown>,
): Promise<Acted> {
	const { id: _theirs, ...given } = act;
	const answer = answered(await ask(given, ACT_PATIENCE_MS));
	if (answer === undefined) {
		return {
			ok: false,
			reason: `the to-do daemon answered nothing within ${ACT_PATIENCE_MS / 1000} s, so the word may or may not be kept`,
		};
	}
	if (answer.done === true) return { ok: true };
	const error = isRecord(answer.error) ? answer.error : {};
	const said = typeof error.message === "string" ? oneLine(error.message) : "";
	return {
		ok: false,
		...(typeof error.code === "string" ? { code: error.code } : {}),
		reason: said
			? `the to-do daemon said: ${said.slice(0, MOST_WORDS)}`
			: "the to-do daemon refused and gave no reason",
	};
}
