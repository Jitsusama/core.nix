/**
 * Every folder where the broker cuts its trees, a line each, for
 * whoever rules a full disk folder by folder: its path, who holds it
 * by kind, whether it is spent or why it stays, and its bytes.
 *
 * A sweep's line counts what it took and kept, and its file names the
 * trees it kept, but nothing said of every folder there what it is
 * and what it weighs: a folder no record names is in neither. This
 * lists and takes nothing, and judges nothing either. Whether a
 * folder is spent, or why it stays, is what a sweep already said of
 * it: the words its last run kept it by, the rule whose memory holds
 * it as judged and kept, the file a sweep leaves in a folder it made
 * again where a tree was taken, or the name a take gives a tree it
 * moved aside. A memory's verdict may have lapsed since, which only
 * git in the tree can say, so a line says when it was judged. A folder a sweep said nothing of reads
 * as unjudged, never as spent: a second opinion here could call spent
 * what the sweep's rules keep.
 *
 * Each line says too when its folder was made and its record last
 * used, which tells a folder no record ever named from one whose
 * holders went, and the newest write under a folder sized whole.
 *
 * Its sizes are walked under a time bound, the folders nothing holds
 * first, and it ends on what it did not reach.
 */

import { type Dirent, lstatSync, readdirSync, type Stats } from "node:fs";
import { join, sep } from "node:path";
import { count, verb } from "../../ui/count.ts";
import { resolvedPath } from "./in-use.ts";
import { bytesOf } from "./set-aside/folders.ts";
import { setAside as movedAsideToGo } from "./sweep-orphan.ts";
import { readTakenNote } from "./tree-taken-file.ts";

/** What a sweep's file of the trees it kept says, as far as a listing reads it. */
export interface SweepSaid {
	/** When the run that wrote it began, as an ISO time. */
	readonly at: string;
	/** How that run ended, in a sweep's own word. */
	readonly end: string;
	/** Each tree it kept, and why in its own words. */
	readonly kept: readonly { readonly path: string; readonly why: string }[];
}

/** A tree one of a sweep's memories holds as judged and kept. */
export interface RuleKept {
	/** The tree's folder. */
	readonly path: string;
	/** The rule whose memory holds it, as a line names it. */
	readonly by: string;
	/** When it was judged, in milliseconds since the epoch. */
	readonly at: number;
	/** Why it was kept, where the memory keeps one. */
	readonly why?: string;
}

/** What a listing is given. A string in a reading's place is why it wasn't read. */
export interface FoldersAsk {
	/** The folder the trees lie in. */
	readonly dir: string;
	/** The folder each of the broker's records names. */
	readonly recorded: readonly string[] | string;
	/** Those of them a holder seen running holds. */
	readonly held: readonly string[] | string;
	/** The hyphae that list each tree a live one claims, by their ids. */
	readonly claimedBy: ReadonlyMap<string, readonly string[]> | string;
	/** The last sweep's file of the trees it kept. */
	readonly said: SweepSaid | string;
	/** The trees a sweep's memories hold as judged and kept; none unless given. */
	readonly remembered?: readonly RuleKept[];
	/**
	 * When each record's tree was last used, by the folder it names, in
	 * milliseconds since the epoch; a record left out says no time.
	 */
	readonly usedAt?: ReadonlyMap<string, number>;
	/**
	 * Whether a size here is an upper bound: on a disk that clones
	 * files, as a Mac's does, a cloned file counts whole each time.
	 */
	readonly cloned: boolean;
	/** How long the sizes may take, in milliseconds. */
	readonly withinMs: number;
	/** Milliseconds on a clock that only goes forward; the process's own by default. */
	readonly clock?: () => number;
}

/** A listing: a line a folder, by path, and the line it ends on. */
export interface FoldersListed {
	readonly lines: readonly string[];
	readonly ending: string;
}

/** The kinds of holder, as a line says them. */
const LIVE = "a live session";
const PARKED = "a parked record";
const CLAIM = "a hypha's claim";
const NOTHING = "nothing";
const UNKNOWN = "not known";

/** What a line says of a folder's bytes where a cloned file counted whole. */
const CLONED = ", at most: a cloned file counts whole each time";

/** What a walk of one folder counted, and whether it reached all of it. */
interface Sized {
	bytes: number;
	/** The latest write among what it counted, in milliseconds since the epoch. */
	newest: number;
	/** Why it stopped short, where it did. */
	short?: "time" | "unread";
}

/**
 * The folder just under `dir` that `path` is or lies in, by its name,
 * or nothing where it lies elsewhere: a record or a claim may name a
 * checkout inside a tree's folder.
 */
function topUnder(dir: string, path: string): string | undefined {
	const real = resolvedPath(path);
	if (!real.startsWith(`${dir}${sep}`)) return undefined;
	return real.slice(dir.length + 1).split(sep)[0];
}

/** The names under `dir` that `paths` reach, each with what its paths carry. */
function byFolder<T>(
	dir: string,
	paths: Iterable<readonly [string, T]>,
): Map<string, T[]> {
	const found = new Map<string, T[]>();
	for (const [path, one] of paths) {
		const name = topUnder(dir, path);
		if (name !== undefined) found.set(name, [...(found.get(name) ?? []), one]);
	}
	return found;
}

/** A sentence a line can hold: one line, and no tab, which parts a line's fields. */
function oneLine(said: string): string {
	return said.split(/\s+/).filter(Boolean).join(" ");
}

/** A time as a line says it, or nothing where it is no time a clock gives. */
function dated(ms: number | undefined): string | undefined {
	const at = new Date(ms ?? Number.NaN);
	return Number.isNaN(at.getTime()) ? undefined : at.toISOString();
}

/**
 * Count the folder at `top` as `du` does, a file with several names
 * once, following no link, until `past` says the time is up. An entry
 * gone as it is reached counts nothing: a session works in a live tree.
 */
function sized(top: string, past: () => boolean): Sized {
	const counted: Sized = { bytes: 0, newest: 0 };
	const linked = new Set<string>();
	const count = (seen: Stats): void => {
		counted.newest = Math.max(counted.newest, seen.mtimeMs);
		if (!seen.isDirectory() && seen.nlink > 1) {
			const file = `${seen.dev}:${seen.ino}`;
			if (linked.has(file)) return;
			linked.add(file);
		}
		counted.bytes += bytesOf(seen);
	};
	const waiting = [top];
	try {
		count(lstatSync(top));
		for (let folder = waiting.pop(); folder; folder = waiting.pop()) {
			let entries: Dirent[];
			try {
				entries = readdirSync(folder, { withFileTypes: true });
			} catch (error) {
				// Removed since its name was read: it holds nothing now.
				if ((error as NodeJS.ErrnoException).code === "ENOENT") continue;
				throw error;
			}
			for (const entry of entries) {
				if (past()) return { ...counted, short: "time" };
				const path = join(folder, entry.name);
				const seen = lstatSync(path, { throwIfNoEntry: false });
				if (seen === undefined) continue;
				count(seen);
				if (seen.isDirectory()) waiting.push(path);
			}
		}
	} catch {
		// A folder that refuses its listing is there all the same.
		return { ...counted, short: "unread" };
	}
	return counted;
}

/** What a line says of a folder's bytes. */
function bytesSaid(counted: Sized | undefined, cloned: boolean): string {
	if (counted === undefined) return "bytes not reached";
	const bound = cloned ? CLONED : "";
	if (counted.short === "time") {
		return `${counted.bytes} bytes counted as its time ran out${bound}`;
	}
	if (counted.short === "unread") {
		return `${counted.bytes} bytes counted, part of it unreadable${bound}`;
	}
	return `${counted.bytes} bytes${bound}`;
}

/** What a line says of the newest write under a folder: only one walked whole knows it. */
function newestSaid(counted: Sized | undefined): string {
	const at = counted?.short === undefined ? dated(counted?.newest) : undefined;
	return at === undefined ? "newest write not reached" : `newest write ${at}`;
}

/**
 * What a line says of a folder's times: when the disk says it was
 * made, as no record keeps when its tree was cut, and when a record
 * naming it was last used, or that none names it. `used` is nothing
 * where a record names it and its last use isn't known, and `records`
 * is whether one does, or nothing where they weren't read.
 */
function timesSaid(
	path: string,
	records: boolean | undefined,
	used: number | undefined,
): string {
	const born = lstatSync(path, { throwIfNoEntry: false })?.birthtimeMs;
	const at = born === undefined || born <= 0 ? undefined : dated(born);
	const made =
		at === undefined ? "made at a time its disk doesn't keep" : `made ${at}`;
	if (records === undefined) return `${made}; its record not known`;
	if (!records) return `${made}; no record`;
	const last = dated(used);
	return last === undefined
		? `${made}; a record, its last use not known`
		: `${made}; record last used ${last}`;
}

/** What a line says of a tree a rule's memory holds as judged and kept. */
function ruleSaid(kept: RuleKept): string {
	const judged = dated(kept.at) ?? "at a time it doesn't keep";
	return `stays by ${kept.by}, judged ${judged}${
		kept.why === undefined ? ", which kept no why" : `: ${kept.why}`
	}`;
}

/**
 * Whether the folder at `path`, named `name`, is spent, or why it
 * stays, in a sweep's words alone, or that no sweep said either. The
 * last run's own word of a tree goes before a memory's.
 */
function sweepsWord(
	path: string,
	name: string,
	kept: ReadonlyMap<string, string[]>,
	said: SweepSaid | string,
	remembered: ReadonlyMap<string, RuleKept[]>,
): string {
	if (movedAsideToGo(name)) {
		return "spent: a sweep moved it aside to remove it, and the removal stopped part way";
	}
	const note = readTakenNote(path);
	if (note !== undefined) {
		return oneLine(
			`spent: a sweep took the tree that stood here, and made the folder again at ${note.at} for the sessions parked in it`,
		);
	}
	const whys = kept.get(name);
	if (whys !== undefined) return oneLine(`stays: ${whys.join("; and ")}`);
	const rules = remembered.get(name);
	if (rules !== undefined) return oneLine(rules.map(ruleSaid).join("; and "));
	return typeof said === "string"
		? "unjudged: the last sweep's file of what it kept wasn't read"
		: "unjudged: the last sweep named it among no tree it kept";
}

/**
 * List every folder under `ask.dir`: a line each, by path, its fields
 * parted by tabs: the path, the holder by kind, spent or why it stays
 * as a sweep said it, its bytes, when it was made and its record last
 * used, and the newest write under it. The bytes are walked for
 * `ask.withinMs` at most, the folders nothing holds first, then those
 * only a record or a claim holds, a live session's last. Nothing is
 * written, moved or removed.
 */
export function foldersListed(ask: FoldersAsk): FoldersListed {
	const clock = ask.clock ?? (() => performance.now());
	const dir = resolvedPath(ask.dir);
	let entries: Dirent[];
	try {
		entries = readdirSync(dir, { withFileTypes: true });
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			lines: [],
			ending: `Listed no folder under ${ask.dir}, which couldn't be read (${oneLine(why)}), and took nothing.`,
		};
	}
	const names = entries
		.filter((entry) => entry.isDirectory())
		.map((entry) => entry.name)
		.sort();
	const paired = (paths: readonly string[] | string) =>
		typeof paths === "string" ? [] : paths.map((path) => [path, path] as const);
	const recorded = byFolder(dir, paired(ask.recorded));
	const held = byFolder(dir, paired(ask.held));
	const claimed = byFolder(
		dir,
		typeof ask.claimedBy === "string" ? [] : ask.claimedBy,
	);
	const kept = byFolder(
		dir,
		typeof ask.said === "string"
			? []
			: ask.said.kept.map((one) => [one.path, one.why] as const),
	);
	const remembered = byFolder(
		dir,
		(ask.remembered ?? []).map((one) => [one.path, one] as const),
	);
	const used = byFolder(dir, ask.usedAt ?? []);
	const holderOf = (name: string): { said: string; rank: number } => {
		if (typeof ask.recorded === "string") return { said: UNKNOWN, rank: 3 };
		const ids = [...new Set((claimed.get(name) ?? []).flat())].sort();
		const claim =
			claimed.get(name) === undefined
				? []
				: [ids.length === 0 ? CLAIM : `${CLAIM} (${ids.join(", ")})`];
		if (held.has(name))
			return { said: [LIVE, ...claim].join(" and "), rank: 3 };
		if (recorded.has(name)) {
			return typeof ask.held === "string"
				? {
						said: ["a record, its holder not known", ...claim].join(" and "),
						rank: 3,
					}
				: { said: [PARKED, ...claim].join(" and "), rank: claim.length + 1 };
		}
		return claim.length === 0
			? { said: NOTHING, rank: 0 }
			: { said: claim.join(""), rank: 2 };
	};
	const holders = new Map(names.map((name) => [name, holderOf(name)]));
	// The cheap fields are read for every folder before any is walked,
	// so a bound that stops the sizes still leaves each folder its line.
	const words = new Map(
		names.map((name) => [
			name,
			sweepsWord(join(dir, name), name, kept, ask.said, remembered),
		]),
	);
	const times = new Map(
		names.map((name) => [
			name,
			timesSaid(
				join(dir, name),
				typeof ask.recorded === "string" ? undefined : recorded.has(name),
				used.get(name)?.reduce((a, b) => Math.max(a, b)),
			),
		]),
	);
	const until = clock() + ask.withinMs;
	const past = () => clock() >= until;
	const sizes = new Map<string, Sized>();
	const inTurn = [...names].sort(
		(a, b) => (holders.get(a)?.rank ?? 0) - (holders.get(b)?.rank ?? 0),
	);
	for (const name of inTurn) {
		if (past()) break;
		sizes.set(name, sized(join(dir, name), past));
	}
	const lines = names.map((name) =>
		[
			join(dir, name),
			holders.get(name)?.said,
			words.get(name),
			bytesSaid(sizes.get(name), ask.cloned),
			times.get(name),
			newestSaid(sizes.get(name)),
		].join("\t"),
	);
	return { lines, ending: endingOf(ask, names, entries.length, sizes) };
}

/** The line a listing ends on: what it listed, and what it did not reach. */
function endingOf(
	ask: FoldersAsk,
	names: readonly string[],
	entries: number,
	sizes: ReadonlyMap<string, Sized>,
): string {
	const short = (why: Sized["short"]) =>
		[...sizes.values()].filter((one) => one.short === why).length;
	const unreached = names.length - sizes.size;
	const whole = sizes.size - short("time") - short("unread");
	const seconds = Math.round(ask.withinMs / 100) / 10;
	const late = [
		unreached === 0 ? undefined : `any bytes of ${count(unreached, "folder")}`,
		short("time") === 0
			? undefined
			: `all the bytes of ${count(short("time"), "folder")}`,
	].filter((one) => one !== undefined);
	const missed = [
		late.length === 0
			? undefined
			: `${late.join(" or ")} within its ${seconds} s, so ask again with longer for those`,
		short("unread") === 0
			? undefined
			: `part of ${count(short("unread"), "folder")}, which couldn't be read`,
		typeof ask.recorded === "string"
			? `the broker's records (${oneLine(ask.recorded)}), so no holder is known`
			: undefined,
		typeof ask.recorded !== "string" && typeof ask.held === "string"
			? `which records a running session holds (${oneLine(ask.held)})`
			: undefined,
		typeof ask.claimedBy === "string"
			? `the hyphae's claims (${oneLine(ask.claimedBy)}), so a folder a hypha claims doesn't say so`
			: undefined,
		typeof ask.said === "string"
			? `a sweep's file of what it kept (${oneLine(ask.said)})`
			: undefined,
	].filter((one) => one !== undefined);
	const others = entries - names.length;
	const sweep =
		typeof ask.said === "string"
			? ""
			: ` Why a folder stays is the word of the sweep that began ${ask.said.at}, whose end was "${ask.said.end}".`;
	return [
		`Listed ${count(names.length, "folder")} under ${ask.dir} and took nothing: ${whole} sized whole.`,
		others === 0
			? ""
			: ` ${count(others, "entry", "entries")} there ${verb(others, "is no folder, and isn't", "are no folders, and aren't")} listed.`,
		sweep,
		missed.length === 0
			? " It reached everything it reads."
			: ` It did not reach: ${missed.join("; ")}.`,
	].join("");
}
