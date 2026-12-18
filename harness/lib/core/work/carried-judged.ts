/**
 * How the sweep's pass over the trees a carry brought judges one of
 * them (`carried-swept.ts`, which says the whole of it): the work
 * tool's records read strictly, the folders a carry's record names,
 * and why one stays or why its sessions are over, by the node's word
 * and the hyphae's, by who holds it and stands in it, and by what git
 * and its files say, with the work it holds that the pass puts aside
 * before the tree goes. It changes nothing.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { messageOf } from "../../internal/carry/message.ts";
import {
	holderStanding,
	type TickFacts,
	tickFacts,
} from "../../internal/process-ticks.ts";
import {
	type Fare,
	GIVE_BACK_GIT_MS,
	type GiveBackGit,
	wouldFare,
} from "../../internal/quest/workspace/carried-here.ts";
import { isRecord } from "../../internal/record.ts";
import { doorOf } from "../../internal/room/lane-aside-door.ts";
import { CARRIED } from "../../internal/work-records.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { type Exec, spawnExec } from "../exec/index.ts";
import { isOwner } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";
import { noneOfTheirs } from "./carried-own-git.ts";
import { resolvedPath } from "./in-use.ts";
import type { Standing } from "./node-stands.ts";
import { IN_USE, treeUse, USE_UNKNOWN } from "./reclaim.ts";
import type { Measured } from "./set-aside/folders.ts";

/** A carried tree as the hyphae are asked after it. */
export interface CarriedAsked {
	readonly path: string;
	/** The sessions its records name. */
	readonly sessions: readonly string[];
}

/** A hypha a carried tree is of. */
export interface HyphaOfCarried {
	readonly id: string;
	/** Its folder, where its Journey is written. */
	readonly dir: string;
	/** Why nobody will come back to it, as "is sealed" says, where nobody will. */
	readonly ended?: string;
	/** Why it isn't ended for the session asked of, where that is its own to say. */
	readonly keeps?: string;
}

/** What the hyphae read on this machine say of the trees asked after. */
export interface HyphaeSaid {
	/** The hyphae whose records name `session`. */
	readonly naming: (session: string) => readonly HyphaOfCarried[];
	/** The hyphae that list the folder at `path` among their trees here. */
	readonly listing: (path: string) => readonly HyphaOfCarried[];
	/** The sessions a cell present on this machine's mesh runs as. */
	readonly present: ReadonlySet<string>;
}

/** The hyphae's word, or why it isn't read and what a pass waits on. */
export type HyphaeWord =
	| HyphaeSaid
	| { readonly none: string; readonly once: string };

/** What the pass reads of the machine; each left out is the machine's own. */
export interface CarriedSight {
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
	/** Whether this process sees every process of the machine. */
	readonly seesAll?: () => Promise<boolean>;
	/** Which of `paths` something works in, or nothing where it can't be said. */
	readonly busy?: (
		paths: readonly string[],
	) => Promise<ReadonlySet<string> | undefined>;
	/** The machine's account of its processes. */
	readonly facts?: TickFacts;
	/**
	 * The git a tree is read and removed by. The pass's own runs as the
	 * person, in no fence: it takes none unless it sees every process
	 * of the machine, which nothing inside a fence does.
	 */
	readonly git?: GiveBackGit;
	/** A git that runs in no repository, for the door's reading. */
	readonly inNone?: Exec;
	/** What the folder at `path` holds, walking `most` entries at most. */
	readonly measured?: (path: string, most: number) => Promise<Measured>;
}

/** A folder a carry's record names, with every record that names it. */
export interface Folder {
	/** As its records name it. */
	readonly path: string;
	readonly records: readonly HeldTree[];
}

/** What judging one folder found: why it stays, or why its sessions are over. */
type Judged =
	| { readonly stays: string }
	| {
			readonly over: string;
			readonly hyphae: readonly HyphaOfCarried[];
			/** The work it holds that its remote lacks, put aside before it goes. */
			readonly holds?: string;
	  };

/** What a pass read once and judges every folder by. */
export interface Words {
	readonly dir: string;
	readonly node: ReadonlyMap<string, Standing>;
	readonly hyphae: HyphaeSaid;
	readonly ran: GiveBackGit;
	readonly sight: CarriedSight;
}

/** The sessions a record names, or nothing where it names them unsoundly. */
function sessionsOf(tree: HeldTree): string[] | undefined {
	const named: unknown = tree.sessions;
	if (named === undefined) return [];
	if (!Array.isArray(named)) return undefined;
	return named.every((one): one is string => typeof one === "string")
		? named
		: undefined;
}

/**
 * Every record in `dir`, read strictly and changing nothing, or why
 * they aren't all read: a record that won't read may name a session
 * on a tree, so no tree goes while one doesn't.
 */
export function recordsIn(dir: string): HeldTree[] | string {
	let names: string[];
	try {
		names = existsSync(dir) ? readdirSync(dir) : [];
	} catch (error) {
		return `the work tool's records at ${dir} couldn't be listed: ${oneLine(messageOf(error))}`;
	}
	const read: HeldTree[] = [];
	for (const name of names.filter((one) => one.endsWith(".json"))) {
		const unread = `the work tool's record ${name} couldn't be read, and it may name a session on a tree`;
		let said: unknown;
		try {
			said = JSON.parse(readFileSync(join(dir, name), "utf8"));
		} catch {
			// Half written, gone since the listing or not to be read: any
			// of them leaves a record unread.
			return unread;
		}
		if (
			!isRecord(said) ||
			typeof said.path !== "string" ||
			typeof said.providerId !== "string" ||
			!isRecord(said.identity) ||
			typeof said.identity.key !== "string"
		) {
			return unread;
		}
		read.push(said as unknown as HeldTree);
	}
	return read;
}

/**
 * The folders that stand which a carry's record names, each with
 * every record that names it, whoever wrote it.
 */
export function carriedFolders(records: readonly HeldTree[]): Folder[] {
	const at = new Map<string, HeldTree[]>();
	for (const tree of records) {
		const real = resolvedPath(tree.path);
		at.set(real, [...(at.get(real) ?? []), tree]);
	}
	return [...at.values()].flatMap((named) => {
		const carried = named.find((tree) => tree.providerId === CARRIED);
		// A record of a folder gone is the work tool's to drop.
		return carried !== undefined && existsSync(carried.path)
			? [{ path: carried.path, records: named }]
			: [];
	});
}

/** Every session the records of `folder` name, each once; none where one names them unsoundly. */
export function sessionsNamed(folder: Folder): string[] {
	return [...new Set(folder.records.flatMap((tree) => sessionsOf(tree) ?? []))];
}

/** How the node's word of a session reads in a line. */
function nodeSaid(session: string, standing: Standing): string {
	const words: Record<Standing, string> = {
		runs: "runs",
		parked: "is parked",
		carried: "was carried on from here",
		ended: "ended",
		unknown: "",
	};
	return standing === "unknown"
		? `the node says nothing of session ${session}`
		: `the node says session ${session} ${words[standing]}`;
}

/** Why a hypha not ended keeps a tree, said after what it is to the tree. */
const NOT_ENDED =
	"has a cell present, or is neither sealed nor seven days without a live cell";

/**
 * Whether every session the records of `folder` name is over, by the
 * node's word and the hyphae's: why, or why the tree stays.
 */
function sessionsOver(folder: Folder, words: Words): Judged {
	if (folder.records.some((tree) => sessionsOf(tree) === undefined)) {
		return { stays: "a record of it names its sessions in no way read here" };
	}
	const sessions = sessionsNamed(folder);
	if (sessions.length === 0) {
		return {
			stays: "its records name no session, so nothing says whose it was",
		};
	}
	const listing = words.hyphae.listing(folder.path);
	const lists = listing.find((one) => one.ended === undefined);
	if (lists !== undefined) {
		return {
			stays: `the hypha ${lists.id} lists it among its trees, and ${NOT_ENDED}`,
		};
	}
	const hyphae = new Map(listing.map((one) => [one.id, one]));
	let byHypha = false;
	for (const session of sessions) {
		if (words.hyphae.present.has(session)) {
			return {
				stays: `a cell present on this machine's mesh runs as session ${session}`,
			};
		}
		const standing = words.node.get(session) ?? "unknown";
		const naming = words.hyphae.naming(session);
		for (const one of naming) hyphae.set(one.id, one);
		if (standing === "ended") continue;
		const said = nodeSaid(session, standing);
		if (standing === "runs" || standing === "parked") return { stays: said };
		if (naming.length === 0) {
			return { stays: `${said}, and no hypha read here names it` };
		}
		const live = naming.find((one) => one.ended === undefined);
		if (live !== undefined) {
			return {
				stays: `${said}, and its hypha ${live.id} ${live.keeps ?? NOT_ENDED}`,
			};
		}
		byHypha = true;
	}
	const ended = [...hyphae.values()]
		.filter((one) => one.ended !== undefined)
		.map((one) => `${one.id}, which ${one.ended}`);
	return {
		over: byHypha
			? `every session its records name ended by the node's word or is of a hypha nobody will come back to (${ended.join("; ")})`
			: "every session its records name ended, by the node's word",
		hyphae: [...hyphae.values()],
	};
}

/**
 * Why a process a record of `folder` names keeps it, or nothing where
 * each has gone: read as whoever frees what a record holds reads one,
 * so a holder that can't be proved gone stands.
 */
async function holderKeeps(
	folder: Folder,
	facts: TickFacts,
): Promise<string | undefined> {
	for (const tree of folder.records) {
		const owners: unknown = tree.owners;
		if (owners === undefined) continue;
		if (!Array.isArray(owners) || !owners.every(isOwner)) {
			return "a record of it names its holders in no way read here";
		}
		for (const owner of owners) {
			// Asked as one that frees: never ended on a guess.
			const standing = await holderStanding(owner, facts, () => undefined);
			if (standing === "gone") continue;
			const space: unknown = (owner as { pidSpace?: unknown }).pidSpace;
			const where = typeof space === "string" ? `, counted in ${space},` : "";
			return `a record of it names a holder, pid ${owner.pid}${where} that ${standing === "running" ? "still runs" : "can't be proved gone"}`;
		}
	}
	return undefined;
}

/**
 * How the tree at `path` fares by what git and its files say, the
 * door first: why it stays, or that it is a worktree that may go,
 * with the work it holds that its remote lacks, which a keep in its
 * checkout would hold whole. Each git of it starts no program the
 * tree names (`carried-own-git.ts`).
 */
async function gitFare(
	path: string,
	{ dir, ran, sight }: Words,
): Promise<Fare> {
	const inNone =
		sight.inNone ?? spawnExec({ cwd: "/", timeoutMs: GIVE_BACK_GIT_MS });
	const real = resolvedPath(path);
	const door = await doorOf(inNone, path, [
		...new Set([join(path, ".git"), join(real, ".git")]),
	]);
	if ("shut" in door) {
		return { stands: `no git of the sweep reads it: ${door.shut}` };
	}
	if (!door.linked || door.bare) {
		return {
			stands:
				"it is a repository of its own, not a worktree, and this pass removes nothing whole",
		};
	}
	const own = noneOfTheirs(ran);
	const fare = await wouldFare(path, own.ran, dir, true);
	return "stands" in fare ? { stands: own.said(fare.stands) } : fare;
}

/** Why `folder` stays, or why its sessions are over, judged whole. */
export async function judge(folder: Folder, words: Words): Promise<Judged> {
	const { sight } = words;
	if (folder.records.some((tree) => tree.going !== undefined)) {
		return { stays: "a removal of it is under way" };
	}
	if (folder.records.some((tree) => tree.path !== folder.path)) {
		return { stays: "its records name it by more than one path" };
	}
	const over = sessionsOver(folder, words);
	if ("stays" in over) return over;
	// A removal marks every record of a folder, and a mark this pass
	// left stopped on a record of the work tool's own is finished by
	// that tool's sweep, by none of this pass's checks.
	if (folder.records.some((tree) => tree.providerId !== CARRIED)) {
		return {
			stays:
				"the work tool filed it under a name of its own too, so that tool's sweep judges it, not this pass",
		};
	}
	const held = await holderKeeps(folder, sight.facts ?? tickFacts);
	if (held !== undefined) return { stays: held };
	const real = resolvedPath(folder.path);
	const busy = await (sight.busy ?? treeUse)([real]);
	if (busy === undefined) return { stays: USE_UNKNOWN };
	if (busy.has(real)) return { stays: IN_USE };
	const fare = await gitFare(folder.path, words);
	if ("stands" in fare) return { stays: fare.stands };
	return fare.holds === undefined ? over : { ...over, holds: fare.holds };
}
