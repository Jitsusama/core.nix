/**
 * What the tests of a failed carry lay on a disk: a session's done
 * file in this machine's handover, the word its node left beside it,
 * this machine's record of its carry, what a worker said home, and
 * the record of an arrival here.
 */

import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const SESSION = "01a19111-went";
export const QUEST = "QEST-20261107-CARRY4";
export const OTHER = "QEST-20261107-OTHER1";
export const HERE = "desk";
export const LEFT = Date.parse("2026-12-07T07:00:00.000Z");
export const NOW = LEFT + 10 * 60_000;

/** A file at `path` last written at `at`. */
export function writtenAt(path: string, at: number, text = "{}"): string {
	mkdirSync(join(path, ".."), { recursive: true });
	writeFileSync(path, text);
	utimesSync(path, at / 1000, at / 1000);
	return path;
}

/** The stamp a done file written at `at` holds. */
export const stampOf = (at: number) => new Date(at).toISOString();

/**
 * The done file a carry of the session from here wrote at `at`, for
 * `quest`, holding `stamp` as when it was written, or no stamp at all
 * where `stamp` is false, as an older harness wrote one. False and
 * not undefined, which a default would take for itself.
 */
export function done(
	workspaces: string,
	at: number,
	quest = QUEST,
	stamp: string | false = stampOf(at),
): string {
	return writtenAt(
		join(workspaces, quest, "handover", HERE, `${SESSION}.done.json`),
		at,
		JSON.stringify({
			session: SESSION,
			quest,
			cwd: "~",
			trees: [],
			...(stamp === false ? {} : { at: stamp }),
		}),
	);
}

/**
 * This machine's record of the session's carry stamped `carry`
 * (left-record.ts), written two minutes after it, as `over` says it.
 */
export function recorded(
	workspaces: string,
	carry: number,
	over: Record<string, unknown>,
): string {
	return writtenAt(
		join(workspaces, QUEST, "handover", HERE, `${SESSION}.left.json`),
		carry + 120_000,
		JSON.stringify({
			session: SESSION,
			hypha: QUEST,
			at: stampOf(carry + 120_000),
			carry: stampOf(carry),
			...over,
		}),
	);
}

/** What `worker` said home of the session's arrival, stamped `at`. */
export function saidHome(
	workspaces: string,
	at: number,
	word: Record<string, unknown>,
	worker = "kestrel",
): string {
	return writtenAt(
		join(workspaces, QUEST, `outbox.from-${worker}`, `${SESSION}.arrival.json`),
		at,
		JSON.stringify({ session: SESSION, at: stampOf(at), ...word }),
	);
}

/** The record an arrival of the session here left at `at`, coming whole. */
export function arrived(workspaces: string, at: number, quest = QUEST): string {
	return writtenAt(
		join(workspaces, quest, "arrivals", `${SESSION}.json`),
		at,
		JSON.stringify({ whole: true }),
	);
}

/**
 * The word a node left beside the session's done file here that the
 * carry whose done file was written at `of` failed at `step`, naming
 * `session`; the word itself written at `written`.
 */
export function failed(
	workspaces: string,
	of: number,
	step = "push",
	session = SESSION,
	written = of + 5_000,
): string {
	return writtenAt(
		join(workspaces, QUEST, "handover", HERE, `${SESSION}.carry-failed.json`),
		written,
		JSON.stringify({
			session,
			carry: `${SESSION}:2026-12-07T07:00:00Z`,
			to: "kestrel",
			step,
			done: stampOf(of),
			at: stampOf(written),
		}),
	);
}

/** What the session's carries are asked of, with its log at `log`. */
export const asked = (workspaces: string, log?: string) => ({
	workspaces,
	session: SESSION,
	here: HERE,
	now: NOW,
	...(log === undefined ? {} : { log }),
});

/** The session's done file once a start here set it aside. */
export const asideIn = (workspaces: string, quest = QUEST) =>
	join(workspaces, quest, "handover", HERE, `${SESSION}.carry-dropped.json`);

/** The session's done file once the person's variable settled its carry. */
export const openedIn = (workspaces: string, quest = QUEST) =>
	join(workspaces, quest, "handover", HERE, `${SESSION}.carry-opened.json`);
