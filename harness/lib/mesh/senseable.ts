/**
 * What may be sensed on this machine, as its node says it.
 *
 * A cell learnt what it could sense from the words of mesh_sense,
 * written by hand for each source, so a source a machine's table came
 * to say was one no cell knew of until this package was changed. The
 * node now answers it (`mycelium senseable`): each source, the shapes
 * a unit of it takes, each field and what it holds, what the source
 * says of itself, and the units of the machine's table open to the
 * cell that asks. So a new source shows here with nothing changed.
 *
 * What comes back is the machine's own configuration and the node's
 * own words, not what a receptor read outside. It is still held to a
 * shape before it is shown: names to the letters a table may say them
 * in, sentences to one plain line, and the whole to a size, since a
 * table is a file and a file can be wrong.
 *
 * With it the node says what the machine's sessions want and are
 * refused, by source (`unmet`): Joel, 18 December 2026, "we need the
 * receptor to grow to what is needed". So a cell that looks for a
 * source and finds none reads who else wanted it, and whoever adds
 * sources reads which to add. A source's name and a field's there are
 * words another session chose, so each is held to the same letters and
 * every count to a whole number.
 */

import { count } from "../ui/count.ts";
import { nodesMycelium } from "./nodes-program.ts";
import { cutWhole, oneLine } from "./one-line.ts";
import { SENSED_RUNS, type SensedRuns } from "./sensed-below.ts";
import { shownLines } from "./shown-line.ts";
import type { RunProgram } from "./sprout.ts";

/** One source a node says may be sensed. */
export interface SenseableSource {
	/** Each shape a unit takes, as its path after the source's name. */
	readonly units: readonly string[];
	/** Each field, with the kind of what it holds or the words it is one of. */
	readonly fields: Readonly<Record<string, string>>;
	/** What the source is, where it says. */
	readonly about?: string;
	/** What a field holds, for each the source says it of. */
	readonly means: Readonly<Record<string, string>>;
	/** The units of it open to the cell that asked. */
	readonly open: readonly string[];
}

/** What the machine's sessions want of one source and are refused. */
export interface UnmetSource {
	/** How many sessions hold a refused sense of it. */
	readonly sessions: number;
	/** How many of those senses are of a unit shut to their session. */
	readonly shut: number;
	/** How many are of a unit the source has no shape for. */
	readonly unshaped: number;
	/** Each field wanted that the source has none of, with how many senses name it. */
	readonly fields: Readonly<Record<string, number>>;
}

/** What a node says may be sensed, to the cell that asked. */
export interface Senseable {
	/** The fence the open units were judged by; undefined for the person. */
	readonly fence?: "none" | "fence" | "strict";
	readonly sources: Readonly<Record<string, SenseableSource>>;
	/** What is wanted here and refused, by source; absent where nothing is. */
	readonly unmet?: Readonly<Record<string, UnmetSource>>;
}

/** A node's answer, or why there is none. */
export type SenseableAnswer =
	| Senseable
	| {
			readonly unanswered: string;
			/** The node is of a build from before it said what may be sensed. */
			readonly older?: boolean;
	  };

/** The most sources, shapes, fields and open units read of an answer. */
const SOURCES_MOST = 32;
const SHAPES_MOST = 8;
const FIELDS_MOST = 32;
const OPEN_MOST = 64;
const WORDS_MOST = 16;

/** The most sources read of what is wanted and refused, and fields of each. */
const UNMET_MOST = 16;

/** The most a count of what is wanted and refused is read as. */
const COUNT_MOST = 9999;

/** The most characters of a source's `about` and of a field's sentence. */
const ABOUT_CHARS = 480;
const MEANS_CHARS = 240;

/** The most characters of mycelium's own words a failed ask says. */
const SAID_CHARS = 300;

/** The most of its answer that is read of mycelium. */
const ANSWER_BYTES = 1024 * 1024;

/** How long the ask has. */
const PATIENCE_MS = 10_000;

/** mycelium's exit where it knows no such word, and where no node answers. */
const NO_SUCH_WORD = 64;
const NO_NODE = 69;

/** A source's or a field's name, and a word or a level's kind. */
const NAME = /^[a-z]{1,16}$/;
const WORD = /^[A-Za-z][A-Za-z0-9-]{0,31}$/;

/** A unit's path as a table names one. */
const UNIT = /^[a-z]{1,16}(?:\/[A-Za-z0-9._-]{1,100}){1,8}$/;

/** Where mycelium is run from: a folder that is there whatever the session's. */
const RUN_IN = "/";

/** A sentence kept to one plain line of at most `most` characters. */
function sentence(said: unknown, most: number): string | undefined {
	if (typeof said !== "string") return undefined;
	const plain = oneLine(said.replace(/[^\p{L}\p{N} .,:;'()/_=+@#|-]/gu, " "));
	return plain === "" ? undefined : cutWhole(plain, most);
}

/** The words `said` lists, where it is a list of them. */
function words(said: unknown): string[] | undefined {
	if (!Array.isArray(said)) return undefined;
	const listed = said
		.filter((one): one is string => typeof one === "string" && WORD.test(one))
		.slice(0, WORDS_MOST);
	return listed.length > 0 ? listed : undefined;
}

/**
 * One level of a unit as it is written in a path: the word it must
 * be, the words it is one of, or its kind in capitals.
 */
function level(said: unknown): string | undefined {
	if (typeof said === "string") {
		return WORD.test(said) ? said.toUpperCase() : undefined;
	}
	return words(said)?.join("|");
}

/** The shape `said` says, as a unit's path after `source`. */
function shape(source: string, said: unknown): string | undefined {
	if (!Array.isArray(said) || said.length === 0 || said.length > SHAPES_MOST) {
		return undefined;
	}
	const levels = said.map(level);
	return levels.every((one) => one !== undefined)
		? `${source}/${levels.join("/")}`
		: undefined;
}

/** What a field holds: its kind, or the words it is one of. */
function kind(said: unknown): string | undefined {
	if (typeof said === "string") return WORD.test(said) ? said : undefined;
	return words(said)?.join("|");
}

/** The entries of `said` where it is an object, at most `most`. */
function entries(said: unknown, most: number): [string, unknown][] {
	if (typeof said !== "object" || said === null || Array.isArray(said)) {
		return [];
	}
	return Object.entries(said).slice(0, most);
}

function sourceFrom(name: string, said: unknown): SenseableSource | undefined {
	if (typeof said !== "object" || said === null) return undefined;
	const { units, fields, about, means, open } = said as Record<string, unknown>;
	const shapes = (Array.isArray(units) ? units : [])
		.slice(0, SHAPES_MOST)
		.flatMap((one) => shape(name, one) ?? []);
	const held: Record<string, string> = {};
	for (const [field, holds] of entries(fields, FIELDS_MOST)) {
		const read = kind(holds);
		if (NAME.test(field) && read !== undefined) held[field] = read;
	}
	const meant: Record<string, string> = {};
	for (const [field, says] of entries(means, FIELDS_MOST)) {
		const read = sentence(says, MEANS_CHARS);
		if (field in held && read !== undefined) meant[field] = read;
	}
	const rows = (Array.isArray(open) ? open : [])
		.filter((one): one is string => typeof one === "string" && UNIT.test(one))
		.filter((one) => one.startsWith(`${name}/`))
		.slice(0, OPEN_MOST);
	const said_about = sentence(about, ABOUT_CHARS);
	return {
		units: shapes,
		fields: held,
		...(said_about === undefined ? {} : { about: said_about }),
		means: meant,
		open: rows,
	};
}

/** A count as the node says one: a whole number, none below nought. */
function counted(said: unknown): number {
	return typeof said === "number" && Number.isInteger(said) && said > 0
		? Math.min(said, COUNT_MOST)
		: 0;
}

/** What is wanted and refused, by source, or nothing where `said` holds none. */
function unmetFrom(said: unknown): Record<string, UnmetSource> | undefined {
	const read: Record<string, UnmetSource> = {};
	for (const [name, source] of entries(said, UNMET_MOST)) {
		if (!NAME.test(name) || typeof source !== "object" || source === null) {
			continue;
		}
		const { sessions, shut, unshaped, fields } = source as Record<
			string,
			unknown
		>;
		const lacked: Record<string, number> = {};
		for (const [field, senses] of entries(fields, UNMET_MOST)) {
			if (NAME.test(field) && counted(senses) > 0) {
				lacked[field] = counted(senses);
			}
		}
		if (counted(sessions) === 0) continue;
		read[name] = {
			sessions: counted(sessions),
			shut: counted(shut),
			unshaped: counted(unshaped),
			fields: lacked,
		};
	}
	return Object.keys(read).length > 0 ? read : undefined;
}

/** What a node's answer says, or nothing where it is no such answer. */
export function senseableIn(stdout: string): Senseable | undefined {
	let said: unknown;
	try {
		said = JSON.parse(stdout);
	} catch {
		return undefined;
	}
	if (typeof said !== "object" || said === null) return undefined;
	const { fence, sources, unmet } = said as Record<string, unknown>;
	if (typeof sources !== "object" || sources === null) return undefined;
	const read: Record<string, SenseableSource> = {};
	for (const [name, source] of entries(sources, SOURCES_MOST)) {
		const one = NAME.test(name) ? sourceFrom(name, source) : undefined;
		if (one !== undefined) read[name] = one;
	}
	const wanted = unmetFrom(unmet);
	return {
		...(fence === "none" || fence === "fence" || fence === "strict"
			? { fence }
			: {}),
		sources: read,
		...(wanted === undefined ? {} : { unmet: wanted }),
	};
}

/** One source's line of what is wanted of it and refused. */
function unmetLine(name: string, one: UnmetSource, said: boolean): string {
	const lacked = Object.entries(one.fields).map(
		([field, senses]) => `${field} (${senses})`,
	);
	const parts = [
		`wanted by ${count(one.sessions, "session")}`,
		...(one.shut > 0
			? [`${count(one.shut, "sense")} of a unit shut to its session`]
			: []),
		...(one.unshaped > 0
			? [`${count(one.unshaped, "sense")} of a unit it has no shape for`]
			: []),
		...(lacked.length > 0
			? [`fields it has none of: ${lacked.join(", ")}`]
			: []),
	];
	return `  ${name}${said ? "" : ", which nothing here says"}: ${parts.join("; ")}`;
}

/**
 * What is wanted on the machine and refused, of the sources `only`
 * names or of every one, or nothing where none is.
 */
function unmetText(said: Senseable, only?: readonly string[]): string[] {
	const lines = Object.entries(said.unmet ?? {})
		.filter(([name]) => only === undefined || only.includes(name))
		.map(([name, one]) => unmetLine(name, one, name in said.sources));
	return lines.length > 0
		? [
				[
					"Wanted on this machine and refused, as its sessions' senses stand now:",
					...lines,
				].join("\n"),
			]
		: [];
}

/** How the fence an answer was judged by is said. */
function judgedAs(fence: Senseable["fence"]): string {
	if (fence === undefined) return "the person's own login, so every unit";
	if (fence === "none") return "a cell in no fence";
	if (fence === "fence") return "a fenced cell";
	return "what every cell may sense, a strictly fenced one too";
}

/** One source in full: what it is, its units, what is open, each field. */
function inFull(name: string, source: SenseableSource): string {
	const fields = Object.entries(source.fields).map(([field, holds]) => {
		const means = source.means[field];
		return `  ${field} (${holds})${means === undefined ? "" : `: ${means}`}`;
	});
	return [
		`${name}${source.about === undefined ? "" : `: ${source.about}`}`,
		...(source.units.length > 0
			? [`  a unit: ${source.units.join(", ")}`]
			: []),
		source.open.length > 0
			? `  open to this cell: ${source.open.join(", ")}`
			: "  open to this cell: nothing of it",
		...fields,
	].join("\n");
}

/** One source in a line or two: what it is, what is open, its fields' names. */
function inBrief(name: string, source: SenseableSource): string {
	const fields = Object.keys(source.fields);
	return [
		`${name}${source.about === undefined ? "" : `: ${source.about}`}`,
		source.open.length > 0
			? `  open to this cell: ${source.open.join(", ")}`
			: "  open to this cell: nothing of it",
		...(fields.length > 0 ? [`  fields: ${fields.join(", ")}`] : []),
	].join("\n");
}

/** The fewest letters of a word a source is found by: `a` and `of` find all. */
const WORD_LEAST = 3;

/** How many of `asked`, in lowercase, `source` says, by `name`. */
function says(
	name: string,
	source: SenseableSource,
	asked: readonly string[],
): number {
	const text = [
		name,
		source.about ?? "",
		...source.open,
		...Object.keys(source.fields),
		...Object.values(source.means),
	]
		.join(" ")
		.toLowerCase();
	return asked.filter((word) => text.includes(word)).length;
}

/**
 * What `said` holds, for a cell to read: every source in brief where
 * `about` asks for nothing, the source it names in full, and else each
 * source that says one of its words, in full.
 */
export function senseableText(said: Senseable, about?: string): string {
	const all = Object.entries(said.sources);
	const asked = oneLine(about ?? "")
		.toLowerCase()
		.split(" ")
		.filter((word) => word !== "");
	const head = `What this machine's node says may be sensed here, judged as ${judgedAs(said.fence)}. A sense is said at or beneath a unit open to this cell, as \`UNIT on=FIELD,FIELD FIELD=VALUE\`.`;
	if (asked.length === 0) {
		const tail =
			"Name a source, or words to find one by, to read its units and each field in full.";
		return [
			head,
			...all.map(([name, one]) => inBrief(name, one)),
			...unmetText(said),
			tail,
		].join("\n\n");
	}
	const named = all.filter(([name]) => asked.includes(name));
	const words = asked.filter((word) => word.length >= WORD_LEAST);
	// The source that says the most of the words asked goes first.
	const found =
		named.length > 0
			? named
			: all
					.map((one) => ({ one, said: says(one[0], one[1], words) }))
					.filter(({ said }) => said > 0)
					.sort((a, b) => b.said - a.said)
					.map(({ one }) => one);
	if (found.length === 0) {
		return [
			`${head}\n\nNo source here says ${asked.join(" or ")}. The ${count(all.length, "source")} it does say: ${all.map(([name]) => name).join(", ")}.`,
			...unmetText(said, asked),
		].join("\n\n");
	}
	return [
		head,
		...found.map(([name, one]) => inFull(name, one)),
		...unmetText(
			said,
			found.map(([name]) => name),
		),
	].join("\n\n");
}

/**
 * Asks this machine's node what may be sensed by the cell at `cell`,
 * run as the tray's reads are (sensed.ts), so the node proves which
 * session asks and names the units open to its fence.
 */
export async function askSenseable(
	cell: string | undefined,
	session: string | undefined,
	signal?: AbortSignal,
	run: RunProgram | SensedRuns = SENSED_RUNS,
): Promise<SenseableAnswer> {
	const { PI_SESSION_ID: _inherited, ...env } = process.env;
	const runs = typeof run === "function" ? run : run.runFor(session);
	const named = cell === undefined ? [] : ["--session", cell];
	const ran = await runs(nodesMycelium(), ["senseable", ...named], {
		cwd: RUN_IN,
		timeoutMs: PATIENCE_MS,
		...(signal ? { signal } : {}),
		env: session ? { ...env, PI_SESSION_ID: session } : env,
	});
	if (ran.missing) {
		return { unanswered: "mycelium isn't installed here", older: true };
	}
	if (ran.neverRan) {
		return {
			unanswered: `mycelium couldn't be started here (${ran.neverRan})`,
		};
	}
	if (ran.stopped) return { unanswered: "the ask was stopped" };
	if (ran.timedOut) return { unanswered: "mycelium didn't answer in time" };
	if (ran.stdout.length >= ANSWER_BYTES) {
		return { unanswered: "the node's answer passed the 1 MiB read of it" };
	}
	const words = oneLine(
		shownLines(ran.stderr, SAID_CHARS).replace(
			/[^A-Za-z0-9 .,:;'()/_=+@#-]/gu,
			" ",
		),
	);
	const its = words === "" ? "it said nothing" : `its own words: ${words}`;
	if (ran.code === NO_SUCH_WORD || ran.code === NO_NODE) {
		return {
			unanswered: `this machine's mycelium doesn't say what may be sensed yet (${its})`,
			older: true,
		};
	}
	if (ran.code !== 0) {
		return { unanswered: `mycelium ended ${ran.code ?? "unread"} (${its})` };
	}
	const said = senseableIn(ran.stdout);
	return (
		said ?? {
			unanswered: "mycelium's answer reads as no list of what may be sensed",
		}
	);
}
