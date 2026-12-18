/**
 * A session's own reading, said in the answer to the call that says a
 * landing: the counts of its own record (lib/mesh/own-record.ts), worded
 * as fixed sentences (lib/mesh/own-reading.ts), where a count moved
 * since the reading said before.
 *
 * It rides the tool's answer and nothing else: it starts no turn, goes
 * through no inbox and reaches no person. Each saying is kept twice:
 * as a line of the machine's record of readings, which a measure reads,
 * and as an entry of the session's own log, which is where the saying
 * before is read from, so a session started again, compacted or rolled
 * over still knows it. A carry takes a session's log to another machine
 * and leaves the machine's record behind, so a session that starts
 * where the record holds no line of its last reading writes that line
 * there again, unchanged, under its own time: the last reading of a
 * session is found on the machine its log lies on.
 *
 * What the quest spent in seven days is asked of whoever keeps the
 * machine's ledger (lib/internal/session/quest-spent.ts), only once a
 * count has moved, and waited on for a share of the reading's own
 * wait: a ledger that is slow or not there leaves the reading said
 * without it, never unsaid.
 *
 * How far a landing came is held against what the builds of the
 * person's machines are already kept as holding (lib/mesh/
 * own-record.ts). The node is asked which builds those are for a
 * share of the wait; the change's host is asked what a build holds
 * only after the count, with nothing waiting on it, so a landing
 * reads as not known until a reading after that ask.
 */

import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../lib/internal/paths.ts";
import { questRecordedIn } from "../../lib/internal/quest/sessions/loaded.ts";
import { questRecordFor } from "../../lib/internal/quest/workspace/record-of.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { askOwnOnMesh } from "../../lib/internal/session/own-on-mesh.ts";
import { askQuestSpent } from "../../lib/internal/session/quest-spent.ts";
import type { BuiltFrom } from "../../lib/mesh/built-from.ts";
import { machinesRunAt } from "../../lib/mesh/code-run.ts";
import { machineAsked } from "../../lib/mesh/looks/machine-held.ts";
import { ownChangesBeside } from "../../lib/mesh/looks/own-changes.ts";
import type { RunGh } from "../../lib/mesh/looks/trunk-held.ts";
import {
	countsMoved,
	keepReading,
	ownReadingSaid,
	type ReadingLine,
	readingLine,
	readingLineFrom,
	readingsFile,
} from "../../lib/mesh/own-reading.ts";
import { ownRecordCounted, trunksLanded } from "../../lib/mesh/own-record.ts";
import { waitingFolder } from "../../lib/mesh/waiting.ts";

/** The custom entry a session's log keeps each of its readings as. */
export const OWN_READING_ENTRY = "own-reading";

/**
 * The longest a landing's answer waits on its reading: past it the
 * answer goes without one, since a call that says a landing is never
 * held up by what is told beside it.
 */
const MOST_WAIT_MS = 2_000;

/** How far back what a quest spent is counted. */
const SPENT_WINDOW_MS = 7 * 24 * 60 * 60_000;

/** The share of a reading's wait that the ledger's answer may take. */
const SPENT_SHARE = 0.4;

/** The share of a reading's wait that the node's word of builds may take. */
const BUILT_SHARE = 0.3;

/** How far back a reader looks for a session's last reading. */
const READ_BACK_MS = 7 * 24 * 60 * 60_000;

/** Where a machine keeps what a reading counts, and its record of them. */
export interface ReadingPlaces {
	/** The folder of the machine's record of readings, a file a UTC day. */
	readonly readings: string;
	/** The folder of what each quest proposed (looks/own-changes.ts). */
	readonly ownChanges: string;
	/** The folder of what each quest has waiting on the person. */
	readonly waiting: string;
	/** The quest a session is on, as the quest workflow's record says. */
	questOf(session: string): Promise<string | undefined>;
	/** The folder that holds the folder of `quest`. */
	questsOf(quest: string): Promise<string>;
}

/**
 * Those places, with what a reading at a landing holds its landings
 * against. They are apart from {@link ReadingPlaces} since what else
 * counts a session's record (outgrown.ts, flow.ts) asks no node and no
 * host.
 */
export interface LandingPlaces extends ReadingPlaces {
	/** The folder of what each commit holds of each trunk (looks/trunk-held.ts). */
	readonly trunkHeld: string;
	/**
	 * The machines that say what they are built from, as the node tells
	 * them, or nothing where none answers within `patience` milliseconds.
	 */
	built(patience: number): Promise<readonly BuiltFrom[] | undefined>;
	/** Runs `gh`, which a host is asked through what a build holds of a trunk. */
	readonly gh: RunGh;
}

/** How long `gh` is given to answer what a build holds of a trunk. */
const GH_WAIT_MS = 30_000;

/** Where this machine keeps them, with `gh` as `pi` runs it to ask a host through. */
export function readingPlaces(pi: Pick<ExtensionAPI, "exec">): LandingPlaces {
	return {
		readings: stateDir("readings"),
		ownChanges: ownChangesBeside(stateDir("looks")),
		waiting: waitingFolder(),
		// The folder the spend report's missions keep the same points in
		// (extensions/spend-workflow/reports.ts), so either fills it.
		trunkHeld: stateDir("trunk-held"),
		built: (patience) => machinesRunAt(undefined, patience),
		gh: async (args) =>
			(await pi.exec("gh", [...args], { timeout: GH_WAIT_MS })).stdout,
		questOf: (session) => questRecordedIn(session),
		questsOf: async (quest) => dirname((await questRecordFor(quest)).dir),
	};
}

/**
 * The reading `session` was last said, among its branch's `entries`:
 * the newest entry that keeps one whole and names this session, since
 * a log forked from another's holds that one's.
 */
export function lastReadingIn(
	entries: readonly unknown[],
	session: string,
): ReadingLine | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries[at];
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== OWN_READING_ENTRY
		) {
			continue;
		}
		const line = readingLineFrom(entry.data);
		if (line?.session === session) return line;
	}
	return undefined;
}

/** The line `text` holds, or nothing where it is torn or no reading. */
function lineIn(text: string): ReadingLine | undefined {
	try {
		return readingLineFrom(JSON.parse(text));
	} catch {
		// A torn line is nobody's reading.
		return undefined;
	}
}

/** Whether the day's file in `dir` holds `line`, by its session and time. */
function heldIn(dir: string, line: ReadingLine): boolean {
	let day: string;
	try {
		day = readFileSync(readingsFile(dir, line), "utf8");
	} catch {
		// No file for its day, or one that can't be read: it holds no line
		// that could be found there.
		return false;
	}
	return day.split("\n").some((text) => {
		const kept = lineIn(text);
		return kept?.session === line.session && kept.at === line.at;
	});
}

/**
 * Write the session's last reading, `last`, into this machine's record
 * where the record doesn't hold it, as a session carried here from
 * another machine finds: unchanged, in the file of its own day. Not
 * one older at `now` than a reader looks back. Whether it was written.
 */
export function carryReadingHome(
	dir: string,
	last: ReadingLine | undefined,
	now: number,
): boolean {
	if (last === undefined || now - Date.parse(last.at) > READ_BACK_MS) {
		return false;
	}
	return !heldIn(dir, last) && keepReading(dir, last);
}

/**
 * Ask the host what each of `built` holds of the trunks `quest` landed
 * on, where `places` doesn't keep it yet, and keep what it says
 * (looks/trunk-held.ts). Nothing waits on it: the reading that set it
 * going says what was kept before, and the next one what this found.
 */
export function askWhatBuildsHold(
	places: LandingPlaces,
	built: readonly BuiltFrom[],
	quest: string,
	now: number,
): void {
	if (built.length === 0) return;
	const trunks = trunksLanded(places.ownChanges, quest);
	if (trunks.length === 0) return;
	const asked = built.map((one) =>
		machineAsked(places.trunkHeld, one, trunks, places.gh, now),
	);
	// A host that can't be asked leaves the landing not known, as it was.
	Promise.all(asked).catch(() => undefined);
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A reading to say, and the line it was kept as. */
export interface ReadingSaid {
	readonly line: ReadingLine;
	readonly said: string;
}

/**
 * The reading `session` is said at a landing, at `now`, with `before`
 * the one it was said last: nothing where no count moved since, where
 * the mesh names no address the session signs with, or where the line
 * couldn't be kept in the machine's record, since no reading is said
 * that the record doesn't hold. A session's record that is there and
 * can't be read throws, as its quest's place does where the config
 * can't say it. Nothing is kept once `call.open` is false: the call
 * went on without it, and a line is kept only for a reading said.
 * What the quest spent is asked only where a count moved, and waited
 * on for a share of `wait`, as the node's word of builds is. A landing
 * is held against the points already kept of those builds; what isn't
 * kept is asked of the host for the reading after.
 */
async function readingCounted(
	places: LandingPlaces,
	bus: Bus,
	session: string,
	before: ReadingLine | undefined,
	now: number,
	call: { readonly open: boolean },
	wait: number,
): Promise<ReadingSaid | undefined> {
	const mesh = askOwnOnMesh(bus, session);
	if (mesh === undefined) return undefined;
	const [quest, built = []] = await Promise.all([
		places.questOf(session),
		// A node that can't be asked says no build, as one that is silent.
		places.built(wait * BUILT_SHARE).catch(() => undefined),
	]);
	const counted = ownRecordCounted(
		{
			quests: quest === undefined ? "" : await places.questsOf(quest),
			ownChanges: places.ownChanges,
			waiting: places.waiting,
		},
		quest,
		mesh,
		{ trunkHeld: places.trunkHeld, built },
	);
	if (quest !== undefined) askWhatBuildsHold(places, built, quest, now);
	const said = { session, cell: mesh.cell, at: now, when: "landing" } as const;
	const moved = readingLine(counted, said);
	if (moved === undefined || !countsMoved(before, moved)) return undefined;
	const spent =
		quest === undefined
			? undefined
			: await askQuestSpent(
					bus,
					quest,
					now - SPENT_WINDOW_MS,
					wait * SPENT_SHARE,
				);
	const reading = spent === undefined ? counted : { ...counted, spent };
	const line = readingLine(reading, said);
	if (line === undefined) return undefined;
	if (!call.open || !keepReading(places.readings, line)) return undefined;
	return { line, said: ownReadingSaid(reading) };
}

/**
 * The reading `session` is said at a landing ({@link readingCounted}),
 * or nothing where it isn't counted within `wait` milliseconds: the
 * call's answer goes without it, and what is counted later is neither
 * said nor kept. Only a wait is bounded so; a file's read that stalls
 * holds the call as any read of the session's does.
 */
export async function readingAtLanding(
	places: LandingPlaces,
	bus: Bus,
	session: string,
	before: ReadingLine | undefined,
	now: number,
	wait: number = MOST_WAIT_MS,
): Promise<ReadingSaid | undefined> {
	const call = { open: true };
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<undefined>((resolve) => {
		timer = setTimeout(() => resolve(undefined), wait);
	});
	const counted = readingCounted(places, bus, session, before, now, call, wait);
	// A count that fails after the call went on is nobody's to hear; one
	// that fails in time is still thrown by the race below.
	counted.catch(() => undefined);
	try {
		return await Promise.race([counted, late]);
	} finally {
		call.open = false;
		clearTimeout(timer);
	}
}
