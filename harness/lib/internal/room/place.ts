/**
 * Where a cloud room's sessions keep the work tool's trees, and the
 * folders every session seated on one shares, by the room's layout
 * (`layout.ts`): its root, the bare repository there whose objects
 * mark it, and the trees folder beside it.
 *
 * It stood in `../paths.ts` until the layout became a config's to
 * tell: the config is found by that file's folders, so what reads the
 * config can't be read by it.
 */

import { randomUUID } from "node:crypto";
import {
	accessSync,
	constants,
	linkSync,
	lstatSync,
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { PACKAGE_DIR, roomsOwn, stateDir } from "../paths.ts";
import { WORKSPACES_FOLDER } from "../quest/workspace/workspace-root.ts";
import {
	type RoomLayout,
	roomLayout,
	roomMark,
	roomStore,
	roomTrees,
	roomWork,
} from "./layout.ts";

/** What a room's folders are, as far as where the work tool keeps its own. */
export interface RoomDisk {
	/** The device `path` lies on, or undefined when nothing is there. */
	readonly deviceOf: (path: string) => number | undefined;
	/** Whether `path` is a folder, not a link to one. */
	readonly isFolder: (path: string) => boolean;
	/** Whether anything, a link to nothing included, stands at `path`. */
	readonly stands: (path: string) => boolean;
	/**
	 * The lane's own id, kept in its home's state folder, which fenced
	 * commands can't write, and made there the first time it is asked.
	 */
	readonly laneId: () => string | undefined;
	/**
	 * Whether this account may make a folder in `folder`; taken as yes
	 * where a disk can't say.
	 */
	readonly makesIn?: (folder: string) => boolean;
}

/** A lane id as {@link RoomDisk.laneId} makes it. */
const LANE_ID = /^[0-9a-f-]{36}$/;

/** The lane id kept in `file`, when it holds a whole one. */
function keptLaneId(file: string): string | undefined {
	try {
		const id = readFileSync(file, "utf8").trim();
		return LANE_ID.test(id) ? id : undefined;
	} catch {
		// Not there yet, or unreadable: nothing to name the lane's folder by.
		return undefined;
	}
}

/** Whether anything stands at `path`, as a file read for its id would. */
function existsAt(path: string): boolean {
	try {
		return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
	} catch {
		// Unreadable: taken as there, so it is replaced rather than linked.
		return true;
	}
}

/**
 * The sandbox whose fence lays a room's work folder read-only before
 * any command, and grants each lane its own trees alone: bubblewrap's.
 * The strict profile's Landlock can only grant, never take back what a
 * machine's grant gives, and an unfenced session keeps nothing, so a
 * session under either keeps its trees at home, as before (round
 * 000008 on #2660, A; ISXEG8).
 */
const COVERING_SANDBOX = "fence";

/** Whether this session's commands run in the fence that covers a room's work folder. */
function fenceCoversWork(): boolean {
	return process.env.PI_SANDBOX?.trim() === COVERING_SANDBOX;
}

/** The machine's own disk, read as {@link RoomDisk} says. */
export const MACHINE_DISK: RoomDisk = {
	deviceOf: (path) => {
		try {
			return statSync(path, { throwIfNoEntry: false })?.dev;
		} catch {
			// Unreadable: no device to compare, so the home's folders stand.
			return undefined;
		}
	},
	isFolder: (path) => {
		try {
			return lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
		} catch {
			// Unreadable: judged a folder, so a room whose markers can't be
			// read is still a room, and every fence keeps its work folder
			// (round 000008 on #2660, C: fail closed). A level of a tree's
			// way that can't be read is refused at the cut (`confined.ts`).
			return true;
		}
	},
	stands: (path) => {
		try {
			return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
		} catch {
			// Unreadable: something stands there this can't vouch for.
			return true;
		}
	},
	makesIn: (folder) => {
		try {
			accessSync(folder, constants.W_OK | constants.X_OK);
			return true;
		} catch {
			// Not this account's to write: the trees stay home, as before.
			return false;
		}
	},
	laneId: () => {
		const file = join(stateDir("work"), "lane-id");
		const found = keptLaneId(file);
		if (found !== undefined) return found;
		try {
			mkdirSync(stateDir("work"), { recursive: true });
			const made = `${file}.${process.pid}.${randomUUID()}`;
			writeFileSync(made, `${randomUUID()}\n`, { flag: "wx" });
			try {
				// Whole or not at all: a full disk leaves no half-written id
				// to lock the lane out for good (round 000008 on #2660, F10).
				// One torn by an earlier write is replaced; a whole one made
				// meanwhile by this lane's own other ask is kept.
				if (!existsAt(file)) linkSync(made, file);
				else if (keptLaneId(file) === undefined) renameSync(made, file);
			} finally {
				rmSync(made, { force: true });
			}
		} catch {
			// Made meanwhile by this lane's own other ask, or it can't be
			// made, and the read below finds no id, so the home keeps the
			// trees.
		}
		return keptLaneId(file);
	},
};

/**
 * The folder the work tool cuts its trees under: the folder
 * `PI_WORK_ROOT` names; else, on a cloud room whose home lies off the
 * room's disk (in memory, on rooms before c60k), the room's
 * work folder ({@link roomWork}), in a folder of the lane's own named by its id,
 * so a lane's trees and unpushed commits outlive it and its memory
 * (PUR3W9, 2 December: 5B95A0DA's two commits went with its home at
 * 00:32Z); else the work tool's own state folder. A tree's name says
 * only what it is, so lanes sharing one folder would be handed each
 * other's trees; named by an id kept beside the records, a lane's folder
 * holds only the trees those records name (1OGSE7's round 000027, 2
 * December). A home's device and inode would not do: a memory home's
 * come back for the next lane once it is gone (round 000032).
 *
 * Only the trees move. The records of them, the sweep's lock, status and
 * log stay in the state folder, which the fence lays read-only: in
 * the room's work folder every fenced command on the room could write them,
 * forging which tree is whose or holding the lock, and every lane's
 * sweep would judge every lane's trees by its own signs of life (1OGSE7's
 * round 000021 and ISXEG8, 2 December). A sweep takes only trees its
 * records name, and finishes only removals with no `.git` left, so one
 * lane's trees beside another's are never taken.
 */
export function workDir(
	disk: RoomDisk = MACHINE_DISK,
	uid: number | undefined = process.getuid?.(),
	layout: RoomLayout = roomLayout(),
): string {
	const named = process.env.PI_WORK_ROOT;
	if (named) return named;
	const placed = roomPlacing(disk, uid, layout);
	return "lane" in placed ? placed.lane : stateDir("work");
}

/**
 * Where this session's trees go: its lane's folder in the room's work
 * folder, when it is a room's own with its home off the room's disk;
 * home, as off a room, where they can't be (a room whose worker can't
 * make its work folder, as before c60k: round 000008 on #2660, F15);
 * or home having fallen back, when they belong there but something
 * there, or an unreadable disk, kept them out (round 000008, C).
 */
function roomPlacing(
	disk: RoomDisk,
	uid: number | undefined,
	layout: RoomLayout,
): { readonly lane: string } | { readonly home: "off" | "fell" } {
	const standing = roomStanding(disk, uid, layout);
	if (standing === false) return { home: "off" };
	if (standing === undefined) return { home: "fell" };
	const key = disk.laneId();
	if (key === undefined) return { home: "fell" };
	const work = roomWork(layout);
	const lane = join(work, key);
	// A link where the work folder or its trees go could aim pi's writes
	// anywhere the fence lets a lane plant one, so only plain folders, or
	// none yet, are taken.
	const levels = [work, lane, join(lane, "trees")];
	for (const path of levels) {
		if (disk.stands(path) && !disk.isFolder(path)) return { home: "fell" };
	}
	// The first level not yet there is made in the last one that is.
	const unmade = levels.find((path) => !disk.stands(path));
	if (unmade !== undefined && !(disk.makesIn?.(dirname(unmade)) ?? true)) {
		return { home: "off" };
	}
	return { lane };
}

/**
 * Whether this session is a room's own, in the fence that covers its
 * work folder, with its home off the room's disk: where its trees go in
 * the room's work folder, and where, should they not, the fence grants it
 * none of them rather than its home's (ISXEG8, round 000012 on #2660:
 * fail closed). Nothing where its disk can't say.
 */
function roomStanding(
	disk: RoomDisk,
	uid: number | undefined,
	layout: RoomLayout,
): boolean | undefined {
	if (!roomsOwn("state", uid)) return false;
	if (!fenceCoversWork()) return false;
	if (roomWorkFolder(disk, layout) === undefined) return false;
	const home = disk.deviceOf(homedir());
	const room = disk.deviceOf(layout.root);
	// A disk that can't be read can't say the home is the room's own, so
	// it is judged as neither, and fails closed (round 000008, C).
	if (home === undefined || room === undefined) return undefined;
	return home !== room;
}

/**
 * Whether this session's trees fell back to its home when they belong
 * in the room's work folder: it is a room's own, its home off the room's
 * disk, and something there (a link, a missing id) kept them home. A
 * room whose home lies on its own disk, as c60k's does, keeps its trees
 * at home by design, and the machine may name the folder itself
 * (`PI_WORK_ROOT`); neither has fallen back. Where the fence grants no
 * tree at all (ISXEG8, round 000012 on #2660: fail closed) and only
 * there, so no room is locked out of its own trees (round 000005, A).
 */
export function treesFellHome(
	disk: RoomDisk = MACHINE_DISK,
	uid: number | undefined = process.getuid?.(),
	layout: RoomLayout = roomLayout(),
): boolean {
	if (process.env.PI_WORK_ROOT) return false;
	const placed = roomPlacing(disk, uid, layout);
	return "home" in placed && placed.home === "fell";
}

/**
 * The room's shared work folder, on a machine whose disk is a room's
 * (its shared bare repository and the node's trees folder both there),
 * whatever this session's own state folder or trees: every fence on a
 * room keeps it read-only whole, so no fenced command writes any level
 * above a tree pi acts on, and each lane is granted write to its own
 * trees alone (ISXEG8, rounds 000012 and 000002 on #2660). Nothing on
 * any other machine.
 */
export function roomWorkFolder(
	disk: Pick<RoomDisk, "isFolder"> = MACHINE_DISK,
	layout: RoomLayout = roomLayout(),
): string | undefined {
	if (!disk.isFolder(layout.root)) return undefined;
	if (!disk.isFolder(roomMark(layout))) return undefined;
	if (!disk.isFolder(roomTrees(layout))) return undefined;
	return roomWork(layout);
}

/**
 * A room's own folders that every session seated on it shares: the
 * trees folder the node seats sessions in, the bare repository beside it,
 * whose objects those trees borrow, the folder an arrival makes a
 * tree in before it puts it among those trees, and the one it puts a
 * returning session's earlier tree aside in. Those two lie in the
 * room's work folder, which every fence there keeps read-only, so no
 * fenced command writes a tree while the arrival's git, which runs
 * outside any fence, works in it, or one that was put aside. Nothing
 * on any other machine.
 */
export function roomShared(
	disk: Pick<RoomDisk, "isFolder"> = MACHINE_DISK,
	layout: RoomLayout = roomLayout(),
):
	| {
			readonly trees: string;
			readonly store: string;
			readonly making: string;
			readonly aside: string;
	  }
	| undefined {
	const work = roomWorkFolder(disk, layout);
	if (work === undefined) return undefined;
	return {
		trees: roomTrees(layout),
		store: roomStore(layout),
		making: join(work, ".arriving"),
		aside: join(work, ".returned"),
	};
}

/**
 * The folder, from a room's root, its node keeps its cache in: the
 * node runs as an account of its own there, and keeps under the root
 * what it shares with the room's sessions, as it keeps the hyphae it
 * is given in its share (`sharedQuestsRoot`, `../paths.ts`).
 */
const NODE_CACHE = ["node", "cache"] as const;

/**
 * Where a room's node keeps every hypha's scratch, on a machine whose
 * disk is a room's: the cache's own workspaces as the node's account
 * reads them. A room's start names the store to its sessions
 * (`PI_QUEST_WORKSPACES`), and a run its node starts through a
 * launcher is handed no such word, so a sandbox reads it from here
 * (`../sandbox/scratches-root.ts`), whatever its caller said or left
 * out. The machine is told a room by its marks, as its work folder is
 * ({@link roomWorkFolder}), and never by whether the store stands: a
 * fenced command may move the folders above the store, which lie in
 * ground it writes, and a run that then read the machine as no room
 * would keep nothing. Nothing on any other machine.
 */
export function roomScratches(
	disk: Pick<RoomDisk, "isFolder"> = MACHINE_DISK,
	layout: RoomLayout = roomLayout(),
): string | undefined {
	if (roomWorkFolder(disk, layout) === undefined) return undefined;
	return join(layout.root, ...NODE_CACHE, "pi", PACKAGE_DIR, WORKSPACES_FOLDER);
}

/**
 * The folder from which every level down to a tree must be a real
 * folder, when `path` lies in a room's work folder, where fenced
 * commands can write: the room's trees folder, which only the node
 * makes. Nothing for any other path.
 */
export function roomConfinement(
	path: string,
	layout: RoomLayout = roomLayout(),
): string | undefined {
	return path.startsWith(`${roomWork(layout)}/`)
		? roomTrees(layout)
		: undefined;
}
