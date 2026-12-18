/**
 * The machine's sweep of the trees of hyphae nobody will come back to,
 * run by the sweeper outside every host (`scripts/pi-sweep.ts`).
 *
 * A hypha's tree goes only by its hypha: a session's `tree-release`, or
 * the release its sealing asks (`trees-at-end.ts`). Both run in a
 * session on the machine the tree stands on. A session moved to another
 * machine leaves its tree behind, and a sealing there releases only
 * that machine's trees, leaving the rest listed "for that machine alone
 * to drop", which nothing on it did: on 18 December four such trees,
 * 20,751 MB, stood on a cloud machine no session sat on, one of a
 * hypha sealed elsewhere six days before and three of hyphae benched
 * with no session anywhere. The tree sweep passes them by, since the
 * work tool keeps no record of a tree a hypha cut.
 *
 * So this pass reads every realm's hyphae on this machine and, for a
 * tree a hypha scaffolded whose record names this machine, asks that
 * same release where the hypha is sealed, or is live and has had no
 * live cell on any machine for seven days. It is the hypha's release
 * and no second road: a provider is told the tree's work has ended
 * only by `../verbs/tree-ended.ts`'s conditions, a tree somebody stands in
 * stays, and a provider that can't say it loses nothing, or set what
 * the tree holds aside, refuses and the tree stays, said with why. It
 * is narrower than a sealing's in one way: where those conditions
 * withhold the word, a sealing asks a plain release, and this pass,
 * which nobody watches, leaves the tree standing.
 *
 * Whether a cell lives is read two ways, and a hypha is nobody's only
 * by both: this machine's own records, as every rule that asks reads
 * them (`living-hyphae.ts`), and the cells present on its
 * mesh, in every realm, which its node brings from every machine it
 * links. A cell that says it extends the hypha keeps its trees, the
 * hypha sealed or not, since a sealing may have been undone where this
 * machine's copy doesn't show; so does one that stands at the hypha's
 * own address, which is all a cell relayed past another link says. A
 * presence is let go once its session is. The node must answer for
 * that word to be current: where it doesn't, or any hypha or record
 * goes unread, the pass takes nothing, sealed hyphae's trees too,
 * since a sealing may have been undone where this machine can't see.
 *
 * The node is asked how sessions stand, by the reader the system's own
 * profile holds (`lanes-node.ts`). The pass runs in the sweep's unit,
 * outside every session's hold, and a worker socket lists its sessions
 * only to a process in one: asked for that list, a cloud machine's
 * node refused «this process runs in no hold here» at every pass, so
 * the pass took none there for good. How a session stands is the one
 * thing a worker socket says to a process in no hold. The ask is never
 * of none, so a node that says nothing is told from one with nothing
 * to say, and its word is held to the tree sweep's check of how it was
 * asked, which the runner hands in: without it the pass takes nothing.
 *
 * A presence file that holds no presence a reader here reads, torn or
 * written by a build this one can't read, may be a cell's that extends
 * one of these hyphae. The node is asked of the session each is named
 * for, and unless it says it watched that session leave, every tree
 * stays that pass, the file named. A file counts as read only by
 * what it holds itself: one that holds another session's presence
 * vouches for no file of that session's.
 *
 * It lists before it takes. Asked only to list, it says each tree, its
 * hypha, why the hypha is nobody's, its size and what a pass would do,
 * and changes nothing. Otherwise a tree it would release is written
 * down first, beside the sweep's log, and released only by a pass a
 * day or more after the one that first listed it ({@link
 * LISTED_FIRST_MS}), judged afresh then. Takes are paced by what the
 * sweeper hands in, stop for what stands the sweep down, and each is
 * written to the sweep's log as it is asked and as it ends, and to the
 * hypha's Journey once the tree has gone. A provider told a tree's
 * work has ended may keep what the tree held uncommitted aside and
 * says where; the Journey's line of the take, and the log's, carry
 * what it said, so a tree that went holding work has one line saying
 * that it went and where the work is. Those lines are written once a
 * hypha's whole release has answered.
 *
 * A machine is held to listing by a file in the work state folder
 * ({@link HELD_FILE}): while it stands, a pass that would take lists
 * as one asked only to list does, counting as an hourly pass counts,
 * and writes nothing, so no tree's day begins. Its first line is said
 * with the hold, for who laid it and why, and a pass asked only to
 * list says the hold too. It is looked at again before each take, so
 * one laid while a pass releases stops the rest of that pass. Removing
 * it lifts the hold; where it can't be told whether it stands, the
 * machine is held. A day that began before the hold runs on under it,
 * since a held pass writes nothing: a tree first listed a day or more
 * before goes at the first pass once the hold is lifted, and each
 * held pass says of each tree which it is.
 *
 * Known wrong: a cell on a machine this one's node has never linked,
 * or relayed past another link under an address that isn't its
 * hypha's, is seen by neither reading; a presence file left torn for
 * a session its node never watched leave keeps every tree until the
 * file is gone, which on a machine whose node keeps the folder no
 * session can make it; whoever can write a presence folder can write
 * a presence there that hides a cell, so the keep for a file that
 * won't read holds against accident alone; a session's own command
 * can remove the file that holds a machine to listing, as it can
 * write the list of what was first listed when; a machine that was
 * off past a tree's day
 * releases it at its first pass back; a tree listed before a hold keeps
 * its place in the list under it though it stop being one to release
 * meanwhile, so it goes at the first pass after the hold where it is
 * one again; a run stopped while a hypha's release is under way leaves
 * a tree of it that went with no line of the take, what its provider
 * said it kept standing in the Journey from when it was said; a
 * provider's release that never
 * answers holds the run to its unit's own bound; and a tree whose
 * provider this sweeper loads no module for stays for good, said at
 * every pass.
 */

import { lstatSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { getTreeProvider } from "../../../lib/core/tree/index.ts";
import {
	type Measured,
	measured,
	megabytes,
} from "../../../lib/core/work/set-aside/folders.ts";
import { oneLine } from "../../../lib/core/work/stranded.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	everyRealmsDir,
	stateDir,
	whyRealmsUnlisted,
} from "../../../lib/internal/paths.ts";
import {
	discoverQuests,
	type QuestEntry,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { treesHere } from "../../../lib/internal/quest/workspace/tree-place.ts";
import { writeWhole } from "../../../lib/internal/write-whole.ts";
import {
	createPresences,
	presenceFileName,
} from "../../../lib/mesh/presence.ts";
import type { QuestTree } from "../../../lib/quest/index.ts";
import { storesOf, whyQuestsUnread } from "../claims.ts";
import { createQuestState, type QuestState } from "../state.ts";
import { isSessionId, type NodeSight, nodeSays } from "./lanes-node.ts";
import { hyphaeLastLiving, type LivingSight } from "./living-hyphae.ts";
import { releaseTreesAtEnd } from "./trees-at-end.ts";

/**
 * How long a tree stands, from the pass that first lists it as one it
 * would release, before a pass releases it.
 */
export const LISTED_FIRST_MS = 24 * 60 * 60 * 1000;

/** The file, in the work state folder, of the trees listed and when each first was. */
const LISTED_FILE = "hypha-trees-listed.json";

/**
 * The file, in the work state folder, that holds this machine's passes
 * to listing for as long as it stands.
 */
const HELD_FILE = "hypha-trees-list-only";

/** The most of that file read for the line it says. */
const HELD_SAYS_BYTES = 4096;

/** The most of its first line a pass says. */
const HELD_SAYS_CHARS = 200;

/**
 * An id no session bears, asked of beside the rest: the node's reader
 * is asked of one id at least, so a node that answers of this one is a
 * node that answers.
 */
const NO_SESSION = "00000000-0000-0000-0000-000000000000";

/** What the pass reads of the machine; each left out is the machine's own. */
export interface EndedTreesSight extends LivingSight {
	/** How this machine's nodes are asked how sessions stand. */
	readonly node?: Pick<NodeSight, "reader" | "workers" | "exec">;
	/** The cells present on this machine's mesh, from every machine its node brings. */
	readonly presences?: () => readonly Present[];
	/** The presence files there that hold no presence a reader here reads. */
	readonly unread?: () => readonly string[];
	/** A state over the hyphae under `questsRoot`, loaded with none. */
	readonly state?: (questsRoot: string) => QuestState;
	/** What the folder at `path` holds, walking `most` entries at most. */
	readonly measured?: (path: string, most: number) => Promise<Measured>;
}

/** What the sweeper hands the pass. */
export interface EndedTreesAsking {
	/** The store of this realm's hyphae; every other realm's is read beside it. */
	readonly questsRoot: string;
	/** List what a pass would do, and change nothing. */
	readonly listOnly: boolean;
	/** Says a line in the run's journal. */
	readonly tell: (line: string) => void;
	/** Writes a line to the sweep's log. */
	readonly log?: (line: Record<string, unknown>) => void;
	/** Waits between two takes, as the sweep's own takes are paced. */
	readonly between?: () => Promise<void>;
	/** What the sweep stands down for now, or nothing. */
	readonly standsDownFor?: () => Promise<string | undefined>;
	/** Where the list of trees first listed is kept; the work state folder by default. */
	readonly listedAt?: string;
	/**
	 * The file that holds this machine to listing while it stands; in
	 * the work state folder by default.
	 */
	readonly heldAt?: string;
	/**
	 * Why the node's word, asked as it was, lets nothing go, or nothing
	 * where it may: the tree sweep's own check. Left out, the pass
	 * takes nothing.
	 */
	readonly frees?: NodeSight["frees"];
	readonly env?: NodeJS.ProcessEnv;
	readonly sight?: EndedTreesSight;
}

/** What a cell present says of where it stands. */
interface Present {
	/** The hypha it extends, which one relayed past another link leaves out. */
	readonly quest?: string;
	readonly addresses?: readonly string[];
}

/** What this machine's mesh shows of who is present. */
interface Shown {
	readonly present: readonly Present[];
	/** Each presence file that holds no presence a reader here reads. */
	readonly unread: readonly string[];
}

/**
 * Every cell present on this machine's mesh, in every realm it keeps
 * one for, and each presence file there that reads as none. Throws
 * where a realm may go unnamed, or a folder of presences or a file
 * listed in one can't be looked at, which would read as nobody
 * present.
 */
function meshShown(): Shown {
	const unlisted = whyRealmsUnlisted("state");
	if (unlisted !== undefined) throw new Error(unlisted);
	const folders = new Set(
		[
			stateDir("mesh-workflow"),
			...everyRealmsDir("state", "mesh-workflow"),
		].map((dir) => join(dir, "presence")),
	);
	const present: Present[] = [];
	const unread: string[] = [];
	for (const folder of folders) {
		// A realm no session has stood in yet keeps no such folder; one
		// that can't be looked at throws.
		if (statSync(folder, { throwIfNoEntry: false }) === undefined) continue;
		// Listed before they are read: a file laid between the two is
		// read, and one listed that then reads as none is asked after.
		const listed = readdirSync(folder).filter((name) => name.endsWith(".json"));
		const presences = createPresences(folder);
		const read = presences.all();
		present.push(...read);
		const cells = new Set(read.map((one) => one.session));
		for (const name of listed) {
			// Read by its own file, and whole only where what it holds is
			// the presence of the session it is named for, one of the
			// cells read present above: a file that reads whole only at
			// this second look is a cell the pass didn't count, asked
			// after as one unread.
			const session = sessionNamed(name);
			const held =
				presenceFileName(session) === name ? presences.of(session) : undefined;
			if (
				held !== undefined &&
				presenceFileName(held.session) === name &&
				cells.has(held.session)
			) {
				continue;
			}
			const file = join(folder, name);
			// One taken away since it was listed is a presence let go;
			// any other failure to look at it throws.
			if (lstatSync(file, { throwIfNoEntry: false }) !== undefined) {
				unread.push(file);
			}
		}
	}
	return { present, unread };
}

/** The session a presence file is named for, which may be no session's id. */
const sessionNamed = (file: string): string => basename(file, ".json");

/** The address a hypha's cell stands at: its id's last part. */
const addressOf = (id: string): string =>
	id.slice(id.lastIndexOf("-") + 1).toUpperCase();

/** A hypha nobody will come back to, with the trees it cut here. */
interface Ended {
	readonly id: string;
	readonly dir: string;
	readonly store: string;
	readonly sealed: boolean;
}

/** One tree as the pass judged it. */
interface Row {
	readonly path: string;
	readonly of: Ended;
	readonly mb: number;
	readonly more: boolean;
	/** Why it stays, or nothing where it would go to its provider. */
	readonly stays?: string;
}

/** The trees a hypha's record says it cut on this machine. */
function cutHere(entry: QuestEntry): QuestTree[] {
	return treesHere(entry.doc.frontMatter.trees ?? []).filter(
		(tree) => tree.origin === "scaffolded",
	);
}

/**
 * Why trees stay for the presence files in `unseen`, which read as
 * none while no node says their sessions ended, and what lifts it. A
 * file named for no session's id has no session a node could say
 * ended, so only its reading or its going lifts it.
 */
function keptForUnseen(unseen: readonly string[]): {
	none: string;
	once: string;
} {
	const [first = ""] = unseen;
	const more = unseen.length - 1;
	const others =
		more > 0 ? `, and ${more} more ${more === 1 ? "reads" : "read"} so` : "";
	const whose = isSessionId(sessionNamed(first))
		? "its node doesn't say its session ended"
		: "is named for no session's id, so no node is asked whether its cell ended";
	const ends = unseen.some((file) => isSessionId(sessionNamed(file)));
	const known = more > 0 ? "their sessions are" : "its session is";
	return {
		none: `the presence file ${first} holds no presence a reader here reads and ${whose}${others}, so a cell that extends a hypha may stand unseen`,
		once: `${more > 0 ? "those files read or are removed" : "that file reads or is removed"}${ends ? `, or ${known} known ended,` : ""}`,
	};
}

/** A hold on this machine's passes, as their lines say it. */
interface Held {
	/** Why the passes only list. */
	readonly why: string;
	/** What lifts it, as follows «a pass once». */
	readonly once: string;
	/** The hold named, for a pass it stops between takes. */
	readonly laid: string;
}

/**
 * Why this machine's passes only list, said with what lifts it, or
 * nothing where the file at `file` doesn't stand. A file that can't be
 * told to stand or not holds the machine.
 */
function heldToListing(file: string): Held | undefined {
	let text: string;
	try {
		const held = lstatSync(file);
		text =
			held.isFile() && held.size <= HELD_SAYS_BYTES
				? readFileSync(file, "utf8")
				: "";
	} catch (error) {
		const missing =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		if (missing) return undefined;
		const why = error instanceof Error ? error.message : String(error);
		return {
			why: `since whether ${file} stands couldn't be read (${oneLine(why)})`,
			once: "it can be read, and no such file stands,",
			laid: `a hold at ${file} that couldn't be read`,
		};
	}
	const [first = ""] = text.split("\n");
	const says = [...oneLine(first).replace(/\.+$/, "")]
		.slice(0, HELD_SAYS_CHARS)
		.join("");
	return {
		why: `while ${file} stands${says === "" ? "" : `, which says: ${says}`}`,
		once: "that file is removed",
		laid: `the hold laid at ${file}`,
	};
}

/** Why the hypha is nobody's, as a line says it. */
const whyEnded = (of: Ended): string =>
	of.sealed ? "sealed" : "no live cell for seven days";

/** What opens every line said of one tree. */
function named({ path, of, mb, more }: Row): string {
	const state = of.sealed ? "is sealed" : "has had no live cell for seven days";
	return `hypha tree ${path} (${more ? "at least " : ""}${mb} MB), of ${of.id}, which ${state}`;
}

/** `text` ending on one full stop. */
const stopped = (text: string): string => `${text.replace(/\.+$/, "")}.`;

/** How a pass releases a tree it would release. */
const TOLD = "its provider told that its work has ended";

/**
 * Why a tree is left unjudged for its provider, or nothing: the one
 * its record names is not loaded here, and no other is asked in its
 * place, since only the provider that cut a tree knows what it holds.
 */
function unloaded(tree: QuestTree): string | undefined {
	const id = tree.providerId;
	if (id === undefined || getTreeProvider(id) !== undefined) return undefined;
	return `the provider its record names, ${id}, isn't among those this sweep loads; \`hypha tree-release\` with its path, from a session on this machine, releases it`;
}

/** The trees an earlier pass listed, each with when it first was; none where unread. */
function listedBefore(file: string): Map<string, number> {
	try {
		const read: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (typeof read !== "object" || read === null) return new Map();
		return new Map(
			Object.entries(read).filter(
				(one): one is [string, number] => typeof one[1] === "number",
			),
		);
	} catch {
		// No list yet, or one that won't read: each tree is listed anew
		// and waits its day again, which keeps it.
		return new Map();
	}
}

/** Keep `listed` at `file`, whole or not at all; why it wasn't, or nothing. */
function keepListed(
	file: string,
	listed: ReadonlyMap<string, number>,
): string | undefined {
	try {
		writeWhole(file, `${JSON.stringify(Object.fromEntries(listed))}\n`);
		return undefined;
	} catch (error) {
		return error instanceof Error ? error.message : String(error);
	}
}

/** The hyphae nobody will come back to, and how many cells were read present. */
interface Judged {
	readonly ended: Ended[];
	/** The cells present on this machine's mesh, as the pass read them. */
	readonly present: number;
}

/**
 * The hyphae nobody will come back to that cut a tree here, or why
 * they can't be told.
 */
async function endedHyphae({
	questsRoot,
	env = process.env,
	frees,
	sight = {},
}: EndedTreesAsking): Promise<Judged | { none: string; once: string }> {
	const mended = "that is mended";
	const unseen = whyQuestsUnread(questsRoot);
	if (unseen !== undefined) return { none: unseen, once: mended };
	const stores = storesOf(questsRoot);
	const walks = stores.map((store) => discoverQuests(store));
	const living = await hyphaeLastLiving(
		stores,
		walks,
		sight,
		(entry) => cutHere(entry).length > 0,
	);
	if ("unread" in living) return { none: living.unread, once: mended };
	let extended: Set<string>;
	let present: number;
	let unread: readonly string[];
	try {
		// One look at the folders for both, where both are the machine's.
		let shown: Shown | undefined;
		const mesh = (): Shown => {
			shown ??= meshShown();
			return shown;
		};
		const cells = (sight.presences ?? (() => mesh().present))();
		present = cells.length;
		extended = new Set(
			cells.flatMap((one) => [
				...(one.quest === undefined ? [] : [one.quest]),
				...(one.addresses ?? []).map((address) => address.toUpperCase()),
			]),
		);
		unread = (sight.unread ?? (() => mesh().unread))();
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			none: `the cells present on its mesh couldn't be read: ${why}`,
			once: mended,
		};
	}
	// A file named for no session's id is asked of no node, and so is
	// never known ended.
	const asked = new Set(unread.map(sessionNamed).filter(isSessionId));
	const stands = await nodeSays({ env, frees, ...sight.node }, [
		NO_SESSION,
		...asked,
	]);
	if (typeof stands === "string") {
		return {
			none: `its node gave no word of how sessions stand, and it alone says which cells live on other machines: ${stands}`,
			once: "its node gives that word",
		};
	}
	const mayStand = unread.filter(
		(file) => stands.get(sessionNamed(file)) !== "ended",
	);
	if (mayStand.length > 0) return keptForUnseen(mayStand);
	const last = new Map(living.hyphae.map((one) => [one.id, one.last]));
	const ended: Ended[] = [];
	walks.forEach(({ index }, at) => {
		for (const entry of index.quests.values()) {
			if (cutHere(entry).length === 0) continue;
			const { id, status } = entry.doc.frontMatter;
			// A cell present keeps its hypha's trees, sealed or not.
			if (extended.has(id) || extended.has(addressOf(id))) continue;
			const sealed = isSealedStatus(status);
			// Said this way round so a moment that is no number keeps.
			const lived = !((last.get(id) ?? Number.NaN) < living.since);
			if (!sealed && lived) continue;
			ended.push({ id, dir: entry.dir, store: stores[at] ?? "", sealed });
		}
	});
	return { ended, present };
}

/**
 * One pass: list each tree of a hypha nobody will come back to and,
 * unless asked only to list, release those listed a day before.
 */
export async function endedTreesPass(asking: EndedTreesAsking): Promise<void> {
	const { tell, log = () => undefined, sight = {} } = asking;
	const heldNow = (): Held | undefined =>
		heldToListing(asking.heldAt ?? join(stateDir("work"), HELD_FILE));
	// Said by a pass asked only to list too, so that whoever lays the
	// file can tell at once that the sweep reads it where it was laid.
	const held = heldNow();
	if (held !== undefined) {
		tell(
			`hypha trees: this machine's passes only list, writing no list and releasing nothing, ${held.why}; a pass once ${held.once} releases each tree first listed a day or more before, and lists the rest for a day first.`,
		);
	}
	const judged = await endedHyphae(asking);
	if ("none" in judged) {
		tell(
			`hypha trees: this machine took none, since ${judged.none}; a pass once ${judged.once} judges them.`,
		);
		return;
	}
	const { ended, present } = judged;
	const stateOf = (of: Ended): QuestState => {
		const state = (
			sight.state ?? ((questsRoot) => createQuestState({ questsRoot }))
		)(of.store);
		state.questDir = of.dir;
		state.questId = of.id;
		return state;
	};
	// The whole of a tree is walked only for a list somebody asked for:
	// an hourly pass, held to listing or not, counts as far as the
	// sweep's other counts do.
	const most = asking.listOnly
		? Number.POSITIVE_INFINITY
		: SWEEP_NUMBERS.countedEntries;
	const rows: Row[] = [];
	for (const of of ended) {
		const judged = await releaseTreesAtEnd(stateOf(of), {
			listOnly: true,
			onlyEnded: true,
			leaves: unloaded,
		});
		const size = async (path: string) => {
			const held = await (sight.measured ?? measured)(path, most);
			return { path, of, mb: megabytes(held.bytes), more: held.more };
		};
		for (const one of judged.would) rows.push(await size(one.path));
		for (const one of judged.blocked) {
			rows.push({ ...(await size(one.path)), stays: one.reason });
		}
	}
	for (const row of rows.filter((one) => one.stays !== undefined)) {
		tell(stopped(`${named(row)}: stays, since ${row.stays}`));
	}
	const would = rows.filter((one) => one.stays === undefined);
	if (asking.listOnly) {
		for (const row of would) {
			tell(`${named(row)}: would be released, ${TOLD}.`);
		}
		tell(counted(rows, 0, present));
		return;
	}
	const now = sight.now?.() ?? Date.now();
	const file = asking.listedAt ?? join(stateDir("work"), LISTED_FILE);
	const before = listedBefore(file);
	if (held !== undefined) {
		// The list is read and never written: a day that began before
		// the hold runs on under it, so each tree is said with which
		// pass takes it once the hold is lifted.
		for (const row of would) {
			// Said this way round so a clock set back promises no take.
			const day = now - (before.get(row.path) ?? now) >= LISTED_FIRST_MS;
			tell(
				day
					? `${named(row)}: left standing while the hold stands, first listed a day or more before; the first pass once it is lifted releases it, ${TOLD}, where it reads the same then.`
					: `${named(row)}: left standing while the hold stands; once it is lifted a pass a day after its first listing releases it, ${TOLD}, where it reads the same then.`,
			);
		}
		tell(counted(rows, 0, present));
		return;
	}
	const listed = new Map(
		would.map((row) => [row.path, before.get(row.path) ?? now]),
	);
	const unkept = keepListed(file, listed);
	if (unkept !== undefined) {
		tell(
			`hypha trees: this machine took none, since the list of what it would release couldn't be written at ${file}: ${unkept}; a pass once that is mended judges them.`,
		);
		return;
	}
	// Said this way round so a clock set back releases nothing.
	const due = would.filter(
		(row) => now - (listed.get(row.path) ?? now) >= LISTED_FIRST_MS,
	);
	for (const row of would.filter((one) => !due.includes(one))) {
		tell(
			`${named(row)}: listed now and left standing; a pass a day after its first listing releases it, ${TOLD}, where it reads the same then.`,
		);
	}
	const { taken, kept, stoodDown } = await take(
		{
			...asking,
			// A hold laid since the pass began stops the takes still to
			// come, as what stands the sweep down does.
			standsDownFor: async () => {
				const why = await asking.standsDownFor?.();
				if (why !== undefined) return why;
				const laid = heldNow()?.laid;
				return laid === undefined ? undefined : `${laid} since this pass began`;
			},
		},
		due,
		stateOf,
		log,
	);
	for (const path of taken) listed.delete(path);
	// One left standing is asked again a day on, not at every pass.
	for (const path of kept) listed.set(path, now);
	if (taken.length + kept.length > 0) keepListed(file, listed);
	tell(counted(rows, taken.length, present));
	if (stoodDown !== undefined) {
		const left = due.length - stoodDown.reached;
		tell(
			`hypha trees: this machine stood down for ${stoodDown.why} with ${left} ${left === 1 ? "tree" : "trees"} still to release; a pass after it releases the rest.`,
		);
	}
}

/**
 * The line of counts a pass ends on. It says how many cells the pass
 * read present, since a pass that read none where cells stand keeps
 * no tree for a cell and looks, in every other line, like one that
 * read them all.
 */
function counted(rows: readonly Row[], taken: number, present: number): string {
	const cells = `with ${present} ${present === 1 ? "cell" : "cells"} read present on its mesh`;
	if (rows.length === 0) {
		return `hypha trees: this machine holds no tree of a hypha that is sealed or has had no live cell for seven days, ${cells}.`;
	}
	const mb = rows.reduce((sum, row) => sum + row.mb, 0);
	const stay = rows.filter((row) => row.stays !== undefined).length;
	return `hypha trees: this machine holds ${rows.length} ${rows.length === 1 ? "tree" : "trees"} of hyphae that are sealed or have had no live cell for seven days, ${mb} MB counted, ${cells}: this pass released ${taken}, and ${stay} ${stay === 1 ? "stays" : "stay"}, said above with why.`;
}

/** The marker a tree not this pass's to take is left with, never said. */
const NOT_DUE = "not listed a day yet";

/**
 * Ask the release of each tree in `due`, a hypha at a time, paced and
 * stopped as the sweeper says, logging each as it is asked and as it
 * ends. Answers the trees that went, those asked after that stay, and
 * what the pass stood down for with how many it had reached.
 */
async function take(
	{ tell, between, standsDownFor }: EndedTreesAsking,
	due: readonly Row[],
	stateOf: (of: Ended) => QuestState,
	log: (line: Record<string, unknown>) => void,
): Promise<{
	taken: string[];
	kept: string[];
	stoodDown?: { why: string; reached: number };
}> {
	const taken: string[] = [];
	const kept: string[] = [];
	const stop = new AbortController();
	let reached = 0;
	let stoodDown: { why: string; reached: number } | undefined;
	for (const of of new Set(due.map((row) => row.of))) {
		if (stop.signal.aborted) break;
		const mine = new Map(
			due.filter((row) => row.of === of).map((row) => [row.path, row]),
		);
		const state = stateOf(of);
		const { pruned, blocked, said } = await releaseTreesAtEnd(state, {
			signal: stop.signal,
			onlyEnded: true,
			leaves: async (tree) => {
				const row = mine.get(tree.path);
				if (row === undefined) return NOT_DUE;
				// Paced first and asked after, so what stands the pass
				// down while it waits stops the take it waited for.
				if (reached > 0) await between?.();
				const why = await standsDownFor?.();
				if (why !== undefined) {
					stoodDown = { why, reached };
					stop.abort();
					return why;
				}
				reached += 1;
				// Written down before it goes.
				log({
					hyphaTreeAsked: tree.path,
					hypha: of.id,
					why: whyEnded(of),
					mb: row.mb,
				});
				return unloaded(tree);
			},
		});
		// What its provider said it did with a tree beyond removing it,
		// as where it kept the work the tree held uncommitted.
		const saidOf = (path: string): string[] =>
			said.filter((one) => one.path === path).map((one) => one.line);
		for (const path of pruned) {
			const row = mine.get(path);
			const lines = saidOf(path);
			const spoke = lines.join("; ");
			taken.push(path);
			log({ hyphaTreeReleased: path, hypha: of.id, said: lines });
			appendJourneyByPath(
				of.dir,
				`The machine's sweep released the tree at ${path}, since the hypha ${of.sealed ? "is sealed" : "has had no live cell for seven days"}. ${spoke === "" ? "Its provider said nothing of keeping any of it aside" : `Its provider said: ${spoke}`}.`,
			);
			if (row) {
				tell(
					`${named(row)}: released${spoke === "" ? "" : `; its provider said: ${spoke}`}.`,
				);
			}
		}
		for (const { path, reason, refused } of blocked) {
			const row = mine.get(path);
			if (row === undefined || reason === NOT_DUE) continue;
			const lines = saidOf(path);
			kept.push(path);
			log({
				hyphaTreeKept: path,
				hypha: of.id,
				why: reason,
				...(lines.length > 0 ? { said: lines } : {}),
			});
			tell(
				stopped(
					`${named(row)}: stays, since ${refused ? "its provider refused it: " : ""}${reason}`,
				),
			);
		}
	}
	return { taken, kept, ...(stoodDown === undefined ? {} : { stoodDown }) };
}
