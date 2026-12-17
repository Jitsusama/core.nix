/**
 * Context found through the network on one UTC day, against the
 * context questions cells still put to a hub, counted from what this
 * machine's mesh keeps.
 *
 * A cell that lacks context (who holds a thing, why it is so, where it
 * stands) can find it by the records cells leave (`mesh_recall`, and a
 * need no live cell holds or one word alone found a cell for,
 * lib/mesh/recall-kept.ts), or ask a cell it
 * already knows: its orchestrator, the person's steward, or whichever
 * cell everyone asks. The first leaves a line in the day's recalls;
 * the second is a question on the mesh. This holds the two against
 * each other, so a day shows whether context is found in the network
 * or still asked of a hub, with no cell keeping the count.
 *
 * A question is taken as asking for context by its words, tried
 * against a few cues in order, a yes or an errand first so neither
 * passes for context. Context is who holds a thing and why it is so,
 * which a record or the network can say. How a thing stands now is
 * counted apart as state: only the cell that holds it can say that,
 * so asking that cell is no question a record would have spared. Read
 * by hand on 16 December 2026, 189 of 300 questions one machine had
 * counted as context put to a hub asked for state. It is rough: a cue is a phrase cells happen to
 * use, and a question that asks in other words counts as neither. A
 * hub is a cell above the asker by what the asker's presence says
 * (its orchestrator, the person's steward), or one that five or more
 * cells put a question to by address that day.
 *
 * Only counts and addresses are printed, never a message's words.
 *
 * It is a section of the daily measure, for the last whole UTC day.
 * Run by hand it prints the same:
 *
 *   node scripts/context-count.ts [--day YYYY-MM-DD]
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import { isAddress } from "../lib/mesh/address.ts";
import type { Message } from "../lib/mesh/message.ts";
import { readMessage } from "../lib/mesh/message-file.ts";
import { needsFile } from "../lib/mesh/need-route.ts";
import { rolesSaid } from "../lib/mesh/presence-roles.ts";
import { type RecallKept, recallsFile } from "../lib/mesh/recall-kept.ts";
import { dayOf, stampedAt } from "../lib/mesh/transport.ts";

/** What a question asks for, by its words. */
export type Asks = "yes" | "errand" | "context" | "state" | "other";

/**
 * The cues, tried in order, the first that matches naming the kind. A
 * yes (a ruling, a review, a go) and an errand (a read or a run only
 * the asked cell's machine can do) come first: neither is cured by a
 * record, so neither may pass for context.
 */
const CUES: readonly (readonly [Asks, RegExp])[] = [
	[
		"yes",
		/\b(your yes|yes by sha|may i\b|your ruling|rule on|your go\b|approve|your review|review of|your read of|will (you|the desk) take|do you take|hold anything against)/i,
	],
	[
		"errand",
		/\b(please (run|read|lay|carry|cut|build)|(run|read|lay|cut|build) (it|this|that|these|one|the \w+) (at|on) (home|the laptop|your machine)|(run|read) at home|carry (it|this|the)|from home's)/i,
	],
	[
		"context",
		/\b(who (holds|owns|has|works|carries|decided|ruled)|do you hold|is (this|it) yours|which (cell|session)|whose (is|are)|anyone (hold|work))/i,
	],
	[
		"context",
		/\b(why (is|was|did|does|do|are|were)|what (was|were) tried|what became of|what did he (say|type|ask)|his (words|lines?)|word for word|what he (said|typed|asked|meant)|how come|history of|was it ever|did (we|you|anyone) (ever|already))/i,
	],
	[
		"state",
		/\b(how many|how long|where it stands|what stands|is it (live|merged|laid|done)|whether|which (machine|head|commit|branch|version)|from your record|by your read|what (is|are) the|do you (know|have|see))/i,
	],
];

/**
 * What a question's `text` asks: its sentences that end in a question
 * mark, another's quoted words left out, or the whole of it where it
 * has none. A question on the mesh is a report that ends in what it
 * asks, and a cue read over the report counts what it tells: on 16
 * December, of 191 questions one machine took as context put to a
 * hub, 77 said the cue only in what they told or quoted.
 */
function askedIn(text: string): string {
	const own = text.replace(/«[^»]*»|⟦[^⟧]*⟧|"[^"\n]*"/gu, " ");
	const asked = [...own.matchAll(/[^.?!\n]*\?/gu)].map((found) => found[0]);
	return asked.length === 0 ? text : asked.join(" ");
}

/** What `text` asks for, by the first cue what it asks says. */
export function asksFor(text: string): Asks {
	const asked = askedIn(text);
	return CUES.find(([, cue]) => cue.test(asked))?.[0] ?? "other";
}

/** A need as its day's file keeps it, as far as this counts it. */
export interface NeedCounted {
	/** Whether a live cell was found for it. */
	readonly found: boolean;
	/** How many of its words found that cell. */
	readonly words: number;
}

/** What a day's mesh holds, as this counts it. */
export interface ContextDay {
	/** Every message of the day and after it, so a late answer is seen. */
	readonly messages: readonly Message[];
	/** The cells above each cell by its own presence, by address. */
	readonly above: ReadonlyMap<string, readonly string[]>;
	readonly needs: readonly NeedCounted[];
	readonly recalls: readonly RecallKept[];
}

/** A day's count. */
export interface ContextCount {
	/** Questions put on the day. */
	readonly questions: number;
	/** Those asking for context, by their words. */
	readonly context: number;
	/** Context questions put to a hub, and how they were answered. */
	readonly toHub: number;
	readonly answered: number;
	/** Half of those answered were within this many seconds. */
	readonly half?: number;
	/** Errands put to a hub: not context, said so they are not taken for it. */
	readonly errands: number;
	/** How a thing stands now, asked of a hub: said apart, as errands are. */
	readonly state: number;
	/** The hubs asked most for context, most first, at most five. */
	readonly asked: readonly (readonly [string, number])[];
	readonly needs: number;
	readonly needsFound: number;
	/** Needs that found their cell by one shared word alone. */
	readonly needsByOneWord: number;
	/** Recalls said, and askings once a retry within ten minutes is one. */
	readonly recallsSaid: number;
	readonly recalls: number;
	readonly recallsByNeed: number;
	/** Askings a record held: context found through the network. */
	readonly held: number;
	/** Of those, held only by records of cells that had ended. */
	readonly heldByEnded: number;
	/** Of those, the asker then asked a cell the recall named. */
	readonly thenAsked: number;
	/** Half of those were answered within this many seconds of the recall. */
	readonly thenHalf?: number;
}

/** How many cells must ask a cell by address in a day for it to be a hub by use. */
export const HUB_ASKERS = 5;
/** A recall said again by the same cell in the same words within this is one asking. */
const RETRY_MS = 10 * 60_000;
/** How long after a recall a question to a cell it named still follows from it. */
const FOLLOWS_MS = 30 * 60_000;

/** The middle of `values`, the lower of two, or nothing for none. */
function half(values: readonly number[]): number | undefined {
	const sorted = [...values].sort((a, b) => a - b);
	return sorted[Math.floor((sorted.length - 1) / 2)];
}

/** The cells a message was put to by address. */
function putTo(message: Message): string[] {
	return message.to.flatMap((to) =>
		to.startsWith("@") && isAddress(to.slice(1)) ? [to.slice(1)] : [],
	);
}

/** When the first cell other than its asker answered `question`, if one did. */
function answeredAt(
	question: Message,
	answers: ReadonlyMap<string, readonly Message[]>,
): number | undefined {
	const times = (answers.get(question.id) ?? [])
		.filter((answer) => answer.from !== question.from)
		.flatMap((answer) => stampedAt(answer.id) ?? []);
	return times.length > 0 ? Math.min(...times) : undefined;
}

/** The recalls of a day, a retry within ten minutes folded into its first. */
function askings(recalls: readonly RecallKept[]): RecallKept[] {
	const last = new Map<string, number>();
	return [...recalls]
		.sort((a, b) => a.at - b.at)
		.filter((one) => {
			const key = `${one.asker} ${[...one.words].sort().join(" ")}`;
			const before = last.get(key);
			last.set(key, one.at);
			return before === undefined || one.at - before > RETRY_MS;
		});
}

/** Count `day` from what `held` says of it. */
export function countContext(day: string, held: ContextDay): ContextCount {
	const answers = new Map<string, Message[]>();
	for (const one of held.messages) {
		if (one.re === undefined) continue;
		answers.set(one.re, [...(answers.get(one.re) ?? []), one]);
	}
	const questions = held.messages.filter(
		(one) => one.intent === "question" && dayOf(one.id) === day,
	);
	const askers = new Map<string, Set<string>>();
	for (const question of questions) {
		for (const to of putTo(question)) {
			askers.set(to, (askers.get(to) ?? new Set()).add(question.from));
		}
	}
	const hubs = (question: Message): string[] =>
		putTo(question).filter(
			(to) =>
				(held.above.get(question.from) ?? []).includes(to) ||
				(askers.get(to)?.size ?? 0) >= HUB_ASKERS,
		);
	const context = questions.filter((one) => asksFor(one.text) === "context");
	const toHub = context.filter((one) => hubs(one).length > 0);
	const waits = toHub.flatMap((one) => {
		const at = answeredAt(one, answers);
		const asked = stampedAt(one.id);
		return at === undefined || asked === undefined ? [] : [(at - asked) / 1000];
	});
	const tally = new Map<string, number>();
	for (const hub of toHub.flatMap(hubs)) {
		tally.set(hub, (tally.get(hub) ?? 0) + 1);
	}
	const once = askings(held.recalls);
	const found = once.filter((one) => one.found.length > 0);
	const followed = found.flatMap((one) => {
		const named = new Set(one.found.flatMap((record) => record.cells));
		const next = questions.find((question) => {
			const gap = (stampedAt(question.id) ?? 0) - one.at;
			return (
				question.from === one.asker &&
				gap >= 0 &&
				gap <= FOLLOWS_MS &&
				putTo(question).some((to) => named.has(to))
			);
		});
		if (next === undefined) return [];
		const at = answeredAt(next, answers);
		return [at === undefined ? undefined : (at - one.at) / 1000];
	});
	const answeredHalf = half(waits);
	const thenHalf = half(followed.flatMap((wait) => wait ?? []));
	return {
		questions: questions.length,
		context: context.length,
		toHub: toHub.length,
		answered: waits.length,
		...(answeredHalf === undefined ? {} : { half: Math.round(answeredHalf) }),
		errands: questions.filter(
			(one) => asksFor(one.text) === "errand" && hubs(one).length > 0,
		).length,
		state: questions.filter(
			(one) => asksFor(one.text) === "state" && hubs(one).length > 0,
		).length,
		asked: [...tally.entries()]
			.sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
			.slice(0, 5),
		needs: held.needs.length,
		needsFound: held.needs.filter((one) => one.found).length,
		needsByOneWord: held.needs.filter((one) => one.found && one.words === 1)
			.length,
		recallsSaid: held.recalls.length,
		recalls: once.length,
		recallsByNeed: once.filter((one) => one.by === "need").length,
		held: found.length,
		heldByEnded: found.filter((one) =>
			one.found.every((record) => record.cells.length === 0),
		).length,
		thenAsked: followed.length,
		...(thenHalf === undefined ? {} : { thenHalf: Math.round(thenHalf) }),
	};
}

/** The section saying `day`'s `count`. */
export function formatContext(day: string, count: ContextCount): string {
	const within = (seconds: number | undefined): string =>
		seconds === undefined ? "" : `, half within ${seconds} s`;
	const asked =
		count.asked.length === 0
			? ""
			: ` The hubs asked most: ${count.asked.map(([hub, times]) => `${hub} ${times}`).join(", ")}.`;
	return [
		"## Context Found Through the Network",
		"",
		`On ${day} UTC, by what this machine's mesh keeps: context found through the network ${count.held} against context questions put to a hub ${count.toHub}.`,
		"",
		`Questions put: ${count.questions}, ${count.context} of them asking for context by their words. To a hub: ${count.toHub}, answered ${count.answered}${within(count.half)}; errands put to a hub, which are not context: ${count.errands}; how a thing stands now, asked of a hub, which only the cell that holds it can say: ${count.state}.${asked}`,
		"",
		`Needs put to the network: ${count.needs}; a live cell was found for ${count.needsFound}, ${count.needsByOneWord} of them by one shared word alone; lost ${count.needs - count.needsFound}.`,
		"",
		`Recalls: ${count.recalls} askings of ${count.recallsSaid} said, ${count.recallsByNeed} by a need (lost, or sent by one word alone); a record held ${count.held}, ${count.heldByEnded} of them only in what ended cells left; the asker then asked a cell it named ${count.thenAsked}${within(count.thenHalf)} of the recall; no record held ${count.recalls - count.held}.`,
		"",
		`Known wrong: one machine's mesh, which keeps what its own cells sent and heard. Context is told by a few cues in what a question asks, so it counts some that ask for no context and misses those asked otherwise. A hub is a cell above the asker by the asker's presence as it stands now, or one that ${HUB_ASKERS} or more cells asked by address that day. A record that held a need's words is counted as found whether or not it answered it.`,
		"",
	].join("\n");
}

/** Each line of the JSON-lines file at `path` that parses, or none where it is missing. */
function linesOf(path: string): unknown[] {
	let text: string;
	try {
		text = readFileSync(path, "utf8");
	} catch {
		return [];
	}
	return text.split("\n").flatMap((line) => {
		try {
			return line.trim() === "" ? [] : [JSON.parse(line) as unknown];
		} catch {
			return [];
		}
	});
}

/** The names in `folder`, or none where it is missing. */
function namesIn(folder: string): string[] {
	try {
		return readdirSync(folder);
	} catch {
		return [];
	}
}

/** Every message `folder` keeps that was stamped on `day` or after it. */
function messagesFrom(folder: string, day: string): Message[] {
	const paths = namesIn(folder).flatMap((name) => {
		if (name.endsWith(".json")) {
			return (dayOf(name) ?? "") >= day ? [join(folder, name)] : [];
		}
		if (!/^\d{4}-\d{2}-\d{2}$/.test(name) || name < day) return [];
		return namesIn(join(folder, name))
			.filter((file) => file.endsWith(".json"))
			.map((file) => join(folder, name, file));
	});
	return paths.flatMap((path) => readMessage(path) ?? []);
}

/** The cells above each cell, by the presences `folder` keeps. */
function aboveFrom(folder: string): Map<string, string[]> {
	const above = new Map<string, string[]>();
	for (const name of namesIn(folder)) {
		let said: unknown;
		try {
			said = JSON.parse(readFileSync(join(folder, name), "utf8"));
		} catch {
			continue;
		}
		if (!isRecord(said) || !Array.isArray(said.addresses)) continue;
		const roles = rolesSaid(said);
		const over = [roles.orchestratedBy, roles.stewardedBy].flatMap(
			(one) => one ?? [],
		);
		for (const address of said.addresses) {
			if (typeof address === "string" && isAddress(address)) {
				above.set(address, over);
			}
		}
	}
	return above;
}

/** A recall as its day's file keeps it, or nothing for a line out of shape. */
function recallFrom(said: unknown): RecallKept | undefined {
	if (!isRecord(said) || typeof said.asker !== "string") return undefined;
	if (typeof said.at !== "number" || !Array.isArray(said.found))
		return undefined;
	const words = Array.isArray(said.words) ? said.words : [];
	return {
		asker: said.asker,
		at: said.at,
		words: words.filter((word): word is string => typeof word === "string"),
		found: said.found.flatMap((record) =>
			isRecord(record) && typeof record.hypha === "string"
				? [
						{
							hypha: record.hypha,
							cells: Array.isArray(record.cells)
								? record.cells.filter(
										(cell): cell is string => typeof cell === "string",
									)
								: [],
						},
					]
				: [],
		),
		read: typeof said.read === "number" ? said.read : 0,
		by: said.by === "need" ? "need" : "recall",
	};
}

/** What the mesh folder `mesh` holds of `day`. */
export function contextDay(mesh: string, day: string): ContextDay {
	const at = Date.parse(day);
	return {
		messages: messagesFrom(join(mesh, "messages"), day),
		above: aboveFrom(join(mesh, "presence")),
		needs: linesOf(needsFile(mesh, at)).flatMap((said) =>
			isRecord(said)
				? [
						{
							found: typeof said.fit === "string",
							words: Array.isArray(said.by) ? said.by.length : 0,
						},
					]
				: [],
		),
		recalls: linesOf(recallsFile(mesh, at)).flatMap(
			(said) => recallFrom(said) ?? [],
		),
	};
}

/**
 * What this machine's mesh says of `day`, as a section of the measure.
 * A count that throws says so in the section's place: a day's report
 * is worth more than one section of it.
 */
export function contextSection(
	day: string,
	mesh: string = stateDir("mesh-workflow"),
): string {
	try {
		return formatContext(day, countContext(day, contextDay(mesh, day)));
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `## Context Found Through the Network\n\nNot counted for ${day}: ${why}\n`;
	}
}

const DAY_MS = 86_400_000;
const USAGE = "Usage: node scripts/context-count.ts [--day YYYY-MM-DD]";

if (import.meta.main) {
	const [option, day, ...rest] = process.argv.slice(2);
	const asked = option === "--day" && /^\d{4}-\d{2}-\d{2}$/.test(day ?? "");
	if ((option !== undefined && !asked) || rest.length > 0) {
		console.error(USAGE);
		process.exit(2);
	}
	process.stdout.write(
		contextSection(
			day ?? new Date(Date.now() - DAY_MS).toISOString().slice(0, 10),
		),
	);
}
