/**
 * What a carry leaves on this machine that its session isn't told of
 * otherwise: each tree it leaves whole because it is on no branch,
 * the files git ignores in each tree it takes,
 * the facts remembered in the session's folder while no quest was
 * loaded, and what of its quest's scratch folder its archive leaves
 * out (stays-scratch.ts).
 *
 * A carry takes a tree's changes as git sees them, untracked files
 * included and ignored ones left out (changes.ts), and a quest's
 * facts alone (notes.ts). A tree's ignored files are what a session
 * wrote that no commit holds: a `.env`, a build's output, a folder of
 * installed packages. Once the tree has arrived its worktree here is
 * let go, its ignored files with it (settle.ts), and a cloud room is
 * turned down after its sessions are carried, so what stayed is then
 * gone, and nothing had said it was there.
 *
 * So the session is told, in its own conversation and before that is
 * carried, so that it reads it where it arrives: each tree's ignored
 * paths by name, a folder holding nothing else as one name, how many
 * facts stay, the scratch folder's paths that stay by name, and how
 * many its `tmp` holds with the first of them. Nothing is refused for them and none is carried:
 * an ignored file is as often a credential or a gigabyte of packages
 * as it is work, and which it is isn't the carry's to say. What that
 * costs is one listing a tree, which walks no folder git ignores
 * whole, and a walk of the scratch, which a carry makes again as it
 * packs it.
 *
 * What it says is read while the carry packs its trees, and written
 * once they are packed, before the carry takes its log: the reading
 * was all that stood between a move's order and its packing, 0.2 s
 * of it for four trees and 0.6 s for twenty on 18 December 2026, and
 * nothing it reads is changed by a tree's packing. A carry a tree
 * keeps here is so told nothing of what stays.
 *
 * The reading begins when the carry says its trees have begun to
 * pack, and no sooner. Each git of it is started from the session's
 * one thread, behind a read of the tree's settings that thread waits
 * for (room-git.ts), two gits a tree: begun ahead of the carry it
 * held that thread while the carry gathered its work and started a
 * process for each tree, and the first tree of twenty was packed 2.0
 * to 2.3 s after the carry began where it had been 1.6 (18 December
 * 2026, three moves each way). Begun once those processes are
 * started, it runs while they load and pack, and takes nothing from
 * them.
 *
 * The note is still written before the carry is known to go, since it
 * must be in the log the carry takes. So where the carry then doesn't
 * go, a second note says so (toldWhatStays): the first is in a
 * conversation nothing is taken out of, and would otherwise tell a
 * session that never left to make its files again. A carry doesn't
 * go in two ways: it throws before its done file is written, or it
 * writes one and its node says after that nothing started.
 */

import type { Exec } from "../../core/exec/index.ts";
import {
	type MemoryStore,
	memoryDbPath,
	openMemoryStore,
} from "../../memory/index.ts";
import {
	codesShown,
	cutMiddle,
	oneLine,
	plainQuotes,
} from "../../mesh/one-line.ts";
import { count as counted } from "../../ui/count.ts";
import { automatedText } from "../automated.ts";
import { messageOf } from "./message.ts";
import {
	ownSettingsAsideOnRoom,
	type RoomTrees,
	whyNotRun,
} from "./room-git.ts";
import { WIDE } from "./scratch-parts-packed.ts";
import { headOf } from "./stays-here.ts";
import {
	type ScratchOf,
	type ScratchThere,
	type ScratchUnlisted,
	scratchIn,
} from "./stays-scratch.ts";
import { packedAtOnce, packedInOrder, packsTogether } from "./trees-packed.ts";

/**
 * How many trees on no branch are named; the rest are counted. On 23
 * November 2026 one session held 87 such trees, and a line for each
 * is more than the conversation it is written into should carry.
 */
const OFF_BRANCH_NAMED = 20;

/**
 * A tree on no branch, as its session is told of it: a carry takes a
 * tree by its branch, so this one stays whole (carry-away.ts). That
 * was said on the screen and the standard error of the machine left,
 * and nowhere a session carried off it reads: on 16 December 2026 a
 * session's sixth tree, clean and on no branch, did not come and no
 * line of its arrival said so. Its commit is what telling a tree on
 * a branch from one on none has already read (stays-here.ts), so
 * naming it costs no git more. What is changed there is not read: a
 * status walks the whole tree and nothing here would end one, in
 * front of a carry that must be fast.
 */
export interface OffBranch {
	readonly tree: string;
	/** The commit it is at, whole, as git named it. */
	readonly commit: string;
}

/** How many of a tree's ignored paths are named; the rest are counted. */
const NAMED = 8;

/**
 * How long a path is said at most, its middle cut past that: a name
 * is its file's to choose, and eight of any length would bury the
 * note. What a cut costs is the middle of a long name.
 */
const NAME_SHOWN = 120;

/**
 * How long a reason of git's or the store's is said at most, its
 * middle cut past that: git warns before it says what was fatal and
 * says the cure after, so both ends are kept, and no more of an
 * output that may run to pages. What a cut costs is its middle.
 */
const REASON_SHOWN = 300;

/** What marks the note of what stays, which its taking back names it by. */
const TAKES_NONE = "a carry takes none of these";

/** What git ignores in one tree a carry takes. */
export interface IgnoredThere {
	readonly tree: string;
	/** The first of them, a folder ignored whole as one name ending `/`. */
	readonly names: readonly string[];
	/** How many there are past those named. */
	readonly more: number;
}

/** A tree whose ignored files git couldn't list, and why. */
export interface Unlisted {
	readonly tree: string;
	readonly unread: string;
}

/** What a carry leaves here unsaid, as the session is told it. */
export interface StaysUnsaid {
	/** The machine the session is carried to. */
	readonly to: string;
	/** This machine. */
	readonly here: string;
	/** The trees it leaves whole because each is on no branch. */
	readonly offBranch?: readonly OffBranch[];
	readonly ignored: readonly (IgnoredThere | Unlisted)[];
	/**
	 * The facts remembered in `folder` under no quest, where any are, or
	 * why they couldn't be counted.
	 */
	readonly loose?:
		| { readonly folder: string; readonly facts: number }
		| { readonly folder: string; readonly unread: string };
	/** What of its quest's scratch folder stays, or why it couldn't be listed. */
	readonly scratch?: ScratchThere | ScratchUnlisted | undefined;
}

/** A carry about to go, as what it leaves unsaid is read for it. */
export interface Leaving {
	readonly exec: Exec;
	/** The trees it takes. */
	readonly trees: readonly string[];
	/** The room's shared trees, on a cloud room. */
	readonly room?: RoomTrees | undefined;
	readonly to: string;
	readonly here: string;
	/**
	 * The checkout its session was started in, where its carry takes
	 * it: one read only by runs inside the session's fence (`fenced`)
	 * has no git started in it here, since a fenced command can write
	 * its settings, and is said as one git listed nothing of.
	 */
	readonly start?:
		| { readonly folder: string; readonly fenced?: unknown }
		| undefined;
	/** The folder its session works in. */
	readonly folder: string;
	/** How many facts are remembered in a folder under no quest. */
	readonly loose: (folder: string) => Promise<number>;
	/**
	 * Its quest and that quest's scratch folder here, where it has one,
	 * with its temporary folder where that lies apart, and what the
	 * machine it goes to lays of a scratch.
	 */
	readonly scratch?: ScratchOf | undefined;
}

/** Why nothing git ignores is listed of a checkout only a run inside its session's fence reads. */
const FENCED_UNLISTED =
	"a sandboxed command can write its git settings, so no git of the carry's own is started in it; what git ignores there stays, unlisted";

/** How a carry writes a note into its session's conversation. */
type Note = (text: string) => void | Promise<void>;

/** A carry about to go, its facts counted in this machine's store unless it says how. */
export type LeavingHere = Omit<Leaving, "loose"> & {
	readonly loose?: Leaving["loose"] | undefined;
};

/**
 * Tells the session of the carry `leaving`, through `note`, what it
 * leaves here unsaid, and answers whether it was told; nothing is
 * told where it leaves none, or is given no way to say it. A carry
 * never stops for what it says, so a read or a note that throws says
 * nothing and the work goes all the same.
 */
export async function tellWhatStays(
	leaving: LeavingHere,
	note: Note | undefined,
): Promise<boolean> {
	return noted(await readWhatStays(leaving, note), note);
}

/** A carry that tells its session something before it takes its log. */
export interface TellsFirst {
	/**
	 * Asked once the carry's trees are packed and it is known to go so
	 * far, before its session's log is taken: what that log must hold
	 * is written by the time this answers. A carry given one packs its
	 * trees first, since what is told is read beside them; any other
	 * takes its log first.
	 */
	readonly tellsFirst?: (() => Promise<void>) | undefined;
	/**
	 * Asked once the carry has begun to pack its trees, each one's
	 * packing started as far as the carry starts them together: what
	 * is told may be read from then on, beside the packing. It answers
	 * at once and never throws.
	 */
	readonly readsBeside?: (() => void) | undefined;
}

/**
 * Runs `carry` beside the reading of what the carry `leaving` leaves
 * here unsaid, answering what it answers. `carry` is handed, second,
 * the two things a carry asks of it (a carry's `tellsFirst` and
 * `readsBeside`). `readsBeside` begins the reading, once however
 * often it is asked. `tellsFirst` waits for the reading, beginning
 * it where nothing has, and writes the note, once however often it
 * is asked. A carry that answers without asking has it told then.
 *
 * Where `carry` throws after that note was written, or after another
 * its caller wrote of the move and says so with `told`, a second says
 * the carry didn't go, and what `carry` threw is thrown on, whether or
 * not the second was written. One that throws before it asked is
 * told nothing of what stays, and a reading it began is waited out,
 * so no git of it outlasts the carry.
 *
 * `carry` is handed first how to say the same later, for a carry
 * found never to have left only once it answered: asked, it writes
 * that second note where the first was written and none was since,
 * and never throws.
 */
export async function toldWhatStays<T>(
	leaving: LeavingHere,
	note: Note | undefined,
	carry: (
		didntGo: () => Promise<void>,
		telling: Required<TellsFirst>,
	) => Promise<T>,
	told = false,
): Promise<T> {
	let read: Promise<string | undefined> | undefined;
	const reads = (): Promise<string | undefined> => {
		read ??= readWhatStays(leaving, note);
		return read;
	};
	let stays = false;
	let asked: Promise<void> | undefined;
	const tells = (): Promise<void> => {
		asked ??= reads().then(async (said) => {
			stays = await noted(said, note);
		});
		return asked;
	};
	let taken = false;
	const didntGo = async (): Promise<void> => {
		if (taken || !(stays || told)) return;
		taken = true;
		await takeBack(leaving, note, stays);
	};
	try {
		const carried = await carry(didntGo, {
			tellsFirst: tells,
			// It never rejects: a reading that throws reads nothing.
			readsBeside: () => void reads(),
		});
		await tells();
		return carried;
	} catch (error) {
		await (asked ?? read);
		await didntGo();
		throw error;
	}
}

/**
 * What the session of the carry `leaving` is to be told stays, read
 * now; nothing where it leaves none, has no way to be told, or the
 * reading throws, since what stays is no reason to stay.
 */
async function readWhatStays(
	leaving: LeavingHere,
	note: Note | undefined,
): Promise<string | undefined> {
	if (note === undefined) return undefined;
	try {
		return await whatStaysUnsaid({
			...leaving,
			loose: leaving.loose ?? looseHere,
		});
	} catch {
		return undefined;
	}
}

/** Writes `said` of what stays through `note`, answering whether it was written. */
async function noted(
	said: string | undefined,
	note: Note | undefined,
): Promise<boolean> {
	if (said === undefined || note === undefined) return false;
	try {
		await note(automatedText(TAKES_NONE, said));
		return true;
	} catch {
		// Said or not, the carry goes on.
		return false;
	}
}

/**
 * Tells the session its carry didn't go, so its note of what stays
 * asks nothing. That note is named by its mark and not as the one
 * above, since the carry may have written others since, and those
 * are said to speak of a move that didn't happen; where no note of
 * what `stays` was written, only those are spoken of.
 */
async function takeBack(
	{ to, here }: Pick<LeavingHere, "to" | "here">,
	note: Note | undefined,
	stays: boolean,
): Promise<void> {
	const named = stays
		? `, and so is everything named in the note above marked "${TAKES_NONE}": none of it needs making again or copying. Any other note`
		: ". Any note";
	try {
		await note?.(
			automatedText(
				"a carry didn't go",
				`The carry to ${oneLine(to)} didn't go, so this session is still on ${oneLine(here)}${named} of that carry above speaks of a move that didn't happen.`,
			),
		);
	} catch {
		// Why the carry didn't go is what its caller must hear, not this.
	}
}

/** How many facts this machine's memory store holds for `folder` under no quest. */
async function looseHere(folder: string): Promise<number> {
	const store = await openMemoryStore(await memoryDbPath());
	try {
		return await looseIn(store, folder);
	} finally {
		await store.close();
	}
}

/** What one tree leaves here unsaid: itself, on no branch, or what git ignores in it. */
interface StaysOf {
	readonly offBranch?: OffBranch;
	readonly ignored?: IgnoredThere | Unlisted | undefined;
}

/**
 * What the session of the carry `leaving` is told it leaves here
 * unsaid, or nothing where it leaves none. A tree on no branch stays
 * here whole, so it is named with its commit and read for nothing
 * more: not what is changed there, nor what git ignores in it.
 */
export async function whatStaysUnsaid(
	leaving: Leaving,
): Promise<string | undefined> {
	// As the carry's own git runs: on a room, a tree's settings put aside.
	const exec = ownSettingsAsideOnRoom(leaving.exec, leaving.room);
	const fenced =
		leaving.start?.fenced === undefined ? undefined : leaving.start.folder;
	const read = async (tree: string): Promise<StaysOf> => {
		if (tree === fenced) return { ignored: { tree, unread: FENCED_UNLISTED } };
		const head = await headOf(exec, tree);
		if (head.kind === "none")
			return { offBranch: { tree, commit: head.commit } };
		if (head.kind !== "branch") return {};
		return { ignored: await ignoredIn(exec, tree) };
	};
	// Read as the carry then packs them: on a room several at a time,
	// where 27 read one after another took 103 seconds (18 December),
	// and said in the order they were given.
	const stays = await packedInOrder(
		leaving.trees,
		(tree) => tree !== fenced && packsTogether(leaving.room),
		read,
		() => false,
		packedAtOnce(leaving.trees),
	);
	return saidOfWhatStays({
		to: leaving.to,
		here: leaving.here,
		offBranch: stays.flatMap((one) => one.offBranch ?? []),
		ignored: stays.flatMap((one) => one.ignored ?? []),
		loose: await looseOf(leaving),
		scratch:
			leaving.scratch === undefined
				? undefined
				: await scratchIn(
						leaving.scratch.folder,
						leaving.scratch.quest,
						leaving.trees,
						leaving.scratch.temp,
						leaving.scratch,
					),
	});
}

/** The facts in the session's folder under no quest, or why they weren't counted. */
async function looseOf({
	folder,
	loose,
}: Leaving): Promise<NonNullable<StaysUnsaid["loose"]>> {
	try {
		// None counted is said as nothing, where the words are made.
		return { folder, facts: await loose(folder) };
	} catch (error) {
		// A store that can't be read may hold some, so that is what is said.
		return { folder, unread: messageOf(error) };
	}
}

/**
 * What git ignores in the tree at `tree`, asked through `exec`;
 * nothing where it ignores none there.
 */
export async function ignoredIn(
	exec: Exec,
	tree: string,
): Promise<IgnoredThere | Unlisted | undefined> {
	const listed = await exec("git", [
		"-C",
		tree,
		// The folder entered, whatever its settings name as its work tree.
		"--work-tree=.",
		"ls-files",
		"--others",
		"--ignored",
		"--exclude-standard",
		// A folder git ignores whole is one name, and isn't walked.
		"--directory",
		"-z",
	]);
	// The carry that follows is refused in the same words.
	if (whyNotRun(listed) !== undefined) return undefined;
	if (listed.code !== 0) {
		return {
			tree,
			unread: listed.stderr.trim() || `git exited ${listed.code}`,
		};
	}
	const names = outermost(
		listed.stdout.split("\0").filter((name) => name !== ""),
	);
	if (names.length === 0) return undefined;
	return {
		tree,
		names: names.slice(0, NAMED),
		more: Math.max(0, names.length - NAMED),
	};
}

/**
 * `names` as git lists them, less each that lies in a folder listed
 * before it: git names a folder holding nothing but what it ignores,
 * then that folder's own names again.
 */
function outermost(names: readonly string[]): string[] {
	const kept: string[] = [];
	let folder: string | undefined;
	for (const name of names) {
		if (folder !== undefined && name.startsWith(folder)) continue;
		kept.push(name);
		if (name.endsWith("/")) folder = name;
	}
	return kept;
}

/**
 * How many facts `store` holds for the folder at `folder` under no
 * quest: what a session there remembered while none was loaded.
 */
export async function looseIn(
	store: MemoryStore,
	folder: string,
): Promise<number> {
	return (await store.active({ kind: "project", path: folder })).length;
}

/** What the session is told of `stays`, or nothing where nothing does. */
export function saidOfWhatStays(stays: StaysUnsaid): string | undefined {
	const to = oneLine(stays.to);
	const lines = [
		...offBranchLines(stays.offBranch ?? []),
		...stays.ignored.map(ignoredLine),
		...looseLine(stays.loose),
		...scratchLine(stays.scratch),
	];
	if (lines.length === 0) return undefined;
	const here = oneLine(stays.here);
	return [
		`A carry to ${to} takes what git tracks or would add in each tree, the hypha's facts and its scratch folder but for what is named here. These stay on ${here}:`,
		...lines,
		`Make again on ${to} whatever of these is needed, or have it copied from ${here} while that machine stands.`,
	].join("\n");
}

/**
 * The lines for the trees on no branch: each with the commit it is
 * at, which is what to cut it again at, and that nothing more was
 * read of it. The first `OFF_BRANCH_NAMED` are named and the rest
 * counted.
 */
function offBranchLines(trees: readonly OffBranch[]): string[] {
	const more = trees.length - OFF_BRANCH_NAMED;
	return [
		...trees
			.slice(0, OFF_BRANCH_NAMED)
			.map(
				(one) =>
					`- ${codesShown(one.tree)}: it is on no branch, so it stays whole. It is at ${oneLine(one.commit)}; what is changed or never added there wasn't read, nor whether a remote holds that commit.`,
			),
		...(more > 0
			? [
					`- ${counted(more, "more tree")} on no branch ${more === 1 ? "stays" : "stay"} whole too, not named here.`,
				]
			: []),
	];
}

/**
 * One tree's line. A path is written with its breaks as codes, so a
 * file named with a line break starts no line of its own.
 */
function ignoredLine(one: IgnoredThere | Unlisted): string {
	const tree = codesShown(one.tree);
	if ("unread" in one) {
		return `- ${tree}: git couldn't list what it ignores there: ${reasonSaid(one.unread)}`;
	}
	const named = one.names.map(nameSaid).join(", ");
	const rest = one.more > 0 ? ` and ${one.more} more` : "";
	return `- ${tree}: ${counted(one.names.length + one.more, "path")} git ignores: ${named}${rest}`;
}

/**
 * One ignored path, in quotes it can't close: a name holding a comma,
 * a quote or the words that count the rest would otherwise read as
 * the list's own.
 */
function nameSaid(name: string): string {
	return `"${cutMiddle(codesShown(plainQuotes(name)), NAME_SHOWN)}"`;
}

/** Why something couldn't be read, on one line and at no great length. */
function reasonSaid(reason: string): string {
	return cutMiddle(oneLine(reason), REASON_SHOWN);
}

/**
 * The line for the quest's scratch folder, where it holds what stays
 * or couldn't be listed: the paths its archive leaves out, those it
 * leaves out only for their size, which a carry in parts takes, then
 * how many entries its `tmp` holds and the first of them. A quest's
 * name and a folder's are written as a tree's is, so neither starts a
 * line of its own.
 */
function scratchLine(scratch: StaysUnsaid["scratch"]): string[] {
	if (scratch === undefined) return [];
	const whose = `${codesShown(scratch.quest)}'s scratch folder, ${codesShown(scratch.folder)}`;
	if ("unread" in scratch) {
		return [`- ${whose}, couldn't be listed: ${reasonSaid(scratch.unread)}`];
	}
	const named = scratch.names.map(nameSaid).join(", ");
	const rest = scratch.more > 0 ? ` and ${scratch.more} more` : "";
	const entries = scratch.names.length + scratch.more;
	const parts = [
		...(entries > 0
			? [
					`${counted(entries, "entry", "entries")} a carry takes none of: ${named}${rest}`,
				]
			: []),
		...sizedSaid(scratch.sized),
		...(scratch.tmp > 0
			? [tempSaid(scratch.tmp, "its tmp/", scratch.tmpNamed)]
			: []),
		...apartSaid(scratch.apart),
	];
	return [`- ${whose}, outside its handover: ${parts.join("; and ")}`];
}

/**
 * The paths of a scratch that stay only for their size: said as
 * going or staying by how the carry sends the scratch, which isn't
 * known as the note is written, and which its arrival says where
 * much stayed (scratch-told.ts) and the machine it lands on holds a
 * harness that tells of it, which this one can't know. A folder that takes the scratch past
 * the entries a carry in parts walks stays whole either way, which
 * the walk this note is written by, on one archive's bounds, can't
 * tell of any one folder: so the bound is said, with the way past it.
 */
function sizedSaid(sized: ScratchThere["sized"]): string[] {
	if (sized === undefined) return [];
	const entries = sized.names.length + sized.more;
	if (entries === 0) return [];
	const one = entries === 1;
	const named = sized.names.map(nameSaid).join(", ");
	const rest = sized.more > 0 ? ` and ${sized.more} more` : "";
	return [
		`${counted(entries, "entry", "entries")} past what one archive takes, which ${one ? "goes" : "go"} where the carry sends the scratch in parts and ${one ? "stays" : "stay"} where it doesn't, as the carry's done file says with the bytes of each and the session is told where it arrives, of a mebibyte or more, by a harness that tells of what stayed, but for a folder that takes the scratch past ${WIDE.entries} entries, which stays whole either way unless it is packed as one file in the scratch first: ${named}${rest}`,
	];
}

/**
 * What the quest's temporary folder holds where it lies apart from the
 * scratch, named by where it is since the scratch's path doesn't say.
 */
function apartSaid(apart: ScratchThere["apart"]): string[] {
	if (apart === undefined) return [];
	const where = codesShown(apart.folder);
	return [
		apart.held === undefined
			? `what is in ${where}, the TMPDIR of its commands, which couldn't be listed`
			: tempSaid(apart.held, where, apart.named),
	];
}

/**
 * The `held` entries of the temporary folder said as `where`, which
 * no carry takes, and the first of them by name: a session that kept
 * a result there reads what it left, and not only how many. Each name
 * is written as an ignored path's is, since a command chose it.
 */
function tempSaid(
	held: number,
	where: string,
	named: readonly string[] = [],
): string {
	const said = `${counted(held, "entry", "entries")} in ${where}, the TMPDIR of its commands, which no carry takes`;
	if (named.length === 0) return said;
	const rest = held > named.length ? ` and ${held - named.length} more` : "";
	return `${said}: ${named.map(nameSaid).join(", ")}${rest}`;
}

/** The line for the facts under no quest, where any stay or went uncounted. */
function looseLine(loose: StaysUnsaid["loose"]): string[] {
	if (loose === undefined) return [];
	const folder = codesShown(loose.folder);
	if ("unread" in loose) {
		return [
			`- the facts remembered in ${folder} while the session extended no hypha couldn't be counted: ${reasonSaid(loose.unread)}`,
		];
	}
	return loose.facts > 0
		? [
				`- ${counted(loose.facts, "fact")} remembered in ${folder} while the session extended no hypha`,
			]
		: [];
}
