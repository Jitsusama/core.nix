/**
 * The record a session keeps of a reload that replaces its runtime:
 * written whole before pi's reload is called, then a line for each
 * step as it is taken, so a reload that never landed shows what was
 * tried, to whoever reads the file and to the next pi that starts on
 * the session.
 *
 * A reload ends the runtime that asked for it before the next one is
 * loaded, and pi says a load that failed in the window alone: the
 * runtime that asked has no log and no screen left to say it with,
 * and nothing that outlives the window said a reload was begun. So
 * what it writes goes to a file of its own, by the file system alone,
 * which a runtime gone stale can still write. The record says that the
 * session reloads, from what onto what, how it comes back as the same
 * session and how it is brought back by hand.
 */

import { randomUUID } from "node:crypto";
import {
	appendFileSync,
	mkdirSync,
	readFileSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import type { ReloadRequest } from "./slot.ts";

/** The entry a session's log gets before its reload is begun. */
export const GOING_ENTRY = "reload-going";

/** The message a session is told in that a reload of its own never landed. */
export const NOT_LANDED = "reload-not-landed";

/** The step a reload that landed ends its record on. */
export const LANDED = "it landed";

/** The step a record ends on once its failure has been said. */
export const SAID = "its failure was said";

/**
 * The step a record ends on where the reload was left before it was
 * tried, as one its host refuses while a move waits: nothing failed,
 * and whoever left it says why where it is waited on.
 */
export const LEFT = "it was left before it was tried";

/** What a reload says before it is begun. */
export interface Going {
	/** The session that reloads. */
	readonly session: string;
	/** When it said so, as an ISO time. */
	readonly at: string;
	/** Who asked: the agent, the person, or the session itself. */
	readonly by: ReloadRequest["by"];
	/** Why, in the asker's words. */
	readonly reason: string;
	/** The folder the code it runs was loaded from. */
	readonly from: string;
	/** What it loads: a tree's folder, or what its install has now. */
	readonly onto: string;
	/** How it comes back as the same session. */
	readonly comesBack: string;
	/** The way to bring it back by hand. */
	readonly byHand: string;
}

/** One step a reload took, as its record keeps it. */
export interface Step {
	readonly step: string;
	readonly at: string;
	/** What the step met, where it has more to say than its name. */
	readonly why?: string;
}

/** A reload's record, read back. */
export interface Went {
	readonly going: Going;
	readonly steps: readonly Step[];
	/** The file it was read from. */
	readonly path: string;
}

/** Where sessions keep the records of their reloads. */
export function goingFolder(): string {
	return join(stateDir("reload-workflow"), "going");
}

/** The file `session`'s record is kept in. */
export function recordPath(session: string, folder = goingFolder()): string {
	return join(folder, `${session.replace(/[^A-Za-z0-9._-]/g, "_")}.jsonl`);
}

/**
 * How a reload of `session` comes back and how it is brought back by
 * hand: in place for a pi of its own, by its host for a conversation
 * a host holds.
 */
export function wayBack(
	session: string,
	cwd: string,
	inHost: boolean,
): Pick<Going, "comesBack" | "byHand"> {
	if (inHost) {
		return {
			comesBack:
				"Its host reloads this conversation alone and keeps holding it, so the same conversation carries on, on the same log, once the new code has loaded.",
			byHand:
				"Where no message says it landed, /harness reload in its window asks its host again, and a host started again starts each conversation it held on its own log.",
		};
	}
	return {
		comesBack:
			"A reload keeps this process and its log, so the same session carries on in the same window once the new code has loaded.",
		byHand: `Where no message says it landed, /reload in its window loads what pi's settings name; where that fails too, quit pi and run \`pi --session ${session}\` in ${cwd}.`,
	};
}

/**
 * Write `going` as the whole of its session's record, in place of any
 * earlier one; the file it is kept in, or nothing where it couldn't
 * be written, which stops no reload.
 */
export function sayGoing(
	going: Going,
	folder = goingFolder(),
): string | undefined {
	const path = recordPath(going.session, folder);
	try {
		mkdirSync(folder, { recursive: true });
		const whole = `${path}.${randomUUID()}.writing`;
		writeFileSync(whole, `${JSON.stringify(going)}\n`);
		renameSync(whole, path);
		return path;
	} catch {
		// A folder nobody can write keeps no record; the log entry stands.
		return undefined;
	}
}

/** Add `step` to `session`'s record as it is taken; never throws. */
export function stepTaken(
	session: string,
	step: string,
	why?: string,
	folder = goingFolder(),
): void {
	const taken: Step = {
		step,
		at: new Date().toISOString(),
		...(why === undefined ? {} : { why }),
	};
	try {
		appendFileSync(recordPath(session, folder), `${JSON.stringify(taken)}\n`);
	} catch {
		// Unwritten, the record ends a step early, which reads as cut there.
	}
}

function isGoing(read: unknown): read is Going {
	return (
		isRecord(read) &&
		typeof read.session === "string" &&
		typeof read.at === "string" &&
		(read.by === "agent" || read.by === "person" || read.by === "self") &&
		typeof read.reason === "string" &&
		typeof read.from === "string" &&
		typeof read.onto === "string" &&
		typeof read.comesBack === "string" &&
		typeof read.byHand === "string"
	);
}

function isStep(read: unknown): read is Step {
	return (
		isRecord(read) &&
		typeof read.step === "string" &&
		typeof read.at === "string" &&
		(read.why === undefined || typeof read.why === "string")
	);
}

/**
 * The record `session` keeps of its last reload, or nothing where it
 * keeps none or its first line can't be read. A line cut short, as
 * the last of a process killed as it wrote, is left out.
 */
export function wentOf(
	session: string,
	folder = goingFolder(),
): Went | undefined {
	const path = recordPath(session, folder);
	let lines: string[];
	try {
		lines = readFileSync(path, "utf8").split("\n");
	} catch {
		// No record kept, or one that can't be read: nothing to say of it.
		return undefined;
	}
	const read = lines.flatMap((line): unknown[] => {
		try {
			return line === "" ? [] : [JSON.parse(line)];
		} catch {
			// A line cut short as it was written says nothing.
			return [];
		}
	});
	const [going, ...rest] = read;
	if (!isGoing(going)) return undefined;
	return { going, steps: rest.filter(isStep), path };
}

/**
 * Whether `went` neither landed, nor had its failure said, nor was
 * left untried: the reload it records failed, was cut, or is still
 * under way.
 */
export function unfinished(went: Went): boolean {
	return !went.steps.some((taken) => [LANDED, SAID, LEFT].includes(taken.step));
}

/** Who asked for a reload, as a sentence names them. */
function asker(by: Going["by"]): string {
	if (by === "agent") return "its model, with the reload tool";
	if (by === "person") return "the person, with /harness reload";
	return "the session itself, since its install moved";
}

/**
 * What a session is told of a reload of its own that never said it
 * landed: what it went for, each step it wrote, where it stopped, and
 * what `runs` now.
 */
export function notLandedText(went: Went, runs: string): string {
	const { going, steps } = went;
	const taken = steps.map((one) =>
		one.why === undefined
			? `${one.step} (${one.at})`
			: `${one.step} (${one.at}): ${one.why}`,
	);
	const last = steps.at(-1);
	return [
		`A reload this session began at ${going.at} never said it landed. It went from ${going.from} onto ${going.onto}, asked by ${asker(going.by)}: ${going.reason}.`,
		taken.length > 0
			? `What it wrote as it went: ${taken.join("; ")}.`
			: "It wrote no step after saying it would go.",
		last === undefined
			? "So it was cut before pi's reload was called."
			: `Nothing was written after "${last.step}", so that is where it failed or was cut.`,
		`${runs} The record is ${went.path}.`,
		"If the code it went for is still wanted, ask for the reload again; what peers sent meanwhile waited as long.",
	].join(" ");
}
