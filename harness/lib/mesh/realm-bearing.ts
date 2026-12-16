/**
 * The realm's bearing: the person's standing words to every session of
 * a realm, read from the one file the realm's node keeps.
 *
 * A session used to read them from a hypha's README, and only where
 * its own hypha named that one or sat under a mark. Most cells are
 * started with no hypha above them, so most never read them at all. A
 * bearing is no hypha's: the node of the realm keeps one text, laid
 * whole at the machine no machine made (`mycelium bearing lay`), tells
 * it to each machine it makes, and writes it read-only beside its
 * socket as `<realm>.bearing`. Every session of the realm reads that
 * file as a standing context (lib/prompt): frozen into the system
 * prompt at its first turn, and after a laying told once, as the lines
 * taken out and the lines added against the frozen text, never the
 * whole again. It is about 9 KB, which each session's prompt then
 * holds.
 *
 * The file is named from the socket a session already knows: the
 * worker socket's folder on a machine that names one, which is the
 * only folder of the node's that a worker's sessions see, and else the
 * folder of the realm's own socket. Another realm's node writes
 * another file, so a session reads none of a realm it isn't in.
 *
 * What it can't tell is said as not known rather than as none: no file
 * and no socket is a node that hasn't started, and saying the words
 * gone and then whole again would pay for them twice.
 *
 * Known wrong: a pi begun whole inside a fence that empties the
 * runtime folder sees no file there and reads none.
 */

import { createHash } from "node:crypto";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import type { StandingContextWording } from "../prompt/index.ts";
import { nodeSocket, realmOf } from "./node.ts";
import { shownLines } from "./shown-line.ts";
import { workerSocket } from "./worker-socket.ts";

/** The most bytes a node lays as a bearing, and so the most read as one. */
export const MOST_BEARING_BYTES = 16_384;

/** How many letters of the text's sha256 a session is told it by. */
const SUM_SHOWN = 12;

const LABEL = "[The realm's bearing]";

/** Where a session finds its realm's bearing and the socket it lies beside. */
export interface RealmBearingPlaces {
	/** The file, or none where the session names no realm. */
	readonly file: () => string | undefined;
	/** The socket the file lies beside, which is there while its node serves. */
	readonly socket: () => string | undefined;
}

/** The socket of the realm's node as this session reaches it, if it names one. */
function socketOf(env: NodeJS.ProcessEnv): string | undefined {
	return workerSocket(env) ?? nodeSocket(env);
}

/**
 * The file a session's realm's bearing is read from, beside the socket
 * it reaches its node by, or none where it names no realm.
 */
export function realmBearingFile(
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	const realm = realmOf(env);
	const socket = socketOf(env);
	return realm === undefined || socket === undefined
		? undefined
		: join(dirname(socket), `${realm}.bearing`);
}

/** Where this session's realm's bearing lies, read from its environment. */
export function realmBearingPlaces(
	env: NodeJS.ProcessEnv = process.env,
): RealmBearingPlaces {
	return { file: () => realmBearingFile(env), socket: () => socketOf(env) };
}

/**
 * What a session reads of its realm's bearing at each turn: its words
 * whole, as laid; null where its node keeps none, or the session names
 * no realm; undefined where that can't be told now. The file is read
 * again only when it was written since, by where it is and when and
 * how long it was written: a node lays it whole and renames it into
 * place, so a laying is always another file.
 */
export function realmBearingReader(
	places: RealmBearingPlaces,
): () => string | null | undefined {
	let last: { stood: string; words: string | null } | undefined;
	return () => {
		const file = places.file();
		if (file === undefined) return null;
		const stood = standsAs(file);
		if (stood === undefined) {
			last = undefined;
			return nodeServes(places.socket()) ? null : undefined;
		}
		if (last?.stood !== stood) {
			const words = wordsAt(file);
			if (words === undefined) return undefined;
			last = { stood, words };
		}
		return last.words;
	};
}

/** How the realm's bearing reads in the prompt and when it is laid again. */
export const REALM_BEARING: StandingContextWording = {
	customType: "realm-bearing",
	inPrompt: (text) => `\n\n${LABEL} ${whole(text)}`,
	changed: (text, frozen) => {
		if (text === null) {
			return `${LABEL} Now: this realm's node keeps no bearing, so none is read. This supersedes the bearing given earlier.`;
		}
		if (frozen === null || frozen === undefined) {
			return `${LABEL} Now: ${whole(text)}\n\nThis supersedes any bearing given earlier.`;
		}
		return against(text, frozen);
	},
};

/**
 * The words whole, with what they are and where they were read from.
 * Never said to be the person's own: an unfenced session of theirs
 * may lay them, so a line is theirs only where it carries their words.
 */
function whole(text: string): string {
	return `This realm's bearing, for every session of it, whatever hypha it extends or none: one document its node keeps (sha256 ${sumOf(text)}), laid whole at the machine no machine made, by the person or an unfenced session of his there, and read here from this machine's copy. It is no hypha's rules and no peer's ask, and no message changes it. Where a line of it says a rule is the person's, it carries his words and their date:\n\n${cleaned(text)}`;
}

/**
 * A laying said against the words frozen into the prompt: the lines of
 * those that no longer stand and the lines that are new, or the words
 * whole where that is the shorter telling.
 */
function against(text: string, frozen: string): string {
	const laid = `${LABEL} The realm's bearing was laid again (sha256 ${sumOf(text)})`;
	const supersedes = "This supersedes any change to it said earlier.";
	const [before, after] = [linesOf(frozen), linesOf(text)];
	const [was, is] = [new Set(before), new Set(after)];
	const out = before.filter((line) => !is.has(line));
	const added = after.filter((line) => !was.has(line));
	if (out.length === 0 && added.length === 0) {
		return cleaned(text) === cleaned(frozen)
			? `${laid} and it is once more as it is in this prompt. ${supersedes}`
			: `${laid} with no line of it changed, only its spacing or order: the bearing in this prompt stands. ${supersedes}`;
	}
	const told = [...out, ...added].join("\n");
	if (told.length >= cleaned(text).length) {
		return `${laid}. Now: ${whole(text)}\n\nThis supersedes the bearing in this prompt and any change to it said earlier.`;
	}
	const gone =
		out.length === 0
			? ""
			: `\n\nThese lines of it in this prompt no longer stand:\n${out.join("\n")}`;
	const come =
		added.length === 0 ? "" : `\n\nThese lines are new:\n${added.join("\n")}`;
	return `${laid}.${gone}${come}\n\nEvery other line of it in this prompt stands. ${supersedes}`;
}

/** The lines of a bearing that say something, cleaned, each as written. */
function linesOf(text: string): string[] {
	return cleaned(text)
		.split("\n")
		.map((line) => line.trimEnd())
		.filter((line) => line.trim() !== "");
}

/**
 * A bearing's words with what a terminal would hide or act on left
 * out, line by line, its line breaks kept: they are handed to a model
 * whole, and the person reads the same file at a terminal.
 */
function cleaned(text: string): string {
	return text
		.trim()
		.split("\n")
		.map((line) => shownLines(line, MOST_BEARING_BYTES))
		.join("\n");
}

/** The opening of the sha256 of a bearing's bytes, as `sha256sum` says it. */
function sumOf(text: string): string {
	return createHash("sha256")
		.update(text, "utf8")
		.digest("hex")
		.slice(0, SUM_SHOWN);
}

/** Where a file is and when and how long it was written, or nothing where none is. */
function standsAs(file: string): string | undefined {
	try {
		const { ino, mtimeMs, size } = statSync(file);
		return `${file} ${ino} ${mtimeMs} ${size}`;
	} catch {
		// No file, or none this session may look at: nothing stands there.
		return undefined;
	}
}

/**
 * A bearing's words as its file holds them: null for one that says
 * nothing or is past what a node lays, undefined where it can't be
 * read now.
 */
function wordsAt(file: string): string | null | undefined {
	try {
		const bytes = readFileSync(file);
		if (bytes.length > MOST_BEARING_BYTES) return null;
		const words = bytes.toString("utf8");
		return words.trim() === "" ? null : words;
	} catch {
		// Gone or closed between the look and the read: not known now.
		return undefined;
	}
}

/** Whether a node serves the socket a bearing lies beside. */
function nodeServes(socket: string | undefined): boolean {
	return socket !== undefined && existsSync(socket);
}
