/**
 * A room's seat and the harness its node lays.
 *
 * On a room, a worker machine of the mycelium, pi's settings name no
 * package: the launcher resolves the node's harness link once, as a
 * session starts, and hands pi that store folder. So the install the
 * follower watches (follow.ts) never moves there, and a reload would
 * read the same folder again. On 5 December, by the delivery loop's
 * count, one seat of 94 ran the harness its node had laid (00DF4U
 * [84540fe6]): the rest ran the one they had started on, and only a
 * start made again by hand moved one.
 *
 * Only a new process takes a laid harness, and only the node may start
 * one in the seat's place: a worker's session can't write the file its
 * hold reads its next command from. So the seat asks its node on the
 * worker socket (`AgainOwn`, mycelium's PROTOCOL.md) to start its hold
 * again on the command that resumes its conversation, and then quits
 * as parked. A seat that asked and then stays asks the node to take
 * the naming back (`UnnameOwn`). This file holds the halves that touch
 * the machine: where the link leads, the asks of a seat's own hold
 * (the ask to end it among them, `EndOwn`), the command, and whether
 * that command would find the seat's conversation (`startMisses`). The
 * ask of who started the hold (`StartedOwn`) goes the same way, and is
 * read by lib/mesh/started-own.ts; so does the ask of where the hold
 * was begun (`HeldOwn`), which begins-held.ts judges a start by.
 *
 * Nothing here imports pi: a carry's arrival, which plain node runs,
 * puts these asks too. The folder a start reads, which pi alone says,
 * is start-reads.ts's.
 */

import { existsSync, realpathSync, statSync } from "node:fs";
import { createConnection } from "node:net";
import { basename, dirname, isAbsolute, join } from "node:path";
import { recordSays } from "../carry/begins.ts";
import { isGone } from "../files/errno.ts";
import { sessionFolderOf } from "../quest/reopening/carried.ts";
import { sitsInRemoved } from "../session/remade-folder.ts";
import { socketName } from "../socket-name.ts";
import type { LauncherWord, ReadFrom } from "./launcher-says.ts";
import { type LayMark, layMarkOf } from "./lay-mark.ts";

/** The link a room's node lays its harness under, read as a session starts. */
export const LAID_HARNESS = "/nix/var/nix/profiles/node-harness";

/**
 * The variable a room's launcher sets to `1` where it keeps a seat's
 * conversation across a start (its sessions folder on the room's disk,
 * under its hold's id). Without it a start made again opens an empty
 * conversation, so a seat that doesn't read it never asks.
 */
export const KEEPS_SESSIONS_ENV = "PI_ROOM_KEEPS_SESSIONS";

/**
 * Why a session stays where its launcher did not say so: what it is
 * told is what was said as it began, since a launcher laid since may
 * say it and this process still began without the word.
 */
export const LAUNCHER_UNSAID =
	"this machine's launcher did not say, as this session began, that it keeps a conversation across a start";

/**
 * That it keeps a conversation across a start, as a launcher says it:
 * in the file its machine lays, read as a session judges, and in the
 * variable above only where no file is laid (launcher-says.ts).
 */
export const KEEPS_SESSIONS: LauncherWord = {
	laid: "keeps-sessions",
	began: KEEPS_SESSIONS_ENV,
};

/**
 * Why a session stays where nothing says its launcher keeps a
 * conversation across a start, by where its words were read `from`.
 * Only one that read no file is told of how it began: where a file
 * is laid, a launcher that says so later is read at the next look.
 */
export function keepsUnsaid(from: ReadFrom): string {
	if (from === "began") return LAUNCHER_UNSAID;
	return from === "file"
		? "this machine's launcher does not say, in the file it lays, that it keeps a conversation across a start"
		: "the file this machine's launcher lays can't be read, which leaves unsaid that it keeps a conversation across a start";
}

/**
 * The variable a room's launcher sets to `1` where it begins a start
 * made again in the folder a carried session arrived in: it asks
 * `pi-carry begins` which folder the record of the id it is given
 * runs in, enters it and names the folder pi keeps for it, as it does
 * at the arrival. Without it such a start reads pi's sessions folder
 * alone, so a carried seat that doesn't read it never asks.
 */
export const BEGINS_CARRIED_ENV = "PI_ROOM_BEGINS_CARRIED";

/** That, as a launcher says it in the file its machine lays too. */
export const BEGINS_CARRIED: LauncherWord = {
	laid: "begins-carried",
	began: BEGINS_CARRIED_ENV,
};

/**
 * That it starts a session on a harness tree of the session's own, in
 * place of the harness its node laid, where the start names one
 * (`--harness-tree` and the tree's harness folder), and on the laid
 * harness again at the next start that names none. Only a launcher
 * that says so is asked: any other refuses a word it doesn't know.
 */
export const TAKES_TREE: LauncherWord = {
	laid: "takes-harness-tree",
	began: "PI_ROOM_TAKES_HARNESS_TREE",
};

/** The word a start names a harness tree after. */
const HARNESS_TREE_FLAG = "--harness-tree";

/**
 * Whether `why` holds a node's refusal of a command it doesn't take,
 * as one from before it took a harness tree answers a start that
 * names one.
 */
export function fromBeforeTree(why: string): boolean {
	return why.includes("a command named for a hold is pi");
}

/** What a seat on such a room puts the launcher's question with. */
export interface BeginsCarried {
	/** The id the start made again will name its session by. */
	readonly session: string;
	/**
	 * What the launcher's own asking is answered with for that id: the
	 * folder, or nothing (begins-asked.ts, `askBegins`).
	 */
	readonly asks: (session: string) => string | undefined;
}

/**
 * What the launcher needs of a laid harness before it starts a session
 * on it: the fence's own extensions. One without them is passed over
 * for the image's, so starting again for it would start nothing new.
 */
const NEEDED = [
	"extensions/sandbox-file-interceptor/index.ts",
	"extensions/shell-workflow/index.ts",
	"extensions/secret-scrub-interceptor/index.ts",
];

/** The first of those that the harness at `root` lacks, or nothing. */
export function lacksNeeded(root: string): string | undefined {
	return NEEDED.find((file) => !existsSync(join(root, file)));
}

/**
 * The harness `link` leads to, when it is another than the one
 * `running` and one the launcher would start a session on; nothing
 * where there is no link, it leads here, or it leads to less. Nothing
 * either where this pi runs no harness laid as that one is, beside it
 * in the same store: one run from a tree on purpose is not the
 * launcher's to move, as the install's follower leaves a tree alone.
 */
export function laidElsewhere(
	running: string,
	link: string = LAID_HARNESS,
): string | undefined {
	let laid: string;
	try {
		laid = realpathSync(link);
	} catch {
		// No link, or one that leads nowhere: nothing is laid.
		return undefined;
	}
	const runs = real(running);
	if (laid === runs || dirname(laid) !== dirname(runs)) return undefined;
	return NEEDED.every((file) => existsSync(join(laid, file)))
		? laid
		: undefined;
}

function real(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// A folder that has gone is still the one this process runs, in
		// the store it was laid in.
		try {
			return join(realpathSync(dirname(path)), basename(path));
		} catch {
			// Its store has gone too.
			return path;
		}
	}
}

/**
 * Why a room's seat is neither started again nor parked where a start
 * made again wouldn't find its conversation.
 */
export const START_MISSES =
	"its conversation lies where a start made again on its room doesn't read it, as one a carry brought does";

/** Why neither is done where that can't be told. */
export const START_UNREAD =
	"where its conversation lies, or where a start made again on its room would read it, can't be told";

/**
 * Why a start made again on a room wouldn't find the conversation in
 * `sessionFile`, or nothing where it would.
 *
 * A room's launcher starts a seat again as `pi --session ID` and
 * nothing more: read from the one folder it names, `startReads`, and
 * begun in its hold's folder. pi reads only the records lying directly
 * in the folder it is named. A session a carry brought lies in a
 * folder of its own beneath, named for where it arrived, so the start
 * finds no record. On 8 December a hub carried to a room quit for a
 * laid harness, nothing came back, and it was out for seventeen
 * minutes until a hand found it. So a seat asks for a start, or parks,
 * only where its record lies directly in that folder, and never where
 * no record is named or either folder can't be read: an exit nothing
 * undoes is refused on what can't be told.
 *
 * A record a hand lays in that folder afterwards passes, though it
 * still names the folder it arrived in as where it runs, and pi asks
 * of such a start whether to fork it. Only a hand's copy has that
 * shape, and whoever lays it sets the folder it names.
 *
 * Where the launcher begins a carried session's start in the folder
 * it arrived in (`begins`, {@link BEGINS_CARRIED_ENV}), a record
 * beneath passes too, when it is the one the launcher's own asking is
 * answered with: the seat puts that question to the program the
 * launcher asks, for the id the start will name, so it goes only
 * where that start would follow. What it is answered holds for that
 * moment: a record laid beside it afterwards, or another launcher or
 * program under a seat that waits long for its start, as a parked one
 * does, is not seen.
 */
export function startMisses(
	sessionFile: string | undefined,
	startReads: string,
	begins?: BeginsCarried,
): string | undefined {
	if (sessionFile === undefined) return START_UNREAD;
	let reads: string;
	let lies: string;
	try {
		reads = realpathSync(startReads);
		lies = realpathSync(dirname(sessionFile));
	} catch {
		// A folder that isn't there holds no record a start could read.
		return START_UNREAD;
	}
	if (lies === reads) return undefined;
	return begins !== undefined &&
		beginsWhereItLies(sessionFile, reads, lies, begins)
		? undefined
		: START_MISSES;
}

/**
 * Why a room's seat asks for no start made again where the folder it
 * runs in is gone.
 */
export const FOLDER_GONE =
	"the folder it runs in is gone, where a start made again would begin";

/**
 * Why not where that folder was removed and one stands at its path
 * again: a holder keeps the folder it began in, not the path.
 */
export const FOLDER_REMADE =
	"the folder it runs in was removed, whatever stands at its path now, and a start made again may begin in the removed one";

/** Why not where that can't be told. */
export const FOLDER_UNREAD =
	"whether the folder it runs in still stands can't be told";

/** How {@link folderMisses} reads the folder; the machine's own by default. */
export interface FolderReads {
	readonly stat?: (path: string) => { isDirectory(): boolean };
	/** Whether the kernel names the folder this process sits in removed. */
	readonly removed?: () => boolean;
}

/**
 * Why a start made again on a room would have nowhere to begin, or
 * nothing where the folder the seat runs in still stands.
 *
 * A room's node starts a seat again in its hold's folder, the one its
 * pi runs in. A seat whose work is done may sit on for days with that
 * folder removed under it. On 9 December such a seat heard of a laid
 * harness, asked, was told yes and quit, and nothing came back. So a
 * seat asks for a start only where that folder stands as a folder, by
 * a whole path, and never where it can't be told.
 *
 * Nor where the kernel names the folder this pi sits in removed,
 * though one stands at its path again: a holder that has run for hours
 * keeps the folder it began in, not the path (session/remade-folder.ts),
 * and whether a room's hold enters the path afresh is not read from
 * here. A park's own way out is another's (session/park.ts) and asks
 * nothing of this.
 */
export function folderMisses(
	folder: string | undefined,
	{ stat = statSync, removed = sitsInRemoved }: FolderReads = {},
): string | undefined {
	// A path that isn't whole names a folder only from where this pi
	// sits, which is the very thing in question.
	if (folder === undefined || !isAbsolute(folder)) return FOLDER_UNREAD;
	try {
		if (!stat(folder).isDirectory()) return FOLDER_GONE;
	} catch (error) {
		// Nothing there, or a file along the way, is a folder gone; any
		// other failure says nothing of it either way.
		return isGone(error) ? FOLDER_GONE : FOLDER_UNREAD;
	}
	return removed() ? FOLDER_REMADE : undefined;
}

/**
 * Whether the record in `sessionFile`, lying in `lies`, is the one a
 * launcher that asks where a carried session begins is led to: it is
 * the record of the id the start names, and the folder that id is
 * answered with is the one pi keeps `lies` for.
 */
function beginsWhereItLies(
	sessionFile: string,
	reads: string,
	lies: string,
	{ session, asks }: BeginsCarried,
): boolean {
	if (recordSays(sessionFile)?.id !== session) return false;
	const answered = asks(session);
	return answered !== undefined && sessionFolderOf(reads, answered) === lies;
}

/**
 * What the node answered an ask to start a hold again: a refusal with
 * the mark its pacing of a newly laid harness put on it, where it put
 * one (lay-mark.ts).
 */
export type AgainAnswer =
	| { readonly ok: true; readonly held: string }
	| { readonly ok: false; readonly why: string; readonly lay?: LayMark };

/** How long the node gets to answer before the ask is given up. */
const ANSWERS_WITHIN_MS = 10_000;

/** The most of an answer read: a line longer than this is no answer. */
const MOST_ANSWER = 16 * 1024;

/** The most of a node's refusal kept, as one line. */
const MOST_WHY = 300;

/**
 * Ask the node at `socket` to start the hold this process runs in again
 * on `command`, at once as that hold's program next exits as parked.
 * The ask opens a connection of its own and is its only line, as the
 * node takes it. Answers the hold's id, or why not: the node's own
 * words where it refused, and what failed where it never answered.
 */
export function askAgain(
	socket: string,
	command: readonly string[],
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<AgainAnswer> {
	return asked(
		socket,
		{ AgainOwn: { command, at_once: true } },
		"Named",
		withinMs,
	);
}

/**
 * Ask the node at `socket` to name `command` as what the hold this
 * process runs in starts with at its next wake, and no sooner: the node
 * writes no wake of its own, so a hold that parks stays parked until
 * something wakes it. For a session that parks or is carried away,
 * whose hold waits (lib/mesh/own-hold.ts). Asked and answered as
 * {@link askAgain} is.
 */
export function nameAgain(
	socket: string,
	command: readonly string[],
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<AgainAnswer> {
	return asked(
		socket,
		{ AgainOwn: { command, at_once: false } },
		"Named",
		withinMs,
	);
}

/**
 * Ask the node at `socket` to take back what this process's hold was
 * named to start again with: the command, and the wake and parked word
 * where the node's own naming wrote them. For a seat that asked and
 * then stays, so that its hold starts nothing it no longer means. The
 * node answers the hold's id whether or not anything was named, so a
 * seat also asks it first, to know its node can take a naming back.
 */
export function takeBackAgain(
	socket: string,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<AgainAnswer> {
	return asked(socket, { UnnameOwn: {} }, "Unnamed", withinMs);
}

/** What the node answered an ask to end the hold a process runs in. */
export type EndAnswer =
	| { readonly ok: true }
	| { readonly ok: false; readonly why: string };

/**
 * Ask the node at `socket` to end the hold this process runs in, which
 * it answers `{"Ok": "Ending"}` before it begins. For a seat that
 * quits for good after its hold was marked parked: nothing takes that
 * mark back, and an exit after an end was asked is an end all the same.
 */
export async function endOwn(
	socket: string,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<EndAnswer> {
	const answer = await asked(socket, { EndOwn: {} }, "Ending", withinMs);
	return answer.ok ? { ok: true } : answer;
}

/**
 * Ask the node at `socket` to mark the hold this process runs in
 * parked and to wake it at `wakesAt`, an RFC 3339 time, where nothing
 * woke it before: the time a session names as its quiet will have run
 * its mission's stretch (lib/mesh/own-wake.ts), which only its node
 * can act on where the session may write no wake file. It answers
 * `{"Ok": "Parked"}`. A node from before the time parks the hold and
 * passes the time over; one from before the ask refuses it. Given no
 * time the ask names none, and the node keeps none for the hold: for
 * a carry's landing that parks a session that named none
 * (../carry/parked-node.ts), which asks the node itself either way.
 *
 * Only a refusal in the node's own words says the hold isn't parked.
 * Where it hung up, stayed silent or answered what doesn't read, the
 * answer is `unanswered`: the node may have marked the hold all the
 * same, so a caller must leave standing what a parked hold needs.
 */
export async function parkOwn(
	socket: string,
	wakesAt: string | undefined,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<ParkAnswer> {
	const ask = { ParkOwn: wakesAt === undefined ? {} : { wakes_at: wakesAt } };
	let refused = false;
	const answer = await said<AgainAnswer>(socket, ask, withinMs, (line) => {
		const read = answered(line, "Parked");
		refused = !read.ok && refuses(line);
		return read;
	});
	if (answer.ok) return { ok: true };
	return refused
		? { ok: false, why: answer.why }
		: { ok: false, why: answer.why, unanswered: true };
}

/** What the node answered an ask to park the hold a process runs in. */
export type ParkAnswer =
	| { readonly ok: true }
	| {
			readonly ok: false;
			readonly why: string;
			/** It never said whether it parked the hold. */
			readonly unanswered?: true;
	  };

/** What the node answered an ask of who started the hold a process runs in. */
export type StartedAnswer =
	| { readonly ok: true; readonly said: unknown }
	| { readonly ok: false; readonly why: string };

/**
 * Ask the node at `socket` who started the hold this process runs in
 * (`StartedOwn`), which it answers from its own book of starts and
 * writes nothing for. Answers the line it said, read as JSON and no
 * further, or why none came.
 */
export function askStarted(
	socket: string,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<StartedAnswer> {
	return said<StartedAnswer>(socket, { StartedOwn: {} }, withinMs, (line) => {
		try {
			return { ok: true, said: JSON.parse(line) };
		} catch {
			return { ok: false, why: "its node answered what doesn't read" };
		}
	});
}

/** How long the node gets to say where a hold was begun. */
const HELD_IN_WITHIN_MS = 3_000;

/**
 * The most of a hold's own telling read: it says the words the hold
 * was started with, which for a sprout are a whole brief.
 */
const MOST_HELD = 256 * 1024;

/**
 * Ask the node at `socket` for the folder the hold this process runs
 * in was begun in (`HeldOwn`), which it answers from the hold's own
 * record and writes nothing for. A seat sits inside its fence and
 * can't see its holder, so this is the one word it has of where a
 * launcher that begins a start where its hold was begun would begin
 * it (begins-held.ts). Answers nothing where the node says none: one
 * from before the ask, one that didn't answer in time, a hold with no
 * whole path for a folder.
 */
export async function askHeldIn(
	socket: string,
	withinMs: number = HELD_IN_WITHIN_MS,
): Promise<string | undefined> {
	const answer = await said<{ ok: true; folder: string }>(
		socket,
		{ HeldOwn: {} },
		withinMs,
		(line) => {
			let folder: unknown;
			try {
				folder = field(
					field(field(JSON.parse(line), "Ok"), "HeldOwn"),
					"folder",
				);
			} catch {
				// Not a line that reads: no folder is told.
				folder = undefined;
			}
			return typeof folder === "string" && isAbsolute(folder)
				? { ok: true, folder }
				: { ok: false, why: "its node named no folder its hold was begun in" };
		},
		MOST_HELD,
	);
	return answer.ok ? answer.folder : undefined;
}

/**
 * Ask the node at `socket` the mark the person's own machine keeps of
 * whether they are there (`HereMark`), which it answers from what its
 * link last brought it and writes nothing for. The ask is the bare
 * word, as the node takes an ask with nothing to say beside it.
 * Answers the line it said, read as JSON and no further, or why none
 * came.
 */
export function askHereMark(
	socket: string,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<StartedAnswer> {
	return said<StartedAnswer>(socket, "HereMark", withinMs, (line) => {
		try {
			return { ok: true, said: JSON.parse(line) };
		} catch {
			return { ok: false, why: "its node answered what doesn't read" };
		}
	});
}

/**
 * What the node answered an ask for the record of the hold a process
 * runs in: the command it starts with and, where the node says one,
 * the session it holds as that hold's own (`own_session`). A node
 * from before that word says none, as does one that holds none so.
 * And, only where its node says so ({@link FROM_MADE_ALIKE}), that
 * the machine the hold's session left was made by the machine that
 * made this one.
 */
export type HeldAnswer =
	| {
			readonly ok: true;
			readonly command: readonly string[];
			readonly ownSession?: string;
			readonly madeAlike?: true;
	  }
	| { readonly ok: false; readonly why: string };

/**
 * The key by which a node says, of a hold whose start landed a
 * carried session parked, that the machine the session left was made
 * by the machine that made this one: by its own book of starts and
 * its own record of that machine, never by the words the hold was
 * started with. It says the key only where that is so, and true;
 * anything else, and a node from before the key, reads as not said.
 * It vouches for the two machines and for nothing they share: what a
 * reader takes from it is that reader's own rule (as the cache
 * carry's, ../carry/parked-warm.ts).
 */
const FROM_MADE_ALIKE = "from_made_alike";

/**
 * Ask the node at `socket` for the record its holder keeps of the hold
 * this process runs in (`HeldOwn`), which it answers to any process in
 * that hold and writes nothing for. Answers the command that hold
 * starts with, as the record says it, with the hold's own session
 * where the node says it and whether it says the machine the hold's
 * session left was made as this one was, or why none was read.
 */
export function askHeld(
	socket: string,
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<HeldAnswer> {
	return said<HeldAnswer>(socket, { HeldOwn: {} }, withinMs, (line) => {
		const unread: HeldAnswer = {
			ok: false,
			why: "its node answered what doesn't read",
		};
		let heard: unknown;
		try {
			heard = JSON.parse(line);
		} catch {
			return unread;
		}
		const record = field(field(heard, "Ok"), "HeldOwn");
		const command = field(record, "command");
		if (
			Array.isArray(command) &&
			command.every((word) => typeof word === "string")
		) {
			const own = field(record, "own_session");
			return {
				ok: true,
				command,
				...(typeof own === "string" ? { ownSession: own } : {}),
				...(field(record, FROM_MADE_ALIKE) === true ? { madeAlike: true } : {}),
			};
		}
		const why = field(heard, "Err");
		return typeof why === "string" ? { ok: false, why: oneLine(why) } : unread;
	});
}

/** A node's refusal as one line, no longer than is kept. */
function oneLine(why: string): string {
	return why.replace(/\s+/g, " ").trim().slice(0, MOST_WHY);
}

/**
 * One ask on a connection of its own, its only line, answered in one:
 * the hold's id under `{"Ok": {<ok>: {"held": id}}}`, an ending or a
 * park as `{"Ok": "Ending"}` or `{"Ok": "Parked"}` with no id, or why
 * not.
 */
function asked(
	socket: string,
	ask: Record<string, unknown>,
	ok: Done,
	withinMs: number,
): Promise<AgainAnswer> {
	return said<AgainAnswer>(socket, ask, withinMs, (line) => answered(line, ok));
}

/**
 * One ask on a connection of its own, its only line: the node's one
 * line back as `read` takes it, or why none came.
 */
function said<T>(
	socket: string,
	ask: Record<string, unknown> | string,
	withinMs: number,
	read: (line: string) => T | { ok: false; why: string },
	most: number = MOST_ANSWER,
): Promise<T | { ok: false; why: string }> {
	return new Promise((resolve) => {
		const connection = createConnection(socketName(socket));
		let heard = "";
		const settle = (answer: T | { ok: false; why: string }) => {
			clearTimeout(late);
			connection.destroy();
			resolve(answer);
		};
		const late = setTimeout(
			() =>
				settle({
					ok: false,
					why: `its node didn't answer in ${Math.round(withinMs / 1000)} s`,
				}),
			withinMs,
		);
		connection.setEncoding("utf8");
		connection.on("connect", () => {
			connection.write(`${JSON.stringify(ask)}\n`);
		});
		connection.on("data", (chunk: string) => {
			heard += chunk;
			const end = heard.indexOf("\n");
			if (end >= 0) settle(read(heard.slice(0, end)));
			else if (heard.length > most) {
				settle({ ok: false, why: "its node answered what doesn't read" });
			}
		});
		connection.on("error", (error) =>
			settle({
				ok: false,
				why: `its node's worker socket couldn't be asked: ${error.message}`,
			}),
		);
		connection.on("close", () =>
			settle({ ok: false, why: "its node hung up without an answer" }),
		);
	});
}

/** Whether `line`, a node's one line back, is a refusal in its own words. */
function refuses(line: string): boolean {
	try {
		return typeof field(JSON.parse(line), "Err") === "string";
	} catch {
		// A line that doesn't read refuses nothing.
		return false;
	}
}

/** The word a node answers an ask done with. */
type Done = "Named" | "Unnamed" | "Ending" | "Parked";

/** One line of the node's, read as an answer to the ask. */
function answered(line: string, ok: Done): AgainAnswer {
	let said: unknown;
	try {
		said = JSON.parse(line);
	} catch {
		return { ok: false, why: "its node answered what doesn't read" };
	}
	const done = field(said, "Ok");
	const bare = ok === "Ending" || ok === "Parked";
	if (bare && done === ok) return { ok: true, held: "" };
	const held = bare ? undefined : field(field(done, ok), "held");
	if (typeof held === "string") return { ok: true, held };
	const why = field(said, "Err");
	if (typeof why !== "string") {
		return { ok: false, why: "its node answered what doesn't read" };
	}
	const lay = layMarkOf(said);
	return {
		ok: false,
		why: oneLine(why),
		...(lay === undefined ? {} : { lay }),
	};
}

function field(value: unknown, name: string): unknown {
	return typeof value === "object" && value !== null
		? Reflect.get(value, name)
		: undefined;
}

/** The flags a room's node lets a seat's start name, each with one value. */
const NAMED_FLAGS = new Set([
	"--model",
	"--models",
	"--provider",
	"--thinking",
]);

/**
 * The command a seat names to be started again with, as its node's
 * screen takes it (KP0L6A, 5 December): `pi`, `--session`, the
 * session's bare id, then each model flag at most once with its value
 * as a word of its own. `carried` is those flags as this pi was started
 * with them (`restartCommand`'s), where one may be said twice or as
 * `--flag=value`: the last said wins, as pi reads them. A harness
 * `tree` the start is to load is named last, where the node's screen
 * takes it and from where the launcher takes it out ({@link TAKES_TREE}).
 */
export function againCommand(
	session: string,
	carried: readonly string[],
	tree?: string,
): string[] {
	const flags = new Map<string, string>();
	for (let at = 0; at < carried.length; at += 1) {
		const word = carried[at] ?? "";
		const cut = word.indexOf("=");
		const flag = cut < 0 ? word : word.slice(0, cut);
		if (!NAMED_FLAGS.has(flag)) continue;
		if (cut >= 0) flags.set(flag, word.slice(cut + 1));
		else {
			const value = carried[at + 1];
			if (value === undefined) break;
			flags.set(flag, value);
			at += 1;
		}
	}
	return [
		"pi",
		"--session",
		session,
		...[...flags].flat(),
		...(tree === undefined ? [] : [HARNESS_TREE_FLAG, tree]),
	];
}

/** Whether a refusal is a node's from before it took the ask. */
export function fromBeforeAgain(why: string): boolean {
	return why.startsWith("not an ask of the worker socket");
}
