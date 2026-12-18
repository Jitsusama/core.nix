/**
 * What the most-addressed cells were sent on a UTC day, sorted by what
 * it asks of them, and how much of the day's talk a program wrote.
 *
 * A web's talk runs through a few cells when those cells do by hand
 * what any cell could do for itself: gate a head, lay a run, read a
 * file at home. On 17 December 2026 three in five of a day's 75,240
 * messages were to or from five addresses, and one in five was a
 * program's line saying a run was taken or had ended. Which rounds to
 * turn into programs was read by a cell on the person's machine, a
 * turn each time, since a run asked from another machine reads none of
 * the mesh. This counts it each morning, so the day is read where the
 * messages are and nobody is asked.
 *
 * Each message that names a cell falls in one kind, by its intent, how
 * many it was put to and its words:
 *
 * - news: it reports and asks nothing, as a landing said to many.
 * - errand: it asks for a round a program could do with no judgement
 *   (gate or lay a head, merge on green, read or run something on a
 *   machine), or feeds one: the sha, the known wrongs, a run's end.
 * - ruling: it asks for a yes, a ruling, a grant or a how.
 * - question: a question that is none of those.
 * - other: a line no pattern here reads.
 *
 * The sort is by patterns over the words, so a count is a reading:
 * `other` and `question` hold what the patterns miss. No word of a
 * message is printed or offered, only cells' addresses, counts and the
 * names this file gives a program's lines.
 *
 * The rows are offered to the folder of counts a run from another
 * machine may read (`counts-shared.ts`), where this machine's mesh is
 * the work realm's.
 *
 * It is a section of the daily measure, for the last whole UTC day.
 * Run by hand it prints the same:
 *
 *   node scripts/talk-sorted.ts [--day YYYY-MM-DD] [--top N]
 */

import { join } from "node:path";
import { sessionRealm } from "../lib/internal/machine/realm.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { type Said, saidOn, talkShare } from "./cell-load.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";
import { nodesRealm } from "./runs-by-pair.ts";

/** The section's name in the folder of counts. */
export const TALK_COUNT = "talk-sorted";

/** The kinds a message to a cell falls in, in the order they are said. */
export const KINDS = ["news", "errand", "ruling", "question", "other"] as const;

/** One of {@link KINDS}. */
export type Kind = (typeof KINDS)[number];

/** How many of the most-addressed cells a day's section lists. */
const MOST_ADDRESSED = 8;

/** How far into a line the words that say what it is are looked for. */
const OPENING = 400;

/** From how many addressees a line that asks nothing is news to each. */
const TO_MANY = 3;

const HOURS = 24;
const PERCENT = 100;

/** What the mesh puts before a line said on another machine. */
const SAID_ON = /^\[said on [^\]]*\]\s*/;

/** What a program puts before a line it says under a session's name. */
const BY_A_PROGRAM = /^\[By a program[^\]]*\]\s*/;

/**
 * A round's words. They are tried before a yes's, since a request to
 * gate a head often carries somebody's yes beside it.
 */
const ERRAND = new RegExp(
	[
		"please gate|will you gate|gate (it|this|core)|asks? the (harness's )?gate",
		"holds the harness's gate|\\bto your desk\\b|for your desk\\b",
		"will you lay|please lay|lay it\\b|\\blay ordered\\b|lays? core#",
		"will you merge|please merge|merge it\\b|merge on (green|the push)",
		"new whole sha|whole sha\\b.*\\bis\\b|head (has )?moved|mended head",
		"in place of [0-9a-f]{12,}|forty hex|known wrongs?,? worst first",
		"the (two|three) owed|hand note|handed by the program",
		"\\brc=\\d+\\b.*\\bended?\\b|ended rc=|\\bEND(ED)? \\d{4}-\\d\\d-\\d\\d",
		"please (read|run|restart|start|stop|free|switch|update|take)\\b",
		"will you (read|run|restart|start|stop|free|switch|update|take)\\b",
		"read as root|at home\\b.*\\b(read|run)|(read|run)\\b.*\\bat home\\b",
		"\\bspent: |i lay nothing more|a ref gone|is deleted from origin",
	].join("|"),
	"i",
);

/** The words of a line that wants a yes, a ruling, a grant or a how. */
const RULING = new RegExp(
	[
		"\\byour yes\\b|\\ba yes\\b|\\bsay yes\\b|do you (rule|agree|object)",
		"say if you object|\\bruling\\b|\\brule on\\b|will you rule",
		"\\bmay i\\b|\\bmay we\\b|is it (mine|yours|right)|\\bgrant\\b",
		"who (holds|owns|has)\\b|whose (is|ground)|which (of|road|one) ",
		"how (do|does|should|shall) (i|a cell|we)\\b|should i\\b|shall i\\b",
		"before i build",
	].join("|"),
	"i",
);

/** The words of a line that reports a landing or agrees, and asks nothing. */
const NEWS = new RegExp(
	[
		"a merge, not a delivery|\\blanded\\b|landing line|\\bmerged (as|at)\\b",
		"is main's [0-9a-f]{8,}|nothing in (your|those) lines is other than",
		"no answer owed|\\blive on\\b|a piece (gone )?live|said once",
	].join("|"),
	"i",
);

/** A line that only says it was read. */
const READ = /^(read|yes|ok|thanks|noted|understood)[.! ]*$/i;

/** A session's address, as a sender: a program's name holds other marks. */
const A_SENDER = /^[0-9A-Z]{6,8}$/;

/** An address the folder of counts holds as it stands. */
const SIX = /^[0-9A-Z]{6}$/;

/** The openings of a line a program wrote under a session's name. */
const PROGRAMS_OPENING = new RegExp(
	[
		"^\\[By a program|^[0-9A-Z]{6,8}'s (mover|program|teller|waiter|hourly)\\b",
		"^[0-9A-Z]{6,8}'s (stall teller|disk watch|pass-on script)\\b",
		"^From [0-9A-Z]{6,8} \\(its message [0-9a-f]{6,10}\\), word for word",
		"^You are told this as the cell|^A lane you started or own has sat idle",
		"a worker given QEST-\\S+ only to read",
	].join("|"),
);

/** What closes the note the mesh itself says of a landing. */
const MESHS_NOTE = "Said by the mesh; feedback to";

/**
 * A program's lines by what each tells, the first that reads a line
 * naming it: a run taken from an asker's inbox and started, a run
 * that was not placed, another cell's line passed on word for word, a
 * slow room, a full disk, a program's answer to named cells, a run's
 * end, a lane that sat idle, where a cell asked for now stands, and
 * how many asks wait on the cell elsewhere.
 */
const LINES: readonly (readonly [string, RegExp])[] = [
	["run-taken", /^[0-9A-Z]{6,8}'s mover\b.{0,80}\bis taken from\b/],
	[
		"run-not-placed",
		/^[0-9A-Z]{6,8}'s mover\b.{0,80}\bstop file st(ands|ood)\b/,
	],
	[
		"passed-on",
		/^(From [0-9A-Z]{6,8} \(its message|[0-9A-Z]{6,8}'s pass-on script)\b/,
	],
	["stall", /^[0-9A-Z]{6,8}'s stall teller\b/],
	["disk-watch", /^[0-9A-Z]{6,8}'s disk watch\b/],
	["program-to-cell", /^[0-9A-Z]{6,8}'s program to [0-9A-Z]{6,8}\b/],
	["run-ended", /^[0-9A-Z]{6,8}'s program\b.{0,120}\bended\b/],
	["lane-idle", /^(A lane|\d+ lanes) you started or own ha(s|ve) sat idle/],
	["stands-as", /^\S+ stands on \S+ as the cell you\b/],
	["asked-of-you", /^(slack|reviews): \d+ asked of you\b/],
];

/** The name a program's line has where none of {@link LINES} reads it. */
const OTHER_LINE = "other-line";

/** The name of the mesh's own note of a landing. */
const LANDING_NOTE = "landing-note";

/** A line's words as its writer wrote them, the mesh's opening off. */
const wordsOf = (said: Said): string => said.text.replace(SAID_ON, "");

/** Whether a program wrote the line, by its sender's name or its opening. */
function byProgram(said: Said): boolean {
	if (!A_SENDER.test(said.from)) return true;
	const words = wordsOf(said);
	return (
		PROGRAMS_OPENING.test(words.slice(0, OPENING)) || words.includes(MESHS_NOTE)
	);
}

/**
 * The name of what a program's line tells, or undefined for a line a
 * session wrote.
 */
export function lineOf(said: Said): string | undefined {
	if (!byProgram(said)) return undefined;
	const words = wordsOf(said);
	if (words.includes(MESHS_NOTE)) return LANDING_NOTE;
	const opening = words.replace(BY_A_PROGRAM, "").slice(0, OPENING);
	return LINES.find(([, reads]) => reads.test(opening))?.[0] ?? OTHER_LINE;
}

/** The kind a message falls in, by its intent, its width and its words. */
export function kindOf(said: Said): Kind {
	const words = wordsOf(said);
	const asks = said.intent === "question";
	if (READ.test(words.trim())) return "news";
	if (
		!asks &&
		said.to.length >= TO_MANY &&
		!ERRAND.test(words.slice(0, OPENING))
	) {
		return "news";
	}
	if (ERRAND.test(words)) return "errand";
	if (asks && RULING.test(words)) return "ruling";
	if (NEWS.test(words)) return "news";
	if (asks) return "question";
	return RULING.test(words) ? "ruling" : "other";
}

/** What one cell was sent on a day. */
export interface CellTalk {
	readonly cell: string;
	/** The messages that named it. */
	readonly heard: number;
	/** Those put to it and to nobody else. */
	readonly alone: number;
	/** The messages it sent, to anyone. */
	readonly said: number;
	/** Those of `said` a program wrote under its name. */
	readonly saidByProgram: number;
	/** How many senders named it. */
	readonly askers: number;
	/** Those of `heard` a program wrote. */
	readonly byProgram: number;
	/** The most it heard in one hour of the day. */
	readonly mostInAnHour: number;
	readonly kinds: Readonly<Record<Kind, number>>;
}

/** One of the busiest addresses, by what it said and what it heard. */
export interface BusyEnd {
	readonly cell: string;
	/** The messages it was at one end of. */
	readonly touched: number;
	/** The messages it sent, to anyone. */
	readonly said: number;
	/** Those of `said` a program wrote under its name. */
	readonly saidByProgram: number;
	/** The messages that named it. */
	readonly heard: number;
	/** Those of `heard` a program wrote. */
	readonly heardByProgram: number;
}

/** A day's talk, sorted. */
export interface Talk {
	readonly messages: number;
	/** Those a program wrote. */
	readonly byProgram: number;
	/**
	 * The busiest addresses, as the day's load counts them
	 * (`cell-load.ts`): a hub may be one that says much, as a name
	 * programs speak under, as well as one that is sent much.
	 */
	readonly busiest: readonly BusyEnd[];
	/** The messages that were to or from one of `busiest`. */
	readonly throughBusiest: number;
	/** The most-addressed cells, the most heard first. */
	readonly cells: readonly CellTalk[];
	/** The programs' lines, by the name of what each tells. */
	readonly lines: ReadonlyMap<string, number>;
}

/** One cell's counts while a day is read. */
interface Tally {
	heard: number;
	alone: number;
	byProgram: number;
	readonly askers: Set<string>;
	readonly hours: number[];
	readonly kinds: Record<Kind, number>;
}

const noTally = (): Tally => ({
	heard: 0,
	alone: 0,
	byProgram: 0,
	askers: new Set(),
	hours: new Array<number>(HOURS).fill(0),
	kinds: { news: 0, errand: 0, ruling: 0, question: 0, other: 0 },
});

/** One more in `counts` under `key`. */
function more(counts: Map<string, number>, key: string): void {
	counts.set(key, (counts.get(key) ?? 0) + 1);
}

/** The cells a message names, each once. */
const namedBy = (said: Said): Set<string> =>
	new Set(
		said.to.filter((one) => one.startsWith("@")).map((one) => one.slice(1)),
	);

/** The hour of the day a message was sent in, or 0 where it says none. */
function hourOf(said: Said): number {
	const hour = Number(
		said.at.slice("2026-12-16T".length, "2026-12-16T04".length),
	);
	return Number.isInteger(hour) && hour >= 0 && hour < HOURS ? hour : 0;
}

/**
 * The day's `messages` sorted: what each of the `top` most-addressed
 * cells heard, and the programs' share. Each message is read once and
 * let go, so its words are held no longer than its own sorting.
 */
export function sorted(messages: Iterable<Said>, top: number): Talk {
	const tallies = new Map<string, Tally>();
	const sent = new Map<string, number>();
	const sentByProgram = new Map<string, number>();
	const touched = new Map<string, number>();
	const lines = new Map<string, number>();
	const ends: { from: string; to: readonly string[] }[] = [];
	let byProgramAll = 0;
	for (const said of messages) {
		ends.push({ from: said.from, to: said.to });
		more(sent, said.from);
		const named = namedBy(said);
		for (const end of new Set([said.from, ...named])) more(touched, end);
		const line = lineOf(said);
		if (line !== undefined) {
			byProgramAll += 1;
			more(lines, line);
			more(sentByProgram, said.from);
		}
		if (named.size === 0) continue;
		const kind = kindOf(said);
		const hour = hourOf(said);
		for (const cell of named) {
			const tally = tallies.get(cell) ?? noTally();
			tallies.set(cell, tally);
			tally.heard += 1;
			if (said.to.length === 1) tally.alone += 1;
			if (line !== undefined) tally.byProgram += 1;
			tally.askers.add(said.from);
			tally.hours[hour] = (tally.hours[hour] ?? 0) + 1;
			tally.kinds[kind] += 1;
		}
	}
	const share = talkShare(ends);
	return {
		messages: ends.length,
		byProgram: byProgramAll,
		busiest: (share?.busiest ?? []).map((cell) => ({
			cell,
			touched: touched.get(cell) ?? 0,
			said: sent.get(cell) ?? 0,
			saidByProgram: sentByProgram.get(cell) ?? 0,
			heard: tallies.get(cell)?.heard ?? 0,
			heardByProgram: tallies.get(cell)?.byProgram ?? 0,
		})),
		throughBusiest: Math.round((share?.share ?? 0) * ends.length),
		cells: [...tallies]
			.sort(
				([a, one], [b, other]) => other.heard - one.heard || a.localeCompare(b),
			)
			.slice(0, top)
			.map(([cell, tally]) => ({
				cell,
				heard: tally.heard,
				alone: tally.alone,
				said: sent.get(cell) ?? 0,
				saidByProgram: sentByProgram.get(cell) ?? 0,
				askers: tally.askers.size,
				byProgram: tally.byProgram,
				mostInAnHour: Math.max(...tally.hours),
				kinds: tally.kinds,
			})),
		lines,
	};
}

/** A count as a share of `all`, to one decimal place. */
const shareOf = (count: number, all: number): string =>
	`${((count / all) * PERCENT).toFixed(1)}%`;

/** The lines of `talk`, the commonest first. */
const linesOf = (talk: Talk): [string, number][] =>
	[...talk.lines].sort(([a, n], [b, m]) => m - n || a.localeCompare(b));

/** The day's section: cells' addresses and counts, and no message's words. */
export function formatTalk(day: string, talk: Talk): string {
	const lines = [`## What the Busiest Cells Were Sent, ${day}`, ""];
	if (talk.messages === 0) {
		lines.push("This machine's mesh holds no message of that day.", "");
		return lines.join("\n");
	}
	lines.push(
		`${talk.byProgram} of ${talk.messages} messages (${shareOf(talk.byProgram, talk.messages)}) were written by a program, and ${talk.throughBusiest} (${shareOf(talk.throughBusiest, talk.messages)}) were to or from the busiest five addresses (aim under 15%). Each of them, by what it said and what it heard:`,
		"",
		"| Address | At an end of | It said | Of that by a program | It heard | Of that by a program |",
		"|---|---:|---:|---:|---:|---:|",
		...talk.busiest.map(
			(one) =>
				`| ${one.cell} | ${[one.touched, one.said, one.saidByProgram, one.heard, one.heardByProgram].join(" | ")} |`,
		),
		"",
		"What each of the most-addressed cells heard, by what it asks of the cell: news reports and asks nothing, an errand is a round a program could do or feeds one, a ruling wants a yes or a how, a question is any other, and other is what no pattern reads.",
		"",
		"| Cell | Heard | To it alone | It said | Of that by a program | Senders | Heard by a program | Most in an hour | News | Errand | Ruling | Question | Other |",
		`|---|${"---:|".repeat("heard alone said its senders program hour".split(" ").length + KINDS.length)}`,
	);
	for (const cell of talk.cells) {
		const counts = [
			cell.heard,
			cell.alone,
			cell.said,
			cell.saidByProgram,
			cell.askers,
			cell.byProgram,
			cell.mostInAnHour,
			...KINDS.map((kind) => cell.kinds[kind]),
		];
		lines.push(`| ${cell.cell} | ${counts.join(" | ")} |`);
	}
	lines.push("");
	if (talk.lines.size > 0) {
		lines.push(
			`The programs' lines, by what each tells: ${linesOf(talk)
				.map(([line, count]) => `${line} ${count}`)
				.join(", ")}.`,
			"",
		);
	}
	lines.push(
		"Known wrong: a kind is read from a line's words by patterns, so other and question hold what they miss and an errand is a reading, not a ruling that a program could do it; a line put to several cells is counted for each; it is of the messages this machine's mesh holds, so a worker machine's day is a part; a program that speaks under a session's name with none of the openings read here is counted as that session.",
		"",
	);
	return lines.join("\n");
}

/** The realm of the mesh a session of this machine's first realm reads. */
export const meshRealm = (): string | undefined =>
	sessionRealm().kind === "home" ? nodesRealm() : undefined;

/** An address as the folder of counts holds one. */
function held(address: string): string {
	if (SIX.test(address)) return address;
	return A_SENDER.test(address) ? "another cell" : "a program";
}

/**
 * The rows of `talk` for the folder of counts: the day, its busiest
 * addresses, each most-addressed cell and each of the programs' lines,
 * or why none is offered. They are offered only where `realm` says
 * the mesh read is the work realm's.
 */
export function talkCounted(
	day: string,
	talk: Talk,
	realm: () => string | undefined = meshRealm,
): Counted | LeftOut {
	if (realm() !== "work") {
		return {
			name: TALK_COUNT,
			leftOut: "this machine's mesh is not the work realm's",
		};
	}
	const rows: Record<string, string | number>[] = [
		{
			kind: "day",
			day,
			messages: talk.messages,
			"by-program": talk.byProgram,
			"through-five": talk.throughBusiest,
		},
	];
	for (const one of talk.busiest) {
		rows.push({
			kind: "busiest",
			cell: held(one.cell),
			count: one.touched,
			said: one.said,
			"said-by-program": one.saidByProgram,
			heard: one.heard,
			"by-program": one.heardByProgram,
		});
	}
	for (const cell of talk.cells) {
		rows.push({
			kind: "cell",
			cell: held(cell.cell),
			heard: cell.heard,
			alone: cell.alone,
			said: cell.said,
			"said-by-program": cell.saidByProgram,
			askers: cell.askers,
			"by-program": cell.byProgram,
			"most-in-an-hour": cell.mostInAnHour,
			...cell.kinds,
		});
	}
	for (const [line, count] of linesOf(talk)) {
		rows.push({ kind: "line", line, count });
	}
	return { name: TALK_COUNT, day, rows };
}

/**
 * The section for `day` and what it offers the folder of counts, read
 * from the messages under `mesh`. A failure is said in the section's
 * place rather than costing the morning its whole report, and its
 * rows are left out in fixed words, since a failure's own may name a
 * path.
 */
export function talkOfDay(
	day: string,
	top: number = MOST_ADDRESSED,
	mesh: string = stateDir("mesh-workflow"),
	realm: () => string | undefined = meshRealm,
): { readonly section: string; readonly counted: Counted | LeftOut } {
	try {
		const talk = sorted(saidOn(join(mesh, "messages"), day), top);
		return {
			section: formatTalk(day, talk),
			counted: talkCounted(day, talk, realm),
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## What the Busiest Cells Were Sent, ${day}\n\nNot counted this time: ${why}\n`,
			counted: { name: TALK_COUNT, leftOut: "it wasn't counted this time" },
		};
	}
}

if (import.meta.main) {
	const args = process.argv.slice(2);
	const given = (flag: string): string | undefined => {
		const at = args.indexOf(flag);
		return at < 0 ? undefined : args[at + 1];
	};
	const day =
		given("--day") ??
		new Date(Date.now() - HOURS * 60 * 60 * 1000).toISOString().slice(0, 10);
	const top = Number(given("--top") ?? MOST_ADDRESSED);
	process.stdout.write(
		talkOfDay(day, Number.isInteger(top) && top > 0 ? top : MOST_ADDRESSED)
			.section,
	);
}
