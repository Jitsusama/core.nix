/**
 * The trees of a quest that go with the last of its sessions to leave
 * this machine, and those that stay, each with why.
 *
 * A session's carry takes the trees the work broker's records say it
 * holds (work-records.ts). A tree its quest lists that no session
 * holds, as one a session that has since ended cut, went only with
 * the quest's rest (rest.ts), which `pi-carry <quest>` carries and a
 * session's own carry never did. So a quest's last session could leave
 * a machine and its quest's tree stay there, named in nothing that
 * went.
 *
 * So the last session takes them, under its own done file, and its
 * arrival writes it down as holding each (arrive.ts). A tree goes
 * only where every doubt is settled by this machine's own files:
 *
 * - A tree record of this machine's names it, and each such record
 *   names the sessions that hold it. The quest's README is a file a
 *   share brings and any session of the quest writes, so by its word
 *   alone no folder leaves; and a record that names no session, as
 *   one from before sessions were named or a pi that knew none
 *   writes, says a tree is held and not by whom. A tree its hypha
 *   added is named by a record of its own, written as it was added
 *   (harness/lib/internal/quest/workspace/added-tree.ts). One only
 *   such a record names may lie where no arrival takes a tree by
 *   its name, since `tree-add` cuts some inside a checkout's hidden
 *   folder: named there it would be refused after its session had
 *   ended here, so it goes named at a place of its own in the work
 *   tool's trees (along-placed.ts), and stays where its carry is
 *   told of no such folder under home. A tree no record names is
 *   read as one its hypha added, held by no session, where it is
 *   the worktree its checkout names in that checkout's hidden
 *   folder under its hypha's own id: `tree-add` names one so, and
 *   wrote no record before core#14418. Either stays on a machine
 *   that is no cloud room, since only a cloud room's carry runs its
 *   git with a tree's own settings put aside.
 * - No other done file in the quest's handover here names it, where
 *   it stands or at that place: that one went with its own session,
 *   or with the quest's rest, and a second copy would meet the first
 *   where it arrives. One named at that place, by such a done file
 *   or by a record of the leaving session's own, as it is once it
 *   comes back, stays and is said: it may hold work since. One gone
 *   from where it stood, as a settle leaves it, is said nothing of:
 *   nothing lies there to push or to take. While
 *   one of them can't be read, what went can't be told, and none
 *   goes.
 * - Every other session of the quest, and every session the records
 *   say holds the tree, closed on purpose by its own record: it quit
 *   or was swapped out. No process is asked. A record still open, one
 *   parked, one with no record here, and one a crash, a signal or a
 *   reader's guess closed inside the last day (which Restore still
 *   offers back) all count as still here, and so does any session
 *   while a record can't be read, and any a host's roster keeps,
 *   whatever its record says: a host keeps a conversation whose
 *   process ended for a wake to take up. A roster that can't be read
 *   may keep any conversation, so while one can't, or the rosters'
 *   folder can't be listed, or reading them throws, none goes. What
 *   the records say of a tree is said first: it holds whether or
 *   not the roster reads again.
 * - Every holder the records name was on this quest by its own
 *   record: a README is its quest's own sessions' to write, so a
 *   line in it alone claims no tree a session on another quest, or
 *   on none, cut.
 *
 * A tree that doesn't go is left as it was before and said, with why
 * (`saidOfLeft`): it keeps no session from leaving. What it costs:
 * where the quest lists a tree the session doesn't hold, one reading
 * of the session records and, where no other session of the quest is
 * still here, one of the tree records, given up after a minute; and a
 * tree whose holder was lost stays up to a day longer than it need;
 * and on a machine with a host's roster this harness can't read, no
 * tree goes along until a person mends that roster or moves it away,
 * though the records are read all the same to say the truer why.
 * Its host writes over no roster it can't read
 * (host/service/roster.ts), and starts with none where it finds
 * none, so moving one away has its host forget what it kept.
 *
 * What it can't see: two sessions of a quest leaving together each
 * read the other as still here, so the tree stays with both, said to
 * each; `pi-carry <quest>` carries it after.
 *
 * What is said names files and sessions by words a file holds, so a
 * path is written with its breaks as codes and a why on one line: a
 * done file a fenced command named starts no line of its own in a
 * note read as the machine's.
 */

import { readdirSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { type RecordsRead, recordsOff } from "../../core/work/memory.ts";
import { codesShown, oneLine } from "../../mesh/one-line.ts";
import { automatedText } from "../automated.ts";
import { questsDir } from "../paths.ts";
import { recordStillOffered } from "../quest/sessions/boots-kept.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import {
	parseSessionRecord,
	type SessionRecord,
} from "../quest/sessions/session-registry.ts";
import { addedTreeDir, addedTreesRead } from "../quest/workspace/added-tree.ts";
import { rostersRead, unreadRostersSaid } from "../session/host-holds.ts";
import { treeRecordDir, treesHeldByNow } from "../work-records.ts";
import {
	type AlongPlaced,
	alongPlace,
	cutFor,
	liesNowhere,
	placeIn,
	placesTrees,
	saidOfPlaced,
} from "./along-placed.ts";
import { roomTreesLink } from "./arrival-place.ts";
import { type ReadsCredentials, readsHere } from "./credential-files.ts";
import { doneFileOf, doneNames, readHandover, withinHome } from "./handover.ts";
import { folderNamed } from "./held-once.ts";
import { messageOf } from "./message.ts";
import { sessionBegan } from "./older-files.ts";
import { treesListedHere } from "./quest-here.ts";
import type { StartStays } from "./start-placed.ts";
import { type StartTaken, startTakenBy, tellOfStart } from "./start-taken.ts";
import { standing } from "./stays-here.ts";

/** How long the reading of the tree records may take by default. */
const READ_WITHIN_MS = 60_000;

/**
 * How long a session that was lost, not closed on purpose, counts as
 * still here whatever restore says of it: a day, as long as the sweep
 * keeps such a session's trees for Restore to offer back. Past it, one
 * restore still offers counts as here all the same (`goneBy`).
 */
const LOST_HERE_FOR_MS = 24 * 60 * 60_000;

/** A tree of the quest's that stays here, and why. */
export interface TreeLeft {
	readonly path: string;
	readonly why: string;
}

/** A quest's trees at its session's carry: those that go, those left. */
export interface Along {
	readonly go: readonly string[];
	readonly left: readonly TreeLeft[];
	/** Those that go named at a place of their own (along-placed.ts); absent where none does. */
	readonly placed?: readonly AlongPlaced[] | undefined;
}

/**
 * What a session's carry takes: its own trees, its quest's, and the
 * checkout it was started in where that goes by its folder.
 */
export interface Taken {
	readonly own: readonly string[];
	readonly along: Along;
	readonly start?: StartTaken | StartStays | undefined;
}

/** A session, as its carry asks it where it was started and where its log lies, which says when it began (older-files.ts). */
export interface StartedBy {
	getCwd(): string;
	getSessionFile(): string | undefined;
}

/** The session a carry is of, and the folder the work tool cuts trees in. */
export interface StartedIn {
	readonly by: StartedBy;
	readonly trees: string;
	/** Whether the machine it leaves is a cloud room (along-placed.ts's `placesTrees`); its own answer where unsaid. */
	readonly room?: boolean | undefined;
	/** The read its carry makes of each file never added that would go, nothing where it makes none; this machine's (credential-files.ts) where left out. */
	readonly reads?: (() => ReadsCredentials | undefined) | undefined;
}

/** Where the trees that go along are read from. */
export interface AlongPlaces {
	/** The quest store, a folder per quest. */
	readonly quests: string;
	/** The quest workflow's session records (loaded.ts's sessionRegistryDir). */
	readonly registry: string;
	/** The work broker's records (work-records.ts). */
	readonly records: string;
	/** The records of the trees hyphae added here; none are read where unsaid. */
	readonly added?: string;
	/** The folder the work tool cuts trees in, where a tree no arrival takes by its name is named; unsaid, such a tree stays. */
	readonly trees?: string | undefined;
	readonly home: string;
	/** Whether this machine is a cloud room, where a carry's git runs with each tree's own settings put aside (room-git.ts); its own answer where unsaid. */
	readonly room?: boolean | undefined;
	/** The quest's handover folder here, whose done files name what went. */
	readonly handover?: string;
	/** The time now, in milliseconds; the clock's by default. */
	readonly now?: () => number;
	/** How long the tree records may take to read. */
	readonly within?: number;
	/**
	 * What the hosts' rosters here keep and which of them couldn't be
	 * read, from one reading of each; `rostersRead` by default.
	 */
	readonly rosters?: typeof rostersRead;
	/** Reads the tree records; off the thread by default (`recordsOff`). */
	readonly read?: (dir: string) => Promise<RecordsRead>;
	/**
	 * Whether restore still offers a record's session back; by the boots
	 * kept beside `registry` by default (`recordStillOffered`).
	 */
	readonly offered?: (record: SessionRecord) => boolean;
}

/** No tree of the quest's to go or to say. */
const NONE: Along = { go: [], left: [] };

/**
 * What `session`'s carry takes from this machine, whose home is
 * `home`: the trees the broker's records say it holds, read afresh,
 * and of `quest`, the one it has loaded, those that go along and
 * those left, by the done files in `handover`. Rejects where its own
 * trees can't be read; its quest's are then never asked of. Told
 * where it was `started`, it takes that folder too where it is a
 * checkout none of those trees holds and a carry can bring whole
 * (start-taken.ts), and rejects where it is one a carry can't.
 */
export async function treesTakenBy(
	session: string,
	quest: string | undefined,
	home: string,
	handover?: string,
	started?: StartedIn,
): Promise<Taken> {
	const own = await treesHeldByNow(session);
	const along =
		quest === undefined
			? NONE
			: await questTreesAlong(quest, session, own, {
					quests: questsDir(),
					registry: sessionRegistryDir(),
					records: treeRecordDir(),
					added: addedTreeDir(),
					trees: started?.trees,
					room: started?.room,
					home,
					...(handover === undefined ? {} : { handover }),
				});
	if (started === undefined) return { own, along };
	const { by, trees } = started;
	const began = sessionBegan(session, by.getSessionFile());
	const reads = (started.reads ?? readsHere)();
	const start = await startTakenBy(
		session,
		by.getCwd(),
		[...own, ...along.go],
		{ home, trees, began, ...(reads === undefined ? {} : { reads }) },
	);
	return { own, along, start };
}

/**
 * Rejects, as {@link treesTakenBy} does, where the checkout `session`
 * was started in, as `by` says, keeps it on the machine whose home
 * and trees `from` names (start-taken.ts): a look that changes
 * nothing, for a carry to take before it ends its session's run. Its
 * own trees are asked of, since one that holds the folder goes by its
 * record.
 */
export async function startGoesFor(
	session: string,
	by: StartedBy,
	from: { readonly home: string; readonly trees: string },
): Promise<void> {
	const began = sessionBegan(session, by.getSessionFile());
	const held = await treesHeldByNow(session);
	await startTakenBy(session, by.getCwd(), held, { ...from, began });
}

/**
 * `along` less each tree `refuses` gives a reason for, which is left
 * for that reason; and less one it couldn't be asked of, left for
 * that. One named at a place of its own is asked of nowhere: that
 * place lies in the work tool's trees, where every machine takes a
 * tree, and what is asked is of where a tree stands.
 */
export async function alongTaken(
	along: Along,
	refuses: (tree: string) => Promise<string | undefined>,
): Promise<Along> {
	const go: string[] = [];
	const left = [...along.left];
	const placed = new Set((along.placed ?? []).map((one) => one.folder));
	for (const path of along.go) {
		let why: string | undefined;
		try {
			why = placed.has(path) ? undefined : await refuses(path);
		} catch (error) {
			// A quest's tree keeps no session here: unasked, it stays.
			why = `where it goes couldn't be asked whether it takes it: ${messageOf(error)}`;
		}
		if (why === undefined) go.push(path);
		else left.push({ path, why });
	}
	return { ...along, go, left };
}

/** What a session is told of the trees of its quest its carry left. */
export function saidOfLeft(left: readonly TreeLeft[]): string | undefined {
	if (left.length === 0) return undefined;
	return [
		"These trees of this session's hypha stay on the machine it left, and its carry took none of them:",
		...left.map((one) => `- ${codesShown(one.path)}: ${oneLine(one.why)}`),
		"`pi-carry <hypha>` there carries a hypha's rest once no session of it is left.",
	].join("\n");
}

/**
 * Tells the session through `note` which trees of its quest its carry
 * left, before its log is carried, so it reads them where it arrives;
 * nothing where none was left or it has no way to say it. A carry
 * never stops for what it says.
 */
export async function tellOfLeft(
	left: readonly TreeLeft[],
	note: ((text: string) => void | Promise<void>) | undefined,
): Promise<void> {
	const said = saidOfLeft(left);
	if (said === undefined || note === undefined) return;
	try {
		await note(automatedText("a carry left its hypha's trees", said));
	} catch {
		// Said or not, the carry goes on: what stays is no reason to stay.
	}
}

/**
 * Tells the session through `note` what its carry names at another
 * place than it stands at under `home`: the checkout it was started
 * in (start-taken.ts's `tellOfStart`), and those of its hypha's
 * trees `placed` there; before its log is carried, so it reads them
 * where it arrives. Whether either was told, so a carry that then
 * doesn't go can say that neither moved. A carry never stops for
 * what it says.
 */
export async function tellOfMoved(
	{ start, placed = [] }: Pick<Taken, "start"> & Pick<Along, "placed">,
	home: string,
	note: ((text: string) => void | Promise<void>) | undefined,
): Promise<boolean> {
	const started = await tellOfStart(start, home, note);
	const said = saidOfPlaced(placed, home);
	if (said === undefined || note === undefined) return started;
	try {
		await note(automatedText("a carry moved its hypha's trees", said));
		return true;
	} catch {
		// Said or not, the carry goes on.
		return started;
	}
}

/**
 * The trees `quest`'s README lists on this machine beside `own`, the
 * trees `session` holds: which go with its carry, and which are left
 * and why. It never rejects: what can't be read leaves the trees it
 * would have told of.
 */
export async function questTreesAlong(
	quest: string,
	session: string,
	own: readonly string[],
	places: AlongPlaces,
): Promise<Along> {
	const at = (path: string) => folderNamed(path, places.home);
	const mine = new Set(own.map(at));
	const went = wentBefore(places, session);
	const before = typeof went === "string" ? new Set<string>() : went;
	// Where a tree at `folder` is named if it goes from where no arrival
	// takes one: an earlier done file names it there, not where it stands.
	const into = placeIn(places);
	const placeOf = (folder: string) =>
		into === undefined ? undefined : alongPlace(folder, quest, into);
	// By the folder each leads to, as it is listed first.
	const listed = new Map<string, string>();
	// Those a carry named at that place before, each said whatever else is.
	const wentPlaced = new Map<string, TreeLeft>();
	for (const tree of treesListedHere(places.quests, quest)) {
		const folder = at(tree);
		if (mine.has(folder) || before.has(folder) || listed.has(folder)) continue;
		if (wentPlaced.has(folder)) continue;
		const place = placeOf(folder);
		if (
			place === undefined ||
			!(before.has(at(place)) || mine.has(at(place)))
		) {
			listed.set(folder, tree);
			continue;
		}
		if (standing(folder).kind === "gone") continue;
		const lies =
			liesNowhere(folder, places.home) ?? withinHome(folder, places.home);
		const why = whyWentBefore(lies, withinHome(place, places.home));
		wentPlaced.set(folder, { path: tree, why });
	}
	if (listed.size === 0) {
		return wentPlaced.size === 0
			? NONE
			: { go: [], left: [...wentPlaced.values()] };
	}
	const leftAll = (why: string): Along => ({
		go: [],
		left: [
			...wentPlaced.values(),
			...[...listed.values()].map((path) => ({ path, why })),
		],
	});
	if (typeof went === "string") return leftAll(went);
	const sessions = await sessionsRead(places.registry);
	if (typeof sessions === "string") return leftAll(sessions);
	if (!sessions.has(session)) {
		return leftAll(
			"this session's own record wasn't among those read, so who else is on this machine can't be told",
		);
	}
	const kept = keptByHosts(places);
	const offered =
		places.offered ??
		((record: SessionRecord) =>
			recordStillOffered(record, { registry: places.registry }));
	const gone = goneBy(
		sessions,
		kept.holds,
		(places.now ?? Date.now)(),
		offered,
	);
	for (const record of sessions.values()) {
		if (record.quest !== quest || record.sessionId === session) continue;
		if (gone(record.sessionId)) continue;
		return leftAll(
			`session ${record.sessionId} of its hypha isn't known to have left this machine`,
		);
	}
	const held = await heldWithin(places);
	// Records that can't be read say nothing of a tree: a roster's doubt
	// is the lasting cause, and the one a person can end.
	if (typeof held === "string") return leftAll(kept.doubt ?? held);
	// Only a record whose last name is a listed folder's is followed to
	// its folder: a machine keeps thousands, and each look walks the disk.
	const lastNames = new Set(
		[...listed.keys()].map((folder) => basename(folder)),
	);
	const holders = new Map<string, Holders>();
	const names = (record: Named, added: boolean) => {
		if (!lastNames.has(basename(record.path))) return;
		const folder = at(record.path);
		if (!listed.has(folder)) return;
		const named = namedBy(record.sessions);
		const before = holders.get(folder);
		holders.set(folder, {
			sessions: [...(before?.sessions ?? []), ...(named ?? [])],
			unnamed: before?.unnamed === true || named === undefined,
			added: (before?.added ?? true) && added,
		});
	};
	for (const record of held) names(record, false);
	for (const record of addedHere(places)) names(record, true);
	const go: string[] = [];
	const left: TreeLeft[] = [...wentPlaced.values()];
	const placed: AlongPlaced[] = [];
	for (const [folder, path] of listed) {
		const asked = { session, quest, sessions, gone };
		const by =
			holders.get(folder) ?? (cutFor(folder, quest) ? CUT_BEFORE : undefined);
		const nowhere =
			by?.added === true ? liesNowhere(folder, places.home) : undefined;
		const place = nowhere === undefined ? undefined : placeOf(folder);
		const whyUnplaced = () => {
			if (nowhere === undefined) return undefined;
			if (place === undefined) return whyNowhere(nowhere);
			return placesTrees(places) ? undefined : whyOffRoom(nowhere);
		};
		const why = whyStays(by, asked) ?? whyUnplaced() ?? kept.doubt;
		if (why !== undefined) left.push({ path, why });
		else {
			go.push(path);
			if (place !== undefined) placed.push({ folder: path, place });
		}
	}
	return { go, left, ...(placed.length === 0 ? {} : { placed }) };
}

/** Who this machine's tree records say holds one folder. */
interface Holders {
	/** The sessions its records name. */
	readonly sessions: readonly string[];
	/** Whether a record of it names no session it can be told by. */
	readonly unnamed: boolean;
	/** Whether only its hypha's own record of adding it names it. */
	readonly added: boolean;
}

/** Who holds a tree no record names that stands where `tree-add` cuts its hypha's own (along-placed.ts's `cutFor`): its hypha, by no session. */
const CUT_BEFORE: Holders = { sessions: [], unnamed: false, added: true };

/** A tree as a record names it, and the sessions it says hold it. */
interface Named {
	readonly path: string;
	readonly sessions?: unknown;
}

/**
 * The trees hyphae added on this machine, by their own records; none
 * where `places` names no folder of them or it can't be read, which
 * leaves each such tree as one no record names.
 */
function addedHere(places: AlongPlaces): readonly Named[] {
	if (places.added === undefined) return [];
	try {
		return addedTreesRead(places.added);
	} catch {
		return [];
	}
}

/**
 * Why a tree only its hypha's record of adding names stays for where
 * it lies, `named` as it lies under home (along-placed.ts's
 * `liesNowhere`), where its carry is told of no folder under home
 * to name it in. The work tool and an arrival put the trees their records name
 * where every machine takes one; `tree-add` cuts where its provider
 * does, and only one in the trees a room's sessions share, as home
 * reaches them, is taken by its name.
 */
function whyNowhere(named: string): string {
	const link = roomTreesLink();
	const taken =
		link === undefined
			? "none is taken by its name where a place's config tells no trees its sessions share"
			: `one is taken by its name only at ~/${link.join("/")}, as a tree there or its src`;
	return `it lies at ${named}, where no machine puts a tree that arrives: ${taken}`;
}

/**
 * Why a tree that would go named at a place of its own stays on a
 * machine whose carry names none so (along-placed.ts's
 * `placesTrees`), `named` as it lies under home.
 */
function whyOffRoom(named: string): string {
	return `it lies at ${named}, where no machine puts a tree that arrives, and only a cloud machine's carry names such a tree at another place: push its branch, then add it again where this session arrives`;
}

/**
 * Why a tree stays that a carry before this one named at `place`,
 * `named` as it lies under home: the tree that arrived there is the
 * newer of the two wherever work went on, and the files of this one
 * would be laid over it.
 */
function whyWentBefore(named: string, place: string): string {
	return `it lies at ${named}, and a carry before this one named it at ${place}, so it isn't taken again: push its branch from where it lies if it holds work since`;
}

/**
 * The sessions a tree record names, or nothing where it names none
 * it can be told by: no list, an empty one, or one holding what is no
 * text. A record is a file anybody may edit.
 */
function namedBy(sessions: unknown): string[] | undefined {
	if (!Array.isArray(sessions) || sessions.length === 0) return undefined;
	const named = sessions.filter(
		(one): one is string => typeof one === "string",
	);
	return named.length === sessions.length ? named : undefined;
}

/** Who asks whether a tree goes, and what was read to answer it. */
interface Asked {
	readonly session: string;
	readonly quest: string;
	readonly sessions: ReadonlyMap<string, SessionRecord>;
	readonly gone: (session: string) => boolean;
}

/**
 * Why the tree whose holders the records give as `by` stays, or
 * nothing where it goes: each doubt in turn, as the header lists them.
 */
function whyStays(by: Holders | undefined, asked: Asked): string | undefined {
	if (by === undefined) {
		return "no tree record of this machine names it, so only its hypha's README says it is the hypha's";
	}
	if (by.unnamed) {
		return "a tree record of this machine names it and no session that holds it, so who holds it can't be told";
	}
	const holder = by.sessions.find(
		(id) => id !== asked.session && !asked.gone(id),
	);
	if (holder !== undefined) {
		return `session ${holder} holds it and isn't known to have left this machine`;
	}
	for (const id of by.sessions) {
		const record = asked.sessions.get(id);
		if (record === undefined || record.quest === asked.quest) continue;
		return record.quest === undefined
			? `session ${id}, which held it, was on no hypha by its record, so only its hypha's README says it is the hypha's`
			: `session ${id}, which held it, was on another hypha, ${record.quest}`;
	}
	return undefined;
}

/** What the hosts' rosters here keep, and what they leave in doubt. */
interface KeptByHosts {
	/** The sessions the rosters that were read keep, each by its host. */
	readonly holds: ReadonlyMap<string, string>;
	/** Why no tree goes, where a roster couldn't be read. */
	readonly doubt?: string;
}

/**
 * The sessions the hosts' rosters here keep, each by its host. Where
 * one couldn't be read, or reading them threw, why no tree goes too:
 * such a roster may keep any conversation, one whose record reads as
 * closed among them. It is a tree's why only where the records give
 * none, and says what ends it, which only a person does.
 */
function keptByHosts(places: AlongPlaces): KeptByHosts {
	const told =
		"so which sessions a host still keeps on this machine can't be told until";
	try {
		const { holds, unread } = (places.rosters ?? rostersRead)();
		return unread.length === 0
			? { holds }
			: {
					holds,
					doubt: `${unreadRostersSaid(unread)}, ${told} each is mended by hand or moved away, which has its host forget what it kept; no host writes over one it can't read`,
				};
	} catch (error) {
		// A reading that fails leaves the trees, never the carry.
		return {
			holds: new Map(),
			doubt: `the hosts' rosters here couldn't be read, ${told} they read again: ${oneLine(messageOf(error))}`,
		};
	}
}

/**
 * The folders the done files in the quest's handover here name, but
 * `session`'s own, which a carry made again replaces: each went with
 * another session, or with the quest's rest. Where the handover or
 * one of them can't be read, why: what went with it can't be told.
 */
function wentBefore(
	places: AlongPlaces,
	session: string,
): Set<string> | string {
	const { handover, home } = places;
	const went = new Set<string>();
	if (handover === undefined) return went;
	let names: string[];
	try {
		names = readdirSync(handover);
	} catch (error) {
		// No handover yet: nothing has been carried from here.
		if (noSuch(error)) return went;
		return `its hypha's handover here couldn't be read, so what went before can't be told: ${messageOf(error)}`;
	}
	for (const name of doneNames(names)) {
		if (name === session) continue;
		const done = readHandover(doneFileOf(handover, name));
		if (done === undefined) {
			return `the done file of ${name} in its hypha's handover here couldn't be read, so what went with it can't be told`;
		}
		for (const tree of done.trees) went.add(folderNamed(tree.path, home));
	}
	return went;
}

/**
 * Every session record in `dir`, by its session; none where there is
 * no such folder, as on a machine where no session has loaded a quest.
 * Where the folder can't be listed, or one record can't be read or
 * parsed, why: such a record may be a session of any quest, holding
 * any tree.
 */
async function sessionsRead(
	dir: string,
): Promise<Map<string, SessionRecord> | string> {
	const records = new Map<string, SessionRecord>();
	let names: string[];
	try {
		names = await readdir(dir);
	} catch (error) {
		if (noSuch(error)) return records;
		return `the session records in ${dir} couldn't be read: ${messageOf(error)}`;
	}
	// One at a time: a machine keeps hundreds, and opening them all at
	// once is what runs it out of descriptors.
	for (const name of names.filter((one) => one.endsWith(".json"))) {
		let record: SessionRecord | undefined;
		try {
			record = parseSessionRecord(
				JSON.parse(await readFile(join(dir, name), "utf8")),
			);
		} catch {
			// Gone since the listing, half written or out of reach: unread.
			record = undefined;
		}
		if (record === undefined) {
			return `the session record ${name.slice(0, -".json".length)} couldn't be read, so who is still on this machine can't be told`;
		}
		records.set(record.sessionId, record);
	}
	return records;
}

/** Whether a failure says nothing stands at the path asked for. */
function noSuch(error: unknown): boolean {
	return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/**
 * Whether a session has left this machine for good, by `records`
 * and the rosters' `kept`: it closed on purpose, or was lost over a
 * day before `now` and restore offers it back no more, as `offered`
 * says. One a roster keeps, one parked, one whose record is open, and
 * one with no record here haven't, as far as anything says. Until 18
 * December 2026 a day alone decided: after a stop of sixteen days
 * every session it took read as gone for good, so the first of a
 * hypha's sessions carried elsewhere was taken for its last and took
 * with it the trees its siblings, still to be restored, held.
 */
function goneBy(
	records: ReadonlyMap<string, SessionRecord>,
	kept: ReadonlyMap<string, string>,
	now: number,
	offered: (record: SessionRecord) => boolean,
): (session: string) => boolean {
	return (session) => {
		if (kept.has(session)) return false;
		const record = records.get(session);
		if (record?.closedAt === undefined) return false;
		const { endReason } = record;
		if (endReason === "quit" || endReason === "swapped") return true;
		if (endReason === undefined || endReason === "parked") return false;
		if (now - Date.parse(record.closedAt) <= LOST_HERE_FOR_MS) return false;
		return !offered(record);
	};
}

/**
 * Every tree the broker's records name, or why they couldn't be told
 * in their time. A reading given up runs on to its end: one more
 * reading is the most a carry leaves behind, since it asks once.
 */
async function heldWithin(
	places: AlongPlaces,
): Promise<RecordsRead["trees"] | string> {
	const within = places.within ?? READ_WITHIN_MS;
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<string>((tell) => {
		timer = setTimeout(
			() =>
				tell(
					`this machine's tree records weren't read in ${within} ms, so who holds it can't be told`,
				),
			within,
		);
	});
	try {
		const read = (places.read ?? recordsOff)(places.records).then(
			(records) => records.trees,
		);
		return await Promise.race([read, late]);
	} catch (error) {
		return `this machine's tree records couldn't be read, so who holds it can't be told: ${messageOf(error)}`;
	} finally {
		clearTimeout(timer);
	}
}
