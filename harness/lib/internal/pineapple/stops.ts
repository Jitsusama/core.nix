/**
 * The stops Joel's safe word has made, as the pineapple reader in core
 * writes them: one JSON file each under `$XDG_STATE_HOME/pineapple/stops/`,
 * written whole and renamed into place, standing until Joel resumes it.
 *
 * Nothing here decides what a stop reaches. The reader did that from the
 * words and where they were said, and wrote it down as `reaches`; this
 * only reads those back. A reach this package doesn't know is read as
 * everything, since a stop that reaches too much costs a pause Joel
 * lifts, and one that reaches too little costs someone else's work.
 *
 * What starts pi may name the folder itself, in pi's own environment
 * (`PINEAPPLE_STOPS_DIR`), which then wins over the one under the
 * state folder. On a cloud room every seat shares one home, which each
 * of them may write, so a seat could put an empty folder where the
 * stops are looked for and every seat started after would read none;
 * no seat can change the environment of the pi above it (HBZALA, 5
 * December). A folder so named that can't be read is said as unread
 * and never taken for one that holds no stops.
 */

import { readdirSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve, sep } from "node:path";
import { isRecord } from "../record.ts";

/** The variable by which what starts pi names the stops' folder. */
export const STOPS_FOLDER_VARIABLE = "PINEAPPLE_STOPS_DIR";

/** What one stop reaches, as its record names it. */
export type Reach =
	| { readonly kind: "everything" }
	| { readonly kind: "realm"; readonly name: string }
	| {
			readonly kind: "pr";
			readonly repo?: string;
			readonly number: number;
	  }
	| { readonly kind: "branch"; readonly repo?: string; readonly name: string }
	| { readonly kind: "repo"; readonly repo: string }
	| { readonly kind: "quest"; readonly id: string }
	| { readonly kind: "named"; readonly name: string };

/** A stop that stands: nobody has resumed it. */
export interface Stop {
	readonly id: string;
	/** Only written down: nothing acts on it but to say what it would do. */
	readonly shadow: boolean;
	readonly saidBy?: string;
	readonly where?: string;
	readonly words?: string;
	readonly reaches: readonly Reach[];
	/**
	 * The name of the file its record was read from, where a folder
	 * gave it: the reader that writes a stop names its file otherwise
	 * than by its id.
	 */
	readonly file?: string;
}

/** The stops standing, and the records that couldn't be read. */
export interface Standing {
	readonly stops: readonly Stop[];
	readonly unreadable: readonly string[];
	/**
	 * The folder itself, where it was named to this pi and couldn't be
	 * read: the stops are then unknown, not none.
	 */
	readonly unread?: string;
}

/** Where the stops are read from, and whether pi was told the folder. */
export interface StopsPlace {
	readonly folder: string;
	/** Named in pi's own environment, not found under the state folder. */
	readonly named: boolean;
}

/**
 * Where the safe word's records are kept under the XDG state folder:
 * the reader's own, and what this package writes beside them.
 */
export function recordsFolder(
	env: NodeJS.ProcessEnv = process.env,
	home: string = homedir(),
): string {
	const state = env.XDG_STATE_HOME?.trim() || join(home, ".local", "state");
	return join(state, "pineapple");
}

/**
 * Where the stops are: the folder pi's own environment names, or the
 * one among the records under the state folder where it names none. A
 * name that isn't whole is taken from the root, never from where pi
 * runs, which a seat may write: it then names a folder that isn't
 * there, which is said as unread.
 */
export function stopsPlace(
	env: NodeJS.ProcessEnv = process.env,
	home: string = homedir(),
): StopsPlace {
	const named = env[STOPS_FOLDER_VARIABLE]?.trim();
	return named
		? { folder: resolve(sep, named), named: true }
		: { folder: join(recordsFolder(env, home), "stops"), named: false };
}

/** One reach from the text a record gives it, such as `pr:owner/name#12`. */
export function reachOf(text: string): Reach {
	const colon = text.indexOf(":");
	const kind = colon < 0 ? text : text.slice(0, colon);
	const rest = colon < 0 ? "" : text.slice(colon + 1);
	switch (kind) {
		case "realm":
			return rest ? { kind, name: rest } : EVERYTHING;
		case "pr": {
			const hash = rest.lastIndexOf("#");
			const number = Number(rest.slice(hash + 1));
			if (hash < 0 || !Number.isInteger(number) || number <= 0) {
				return EVERYTHING;
			}
			const repo = repoName(rest.slice(0, hash));
			return repo ? { kind, repo, number } : { kind, number };
		}
		case "branch": {
			const at = rest.lastIndexOf("@");
			const name = rest.slice(at + 1);
			if (!name) return EVERYTHING;
			const repo = repoName(rest.slice(0, Math.max(at, 0)));
			return repo ? { kind, repo, name } : { kind, name };
		}
		case "repo": {
			const repo = repoName(rest);
			return repo ? { kind, repo } : EVERYTHING;
		}
		case "quest":
			return rest ? { kind, id: rest.toUpperCase() } : EVERYTHING;
		case "named":
			return rest ? { kind, name: rest.toLowerCase() } : EVERYTHING;
		default:
			return EVERYTHING;
	}
}

/**
 * A stop from its record, or undefined when it has been resumed or
 * `record` is none. A record that names no reach at all reaches
 * everything, like a reach this package can't read.
 */
export function stopOf(record: unknown, id: string): Stop | undefined {
	if (!isRecord(record)) return undefined;
	const fields = record;
	// A resume is something said: false, nought and no word say none.
	if (fields.resumed) return undefined;
	const reaches = Array.isArray(fields.reaches)
		? fields.reaches.filter((r) => typeof r === "string").map(reachOf)
		: [];
	return {
		id: typeof fields.id === "string" ? fields.id : id,
		// Only a record saying plainly that it is live is enforced; one
		// that says nothing is from a reader still in shadow.
		shadow: fields.shadow !== false,
		saidBy: text(fields.said_by),
		where: text(fields.where),
		words: text(fields.words),
		reaches: reaches.length > 0 ? reaches : [EVERYTHING],
	};
}

/**
 * Every stop standing in `folder`; none when the reader has made none.
 * A folder `named` to pi is there whether or not anything was ever
 * stopped, so one that can't be read is said as unread. A file that
 * parses and holds no record (a list, a word, a number, nothing) is
 * named with the unreadable ones: it says nothing of a resume, so the
 * stop it stood for isn't let go on its word.
 */
export function standingStops(folder: string, named = false): Standing {
	let names: string[];
	try {
		names = readdirSync(folder).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder under the state folder: the reader has never stopped
		// anything.
		return { stops: [], unreadable: [], ...(named ? { unread: folder } : {}) };
	}
	const stops: Stop[] = [];
	const unreadable: string[] = [];
	for (const name of names.sort()) {
		try {
			const record: unknown = JSON.parse(
				readFileSync(join(folder, name), "utf8"),
			);
			if (!isRecord(record)) {
				unreadable.push(name);
				continue;
			}
			const stop = stopOf(record, name.slice(0, -".json".length));
			if (stop) stops.push({ ...stop, file: name });
		} catch {
			unreadable.push(name);
		}
	}
	return { stops, unreadable };
}

/**
 * Whether a stop of the person's stands at `place` that holds what a
 * session would do by itself, or the stops there can't be read: what
 * can't be read is taken as standing.
 */
export function aStopStands(place: StopsPlace): boolean {
	const now = standingStops(place.folder, place.named);
	return (
		now.unread !== undefined ||
		now.unreadable.length > 0 ||
		now.stops.some((stop) => !stop.shadow)
	);
}

/**
 * The folders no agent changes: the records under the state folder,
 * and the stops' own where pi was told one, which is no part of them.
 */
export function guardedFolders(place: StopsPlace, records: string): string[] {
	return place.named ? [records, place.folder] : [records];
}

/**
 * A reading of the stops in `place` that keeps the last stops it
 * could read while a named folder can't be read, so a stop standing
 * doesn't lapse because its folder went away for a moment. Where it
 * never read any, there are none to keep, and `unread` says so. A
 * named folder that lists while a record in it can't be read is unread
 * in part: a stop last read whose own record is the one that can't be
 * read stands beside those it reads now. Any other stop last read and
 * not read now was resumed, and is let go. A stop is told for a record
 * by the file it was read from, and one that says none by its id.
 */
export function stopsReader(
	place: StopsPlace = stopsPlace(),
	read: (folder: string, named: boolean) => Standing = standingStops,
): () => Standing {
	let last: readonly Stop[] = [];
	return () => {
		const now = read(place.folder, place.named);
		if (now.unread !== undefined) return { ...now, stops: last };
		if (place.named && now.unreadable.length > 0) {
			const read = new Set(now.stops.map((stop) => stop.id));
			const hidden = new Set(now.unreadable);
			last = [
				...now.stops,
				...last.filter(
					(stop) =>
						!read.has(stop.id) && hidden.has(stop.file ?? `${stop.id}.json`),
				),
			];
			return { ...now, stops: last, unread: place.folder };
		}
		last = now.stops;
		return now;
	};
}

/**
 * What to do with each reading of the stops so a folder that can't be
 * read is said: `unread` is told the folder, and the records in it
 * that can't be read, once each time it stops being readable and once
 * more each time those records are others, and `readAgain` once each
 * time it reads after that, and neither while it stays as it was.
 */
export function unreadSaid(say: {
	readonly unread: (folder: string, records: readonly string[]) => void;
	readonly readAgain: (folder: string) => void;
}): (standing: Standing) => void {
	let said: { readonly folder: string; readonly records: string } | undefined;
	return ({ unread, unreadable }) => {
		const records = unreadable.join("\n");
		if (unread === said?.folder && (!said || records === said.records)) {
			return;
		}
		const was = said;
		said = unread === undefined ? undefined : { folder: unread, records };
		if (unread !== undefined) say.unread(unread, unreadable);
		else if (was !== undefined) say.readAgain(was.folder);
	};
}

/** The most records a warning names before it counts the rest. */
const RECORDS_NAMED = 5;

/**
 * What a session is told of a named stops folder it can't read:
 * the folder itself where `records` names none, else those records.
 */
export function unreadWords(
	folder: string,
	records: readonly string[] = [],
): string {
	const opening = `Joel's safe-word stops can't be read whole: this pi was started to read them from ${folder},`;
	if (records.length === 0) {
		return `${opening} and that folder can't be read. A stop made since it last could be is not known here; the stops last read stand until it reads again.`;
	}
	const more = records.length - RECORDS_NAMED;
	const named = `${records.slice(0, RECORDS_NAMED).join(", ")}${more > 0 ? ` and ${more} more` : ""}`;
	return `${opening} and it holds what can't be read as a stop's record: ${named}. A stop last read from one of them stands until its file reads again, and a stop first written into one is not known here; every other stop there is held as it reads.`;
}

/** What a session is told once a named stops folder reads again. */
export function readAgainWords(folder: string): string {
	return `Joel's safe-word stops read again from ${folder}: the stops standing there are the ones held from now.`;
}

/** How a reach reads to a person, as the record wrote it. */
export function describeReach(reach: Reach): string {
	switch (reach.kind) {
		case "everything":
			return "everything";
		case "realm":
			return `the ${reach.name} realm`;
		case "pr":
			return `${reach.repo ?? ""}#${reach.number}`;
		case "branch":
			return `branch ${reach.name}${reach.repo ? ` of ${reach.repo}` : ""}`;
		case "repo":
			return reach.repo;
		case "quest":
			return reach.id;
		case "named":
			return `"${reach.name}"`;
	}
}

const EVERYTHING: Reach = { kind: "everything" };

/** A repository's `owner/name`, lowercased, or undefined for none. */
function repoName(text: string): string | undefined {
	const trimmed = text.trim().toLowerCase();
	return trimmed === "" ? undefined : trimmed;
}

function text(value: unknown): string | undefined {
	return typeof value === "string" && value !== "" ? value : undefined;
}
