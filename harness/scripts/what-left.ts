/**
 * What each mycelium node on this machine answered when asked whether
 * a session, or its words, may leave the machine, for one UTC day.
 *
 * Nothing of the person's own leaves their machines, and a node keeps
 * sessions that are no work of its realm. So the node asks one judge
 * on each road a session's words or the session itself leave by, and
 * keeps each answer as a line of a day's file in the folder `leaves`
 * of its state (mycelium's `protocol/what-is-kept.md`). On 16 December
 * 2026 those lines were read only by a cell on the machine asked to,
 * a turn each. This counts them each morning, by realm, road and
 * answer, so the day's refusals are read where they were made and
 * nobody keeps the count.
 *
 * A line says when, the road, the session's id and the answer, and
 * for a typed line its message's id. Only the road and the answer are
 * read, each taken only where it is a word this file lists, and any
 * other line is counted as unread and never printed. No session's id
 * and no word a session wrote is in the section.
 *
 * The node of the machine's first realm keeps its state in
 * mycelium's own state folder and names its realm in the file `realm`
 * there; each other realm's node keeps its own under that folder, by
 * its realm's name.
 *
 * The work realm's rows are offered to the folder of counts a run from
 * another machine may read (`counts-shared.ts`), as numbers beside
 * words of this file's lists.
 *
 * It is a section of the daily measure, for the last whole UTC day.
 * Run by hand it prints the same:
 *
 *   node scripts/what-left.ts [--day YYYY-MM-DD]
 */

import { readdirSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { isRecord } from "../lib/internal/record.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";

/** The section's name in the folder of counts. */
export const LEFT_COUNT = "judge-answers";

/** The realm whose rows another machine's run may read. */
const SHARED_REALM = "work";

/**
 * The roads the judge is asked on, as a day's file names them. The
 * last is no word a session wrote: that the person typed to it, told
 * to a machine made to work whose session senses it.
 */
export const ROADS = [
	"entries",
	"carry",
	"typed-line",
	"run",
	"sense",
] as const;

/** The judge's answers, as a day's file names them: the two that let go first. */
export const ANSWERS = [
	"may-leave",
	"persons-word",
	"no-quest",
	"no-store",
	"not-shown",
	"kept-home",
	"another-realm",
] as const;

/** How many of {@link ANSWERS}, from the first, let a session or its words leave. */
const LET_GO = 2;

/** How each answer heads its column. */
const HEADS: Readonly<Record<(typeof ANSWERS)[number], string>> = {
	"may-leave": "Let leave",
	"persons-word": "By the person's word",
	"no-quest": "On no hypha",
	"no-store": "No store",
	"not-shown": "Not shown work",
	"kept-home": "Kept home",
	"another-realm": "Of another realm",
};

/** A realm's name, as a node's folder or its file says it. */
const A_REALM = /^[a-z][a-z0-9-]{0,31}$/;

/** A day, with no time of day. */
const A_DAY = /^\d{4}-\d{2}-\d{2}$/;

/** One realm's node, and what its day's file held. */
export interface RealmLeft {
	readonly realm: string;
	/** Each road's count by answer, or undefined where it kept no file for the day. */
	readonly roads: ReadonlyMap<string, ReadonlyMap<string, number>> | undefined;
	/** The lines of its file that say no road and answer this file lists. */
	readonly unread: number;
}

/** Whether `word` is one of `listed`. */
function among(listed: readonly string[], word: unknown): word is string {
	return typeof word === "string" && listed.includes(word);
}

/**
 * The answers among `lines`, a day's file, by road and then answer,
 * with how many lines said no road and answer listed here.
 */
export function answersOf(lines: string): {
	roads: Map<string, Map<string, number>>;
	unread: number;
} {
	const roads = new Map<string, Map<string, number>>();
	let unread = 0;
	for (const line of lines.split("\n")) {
		if (line.trim() === "") continue;
		let said: unknown;
		try {
			said = JSON.parse(line);
		} catch {
			said = undefined;
		}
		const road = isRecord(said) ? said.road : undefined;
		const answer = isRecord(said) ? said.answer : undefined;
		if (!among(ROADS, road) || !among(ANSWERS, answer)) {
			unread += 1;
			continue;
		}
		const by = roads.get(road) ?? new Map<string, number>();
		by.set(answer, (by.get(answer) ?? 0) + 1);
		roads.set(road, by);
	}
	return { roads, unread };
}

/** The sum of `by` over `answers`. */
function sum(
	by: ReadonlyMap<string, number> | undefined,
	answers: readonly string[],
): number {
	return answers.reduce((all, answer) => all + (by?.get(answer) ?? 0), 0);
}

/** The section, as the measure's report holds it, for `day`. */
export function formatLeft(reads: readonly RealmLeft[], day: string): string {
	const lines = [`## What the Judge Let Leave This Machine, on ${day}`, ""];
	const kept = reads.filter((read) => read.roads !== undefined);
	if (reads.length === 0) {
		lines.push(
			"No mycelium node here keeps a record of what its judge answered.",
			"",
		);
	} else if (kept.length > 0) {
		const all = kept.flatMap((read) => [...(read.roads?.values() ?? [])]);
		const went = all.reduce(
			(n, by) => n + sum(by, ANSWERS.slice(0, LET_GO)),
			0,
		);
		const stayed = all.reduce((n, by) => n + sum(by, ANSWERS.slice(LET_GO)), 0);
		lines.push(
			`The judge of what leaves a machine gave ${went + stayed} answers here: ${went} let a session or its words leave, and ${stayed} kept them on this machine.`,
			"",
			`| Realm | Road | ${ANSWERS.map((answer) => HEADS[answer]).join(" | ")} |`,
			`|---|---|${ANSWERS.map(() => "---:").join("|")}|`,
		);
		for (const read of kept) {
			for (const road of ROADS) {
				const by = read.roads?.get(road);
				if (by === undefined) continue;
				const counts = ANSWERS.map((answer) => by.get(answer) ?? 0);
				lines.push(`| ${read.realm} | ${road} | ${counts.join(" | ")} |`);
			}
		}
		lines.push("");
	}
	for (const read of reads) {
		if (read.roads === undefined) {
			lines.push(
				`The node of ${read.realm} kept no line that day: its judge was asked nothing, or it ran a build from before the road asked.`,
				"",
			);
		} else if (read.unread > 0) {
			lines.push(
				`The node of ${read.realm} kept ${read.unread} lines that say no road and answer read here, counted nowhere above.`,
				"",
			);
		}
	}
	lines.push(
		"Known wrong: an answer is kept once a day for each road, session and answer, and for a typed line once for each message, so a count is of those and not of how often the judge was asked; a node that started again within the day may keep one twice; a day's file stops at 1 MiB; only the roads the judge is asked on are here, a read across machines, a carry and a typed line sent on as a need, so a session's plain messages, its presence and what its runs answer leave unseen by this; what a refused session did next is not read.",
		"",
	);
	return lines.join("\n");
}

/** Mycelium's own state folder on this machine. */
function myceliumState(): string {
	const state =
		process.env.XDG_STATE_HOME || join(homedir(), ".local", "state");
	return join(state, "mycelium");
}

/**
 * The folder `leaves` of each realm's node under `state`, by realm:
 * the first realm's, named by the file `realm`, and each other's in
 * the folder of its name. A realm with no such folder is one whose
 * node never kept an answer, and is not listed.
 */
export function nodesUnder(state: string): Map<string, string> {
	const nodes = new Map<string, string>();
	const holds = (dir: string): boolean => {
		try {
			readdirSync(dir);
			return true;
		} catch {
			return false;
		}
	};
	let first = "";
	try {
		first = readFileSync(join(state, "realm"), "utf8").trim();
	} catch {
		// No node has run here yet.
	}
	if (A_REALM.test(first) && holds(join(state, "leaves"))) {
		nodes.set(first, join(state, "leaves"));
	}
	let names: string[] = [];
	try {
		names = readdirSync(state);
	} catch {
		// No folder is a machine no node has run on.
	}
	for (const name of names.sort()) {
		const leaves = join(state, name, "leaves");
		if (A_REALM.test(name) && !nodes.has(name) && holds(leaves)) {
			nodes.set(name, leaves);
		}
	}
	return nodes;
}

/** The day's file in `folder`, or undefined where it holds none. */
function dayIn(folder: string, day: string): string | undefined {
	try {
		return readFileSync(join(folder, `${day}.jsonl`), "utf8");
	} catch {
		return undefined;
	}
}

/** What each of `nodes` kept for `day`, in the order of their realms. */
export function leftOn(
	day: string,
	nodes: ReadonlyMap<string, string>,
): RealmLeft[] {
	return [...nodes].map(([realm, folder]): RealmLeft => {
		const lines = A_DAY.test(day) ? dayIn(folder, day) : undefined;
		if (lines === undefined) return { realm, roads: undefined, unread: 0 };
		return { realm, ...answersOf(lines) };
	});
}

/**
 * The work realm's rows of `reads` for the folder of counts: a road,
 * an answer and how many, or why none is offered.
 */
export function leftCounted(
	reads: readonly RealmLeft[],
	day: string,
): Counted | LeftOut {
	const work = reads.find((read) => read.realm === SHARED_REALM);
	if (work === undefined) {
		return { name: LEFT_COUNT, leftOut: "no work realm's node keeps it here" };
	}
	const rows: Record<string, string | number>[] = [];
	for (const road of ROADS) {
		for (const answer of ANSWERS) {
			const count = work.roads?.get(road)?.get(answer) ?? 0;
			if (count > 0) rows.push({ road, answer, count });
		}
	}
	rows.push({ road: "unread", count: work.unread });
	return { name: LEFT_COUNT, day, rows };
}

/**
 * The section for `day` and what it offers the folder of counts, read
 * from this machine's nodes under `state`.
 */
export function leftOfDay(
	day: string,
	state: string = myceliumState(),
): { section: string; counted: Counted | LeftOut } {
	const reads = leftOn(day, nodesUnder(state));
	return { section: formatLeft(reads, day), counted: leftCounted(reads, day) };
}

if (import.meta.main) {
	const args = process.argv.slice(2);
	const day =
		args[0] === "--day" && args[1] !== undefined
			? args[1]
			: new Date(Date.now() - 86_400_000).toISOString().slice(0, 10);
	process.stdout.write(leftOfDay(day).section);
}
