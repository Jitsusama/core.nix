/**
 * The checkout a session was started in, as its own carry takes it.
 *
 * A session's carry takes the trees the work tool's records say it
 * holds, and with the last of its hypha's sessions those its hypha
 * lists (quest-trees-along.ts). The folder a person started it in is
 * on neither where it is a checkout of their own, so the carry took
 * nothing of it, and the session arrived without the branch it was
 * working on.
 *
 * So where that folder lies in a checkout that holds work of its own
 * and the carry can bring whole (start-folder.ts), it goes as one
 * more tree: bundled and patched where it stands, as any tree is, and
 * named in the done file at a place of its own in the work tool's
 * trees (start-placed.ts), where the arrival makes it and files it as
 * the session's, under the carry's own record, which no sweep or
 * release of the work tool's takes. On the machine it leaves no record is written for it and
 * none of its files, branches or settings changes: a record would
 * read to a sweep as the session's to remove, and the checkout is the
 * person's, with other sessions and other worktrees standing in it.
 * All that lands there is the loose objects git writes as the patch
 * of its changes is made, which nothing names and git's own tidying
 * takes. Settling judges the place the done file names, where nothing
 * stands on this machine, so it lets go of nothing and the checkout
 * stays.
 *
 * A checkout whose git settings a fenced command can write is read
 * and taken through runs inside the session's own fence
 * (start-fenced.ts), since git started in it as the person would
 * start what those settings name. Where the session's commands run
 * in no fence there is nothing to read it in: it stays, the session
 * goes as it always did, and is told so before it leaves
 * ({@link StartStays}).
 *
 * A file in it that was never added goes only where it was made or
 * changed since the session began (older-files.ts): an older one is
 * left out of its patch, and the session is told how many stayed and
 * their names. One that would go is read for a credential first
 * (credential-files.ts), and stays the same way where it reads as
 * one or can't be read. A checkout holding nothing but such files
 * goes with no carry, and its session is told the same.
 *
 * A checkout the carry can't bring whole keeps the session where it
 * is, saying why, where before the session left without it. A folder
 * in no such checkout, in one that goes by another road, or in one
 * that holds nothing of its own, changes nothing: the session goes as
 * it always did.
 */

import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { codesShown } from "../../mesh/one-line.ts";
import { automatedText } from "../automated.ts";
import { sandboxFor } from "../sandbox/sandbox.ts";
import { shellHere } from "../shell/shell-here.ts";
import { type Kept, keptSaid } from "./credential-files.ts";
import type { Fenced } from "./fenced-ran.ts";
import { fencedFor } from "./fenced-run.ts";
import { nameFor } from "./handed-name.ts";
import { withinHome } from "./handover.ts";
import { folderAt } from "./held-once.ts";
import { messageOf } from "./message.ts";
import type { Went } from "./never-added.ts";
import { type Older, olderSaid } from "./older-files.ts";
import { fencedRead } from "./start-fenced.ts";
import type { StartFolder, StartPlaces } from "./start-folder.ts";
import {
	addedSaid,
	linkedSaid,
	startFolderRead,
	startReads,
} from "./start-folder.ts";
import {
	type FencedFor,
	type StartPlaced,
	type StartStays,
	startGoing,
} from "./start-placed.ts";

/** The checkout a session was started in, as its carry takes it. */
export interface StartTaken extends StartPlaced {
	/** How many worktrees are linked to it, which stay where they are. */
	readonly linked: number;
	/** How many files in it were never added, which go with its changes. */
	readonly added: number;
	/** Those never added that stay in it for their age; absent where none does. */
	readonly older?: Older;
	/** Those that would have gone and stay as read for a credential, or unread; absent where none does. */
	readonly kept?: Kept;
}

/** Why a checkout only a fenced read may read stays, where no fence is laid. */
const NO_FENCE =
	"Its git settings are ones a sandboxed command can write, since it lies in none of the folders under home the fence keeps a repository's settings read-only in, and git started in it outside a fence would start what they name. A carry reads such a checkout inside its session's own fence, and this session's commands run in none. A checkout under ~/src goes.";

/** The runs inside the fence of a session started in a folder, or nothing where no fence is laid for it. */
export type FenceOf = (place: {
	readonly session: string;
	readonly cwd: string;
}) => Promise<Fenced | undefined>;

/** The fence this process's sessions run their commands in. */
const fenceHere: FenceOf = (place) => fencedFor(place, sandboxFor(), shellHere);

/**
 * The checkout `stands` names, read inside its session's fence as
 * `fence` lays it for `place`, and the runs that read it; nothing
 * where no fence is laid. A fence that is laid and couldn't be
 * started reads as a checkout that couldn't be read, which keeps its
 * session: taken for no fence, it would go without its work.
 */
async function readFenced(
	fence: FenceOf,
	place: { readonly session: string; readonly cwd: string },
	folder: string,
	began: StartPlaces["began"],
	reads: boolean,
): Promise<
	{ readonly read: StartFolder; readonly fenced?: FencedFor } | undefined
> {
	let fenced: FencedFor | undefined;
	try {
		const runs = await fence(place);
		// A read for a credential is asked after a start: where none is
		// said it is asked as unknown, and every file never added stays.
		const since = began ?? (reads ? "unknown" : undefined);
		fenced =
			runs === undefined || since === undefined
				? runs
				: {
						...runs,
						began: since,
						...(reads ? { reads: true as const } : {}),
					};
	} catch (error) {
		return {
			read: {
				kind: "unread",
				why: `Its read is run inside this session's fence, which couldn't be started: ${messageOf(error)}.`,
			},
		};
	}
	if (fenced === undefined) return undefined;
	return { read: await fencedRead(fenced, folder), fenced };
}

/** Throws, saying why, where `read`, of the checkout `cwd` lies in, keeps its session here. */
function keptFor(cwd: string, read: StartFolder): void {
	if (read.kind !== "refused" && read.kind !== "unread") return;
	throw new Error(
		`the checkout this session was started in, ${codesShown(folderAt(cwd))}, ${read.kind === "refused" ? "can't go with it whole" : "couldn't be read"}, so nothing was carried: ${read.why}`,
	);
}

/**
 * What the carry of `session`, started in `cwd`, takes of the checkout
 * that folder lies in, by its folder: nothing where a tree among
 * `taken`, those it takes already, holds it, or where no carry takes
 * it so or it holds nothing of its own. One a fenced command can
 * write the settings of is read inside the session's fence, as
 * `fence` lays it, and answered as staying where none is laid; so
 * is one that holds nothing but files never added older than the
 * session `places` says the start of. Throws, saying why, where it
 * is a checkout the carry can't bring whole or can't read.
 */
export async function startTakenBy(
	session: string,
	cwd: string,
	taken: readonly string[],
	places: StartPlaces,
	exec: Exec = startReads(),
	fence: FenceOf = fenceHere,
): Promise<StartTaken | StartStays | undefined> {
	const real = folderAt(cwd);
	const holds = (tree: string) => {
		const folder = folderAt(tree);
		return real === folder || real.startsWith(`${folder}/`);
	};
	if (taken.some(holds)) return undefined;
	let went: readonly Went[] | undefined;
	const stands = await startFolderRead(exec, cwd, {
		...places,
		went: (files) => {
			went = files;
		},
	});
	let read: StartFolder = stands;
	let fenced: FencedFor | undefined;
	if (stands.kind === "fenced") {
		const place = { session, cwd: real };
		const inside = await readFenced(
			fence,
			place,
			stands.folder,
			places.began,
			places.reads !== undefined,
		);
		if (inside === undefined) return { folder: stands.folder, stays: NO_FENCE };
		({ read, fenced } = inside);
	}
	keptFor(cwd, read);
	if (read.kind === "clean" && read.left !== undefined) {
		return {
			folder: read.left.folder,
			stays: `It holds no commit of its own and no change to a file git tracks for a carry to take.${olderSaid(read.left)}${keptSaid(read.left.kept)}`,
			...(read.left.kept === undefined ? {} : { kept: read.left.kept }),
		};
	}
	if (read.kind !== "brought") return undefined;
	const place = join(places.trees, nameFor(read.folder, session));
	const { folder, linked, added, older, kept } = read;
	return {
		folder,
		place,
		linked,
		inside: [...read.inside, ...(older?.names ?? []), ...(kept?.names ?? [])],
		added,
		...(older === undefined ? {} : { older }),
		...(kept === undefined ? {} : { kept }),
		...(fenced === undefined ? {} : { fenced }),
		...(fenced !== undefined || went === undefined ? {} : { went }),
		...(fenced !== undefined || places.reads === undefined
			? {}
			: { read: true as const }),
	};
}

/** Every tree that goes with a session: its own, its hypha's, and its start folder. */
export function goesWith(gathered: {
	readonly trees: readonly string[];
	readonly along: readonly string[];
	readonly start?: StartTaken | StartStays | undefined;
}): string[] {
	const { trees, along } = gathered;
	const start = startGoing(gathered.start);
	return [...trees, ...along, ...(start === undefined ? [] : [start.folder])];
}

/** What a session is told of the checkout it was started in: that its carry takes it, or that it stays and why. */
export function saidOfStart(
	start: StartTaken | StartStays,
	home: string,
): string {
	const began = `This session was started in a checkout of its own, ${codesShown(start.folder)}, on no record of the work tool's`;
	if ("stays" in start) {
		return `${began}, and its carry took nothing of it: its branch, its commits no remote has and its changes stay on the machine it left, in that checkout as it is. ${start.stays}`;
	}
	return `${began}, so its carry takes it by its folder: its branch, its commits no remote has and its changes${addedSaid(start.added)} arrive as a tree of this session's own at ${codesShown(withinHome(start.place, home))}, where it starts. The checkout on the machine it left stays as it is${linkedSaid(start.linked)}.${olderSaid(start.older)}${keptSaid(start.kept)}`;
}

/**
 * Tells the session through `note` that its carry takes the checkout
 * it was started in, and what stays, or that the checkout stays and
 * why, before its log is carried, so it reads it where it arrives,
 * and answers whether it was told, so a carry that then doesn't go
 * can say so; nothing where there is none to speak of or no way to
 * say it. A carry never stops for what it says.
 */
export async function tellOfStart(
	start: StartTaken | StartStays | undefined,
	home: string,
	note: ((text: string) => void | Promise<void>) | undefined,
): Promise<boolean> {
	if (start === undefined || note === undefined) return false;
	try {
		await note(
			automatedText(
				"stays" in start
					? "a carry left the checkout it was started in"
					: "a carry took the checkout it was started in",
				saidOfStart(start, home),
			),
		);
		return true;
	} catch {
		// Said or not, the carry goes on.
		return false;
	}
}
