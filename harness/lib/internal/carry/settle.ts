/**
 * Letting go of the place a carried session left, once it has arrived:
 * `pi-carry settle`, run by the mycelium node on the machine it left,
 * only after the arrival is confirmed and the carry has passed the
 * launcher's Carried day, so a Carry Back within the day lands on trees
 * still whole (KP0L6A, 16 Nov).
 *
 * Each tree the session's done file names goes only when it holds
 * nothing the carry lacks: on the branch it was carried on, at the
 * commit carried, with uncommitted changes the same as the patch that
 * went. One holding anything since keeps every tree where it is, named
 * with why, since its work went nowhere. So does one holding a file
 * git is told to pass over, as a sparse checkout's settings or a mark
 * laid by hand can have it, since no patch says what was written
 * there. A worktree is let go by git, which leaves its branch naming
 * its commits; a checkout of its own stays, being the person's, but
 * one a hypha cut for itself on a cloud room, which goes as a worktree
 * does (settle-room-tree.ts). Files git ignores go with the worktree,
 * as the carry left them out: build output, never work. A tree another
 * live session or process here stands in stays too, though it changed
 * nothing, since a quest's sessions share its trees (KP0L6A, 16 Nov).
 *
 * Where the machine gives a way to, its hypha's temporary folder is
 * shed once the trees are settled, or said to stay with a tree that
 * was kept (settle-temp.ts). The folder the session began in is then
 * asked after, where the machine gives a way to: one a spawn made for
 * the session on a cloud room goes once what is only in it is
 * captured (`../room/lane-goes.ts`), and what comes of it fails no
 * settle. A settle asked of one tree asks after no folder.
 *
 * Asked of one tree, as a session that has landed asks of the machine
 * it left through its node, a settle judges and lets go that tree
 * alone, by what it holds, whatever the carry's other trees hold: the
 * session asked for it by name, and what stays is still whole for a
 * carry back. It says nothing of the others and sheds no temporary
 * folder, which is the whole carry's to settle. What it costs is that
 * a tree let go so is gone while a tree beside it still keeps the
 * carry from settling whole. A tree of the same carry that lies
 * inside the one named would go with its folder, so it is judged too
 * and keeps the named one where it holds more.
 *
 * A hypha's tree its carry named at a place of its own stands where
 * its hypha cut it, not at that place, and its done file says where
 * (stood-at.ts): it is judged, said and let go there while nothing
 * stands at the place, asked for by either name, and stays while
 * another session of its hypha may run here.
 *
 * A settle judges what a tree holds and who stands in it here. That
 * the session landed where it was carried to is its caller's to
 * know, for one tree as for the whole carry: the node asks only once
 * it sees the session run on the machine that asks. Nothing here
 * keeps two settles of one carry apart either; the node runs one at
 * a time.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	realpathSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { isAbsolute, join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { codesShown } from "../../mesh/one-line.ts";
import { count, verb } from "../../ui/count.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { passedOver, patchChanges } from "./changes.ts";
import {
	doneFileOf,
	type HandedTree,
	type Handover,
	readHandover,
	underHome,
} from "./handover.ts";
import type { LeftBy } from "./left-by.ts";
import { whyTopElsewhere } from "./own-top.ts";
import { ownSettingsAsideOnRoom, type RoomTrees } from "./room-git.ts";
import {
	heldUnderOtherNames,
	hyphaOf,
	leftOf,
	letRoomTreeGo,
	ownCheckout,
	repositoryIn,
	takeLeft,
	worktreesBeside,
} from "./settle-room-tree.ts";
import {
	recorded,
	shedTemp,
	type TempLine,
	type TempShed,
} from "./settle-temp.ts";
import { asLeft, namesOf, sharedStill } from "./stood-at.ts";

/** One line settling says, as `pi-carry settle` prints it. */
export type SettleLine =
	| {
			readonly kind: "tree";
			/** Within home, as the done file names it: where it stood, for one judged there. */
			readonly path: string;
			readonly did: "let go" | "gone" | "stays" | "kept";
			readonly why?: string;
	  }
	| TempLine
	| {
			readonly kind: "lane";
			/** The folder the session began in. */
			readonly path: string;
			readonly did: "let go" | "stays";
			readonly why?: string;
			/** Where what was only in it is kept, once it is let go. */
			readonly capture?: string;
	  }
	| { readonly kind: "settled"; readonly session: string; readonly let: number }
	| { readonly kind: "failed"; readonly why: string };

/** The folder a carried session began in, as a settle asks after it. */
export interface LaneLeft {
	readonly folder: string;
	readonly session: string;
	/** The hypha it was carried for. */
	readonly quest: string;
}

/** What settling needs. */
export interface Settling {
	readonly exec: Exec;
	/** This machine's handover folder for the quest, holding the done file. */
	readonly from: string;
	readonly session: string;
	readonly home: string;
	/** Whether a pi runs the session on this machine again. */
	readonly runsHere: boolean;
	/** Why something live here stands in `folder`, or nothing ({@link holderIn}). */
	readonly holderOf: (folder: string) => Promise<string | undefined>;
	/** Drops the work broker's record of a tree let go. */
	readonly forget: (folder: string) => void;
	/**
	 * Why a session of `hypha` may run on this machine still, or
	 * nothing: any but `but`, the session carried. A hypha's sessions
	 * share the tree it cut on a room and its temporary folder, and no
	 * record of the work broker's says which of them holds either.
	 */
	readonly seated: (hypha: string, but: string) => string | undefined;
	readonly say: (line: SettleLine) => void;
	/**
	 * The cloud room this machine is, if one: a tree is then judged
	 * with the room's git, which starts no program the tree's own
	 * settings name (room-git.ts), since a fenced command there may
	 * have written them since the session left.
	 */
	readonly room?: RoomTrees | undefined;
	/**
	 * How this machine sheds a carried hypha's temporary folder, and
	 * where it writes down what goes (settle-temp.ts); left out, none
	 * is looked at, and a room's tree, which goes only once written
	 * down, stays.
	 */
	readonly temp?: TempShed | undefined;
	/**
	 * Takes the folder the session began in, where a spawn made it for
	 * that session on a cloud room, and answers the line to say of it
	 * (quest-workflow's sessions/lane-ends.ts); left out, or answering
	 * nothing, it is not looked at. Asked only once every tree is
	 * settled, since a tree kept may lie in it.
	 */
	readonly lane?:
		| ((left: LaneLeft) => Promise<SettleLine | undefined>)
		| undefined;
	/**
	 * The one tree to settle, by its whole path here or as the done
	 * file names it; left out, every tree the carry left.
	 */
	readonly tree?: string | undefined;
	/**
	 * What the carry took, where its asker holds it by this machine's
	 * own word of that carry (left-by.ts): each tree is then judged
	 * against that word, and neither the done file nor a patch in
	 * `from`, where a fenced command writes, is read.
	 */
	readonly noted?: LeftBy | undefined;
	/**
	 * Whether the session arrived back here after the carry whose
	 * done file says the time `leftAt` took it away: what that carry
	 * left is then the session's again, whether or not a pi runs it.
	 */
	readonly cameBack?: ((leftAt: number) => boolean) | undefined;
}

/** A tree's path made whole under `home`, a closing slash aside. */
const wholeAt = (path: string, home: string): string =>
	underHome(path, home).replace(/\/+$/u, "");

/** The most trees a refusal names, so a carry of many makes no long line. */
const MOST_NAMED = 4;

/**
 * Why a checkout of its own stays, said where a session asked for it
 * by name and so reads its line alone.
 */
const OWN_CHECKOUT =
	"It is a checkout of its own, which a settle leaves to whoever made it; only a worktree, or a hypha's own tree on a cloud room, goes.";

/**
 * Those of `trees` that lie at `asked`, a whole path on this machine
 * or one within `home` as a done file names it, letter for letter but
 * for a closing slash: the path it names a tree at, or where it says
 * the tree stood. Nothing is folded, so a path that climbs with
 * `..`, or doubles a slash, names no tree; no link is followed and no
 * folder is looked at. What a carry left is what its done file names,
 * wherever a link leads now.
 */
export function leftAt<
	Tree extends { readonly path: string; readonly pathLeft?: unknown },
>(trees: readonly Tree[], home: string, asked: string): Tree[] {
	const at = wholeAt(asked, home);
	if (!isAbsolute(at)) return [];
	return trees.filter((tree) =>
		namesOf(tree).some((name) => wholeAt(name, home) === at),
	);
}

/** Why nothing is let go for `asked`, which `session`'s carry left no tree at. */
export function noTreeAt(
	session: string,
	asked: string,
	trees: readonly { readonly path: string }[],
): string {
	const named = trees.slice(0, MOST_NAMED).map((tree) => codesShown(tree.path));
	const more = trees.length - named.length;
	const left =
		trees.length === 0
			? "it left none here"
			: `name one of those it left: ${named.join(", ")}${more > 0 ? ` and ${more} more` : ""}`;
	return `This machine's record of session ${session}'s carry names no tree at ${codesShown(asked)}, so none is let go; ${left}.`;
}

/** What may stand in a tree on this machine, for {@link holderIn}. */
export interface Holders {
	/** How many live sessions the work broker's record says hold `folder`. */
	readonly brokerHolds: (folder: string) => Promise<number>;
	/** Each running process's working folder, links followed. */
	readonly cwds: () => Promise<readonly ProcessCwd[]>;
	/** The process asking, whose own folder never holds a tree. */
	readonly self: number;
}

/** A running process and the folder it works in. */
export interface ProcessCwd {
	readonly pid: number;
	readonly cwd: string;
}

/** What one tree's judgement found. */
type Judged =
	| { readonly kind: "gone" }
	| { readonly kind: "stays"; readonly why?: string }
	| {
			readonly kind: "whole";
			readonly folder: string;
			readonly gitDir: string;
			/** The folder of a room's tree, which goes by no git (settle-room-tree.ts). */
			readonly top?: string;
	  }
	/** A room's tree gone from `folder` but for what a removal cut short left in `top`. */
	| { readonly kind: "left"; readonly folder: string; readonly top: string }
	| { readonly kind: "kept"; readonly why: string };

/**
 * Lets go of each worktree the session's done file names, or of none
 * when any holds work the carry lacks; answers whether it settled.
 */
export async function settle(settling: Settling): Promise<boolean> {
	return (await settleTo(settling)) === "settled";
}

/**
 * How a settle ended: settled, with something kept or nothing to
 * settle, or asked of a tree the carry left none at.
 */
export type SettleEnd = "settled" | "kept" | "unnamed";

/**
 * Why a tree named alone stays for a tree of the same carry inside
 * its folder: that one holds work the carry lacks, and would go with
 * the folder. A settle of the whole carry judges every tree, so asks
 * none of this.
 */
async function keptWithin(
	settling: Judging,
	named: HandedTree,
	trees: readonly HandedTree[],
	carried: Carried,
): Promise<string | undefined> {
	const top = `${wholeAt(named.path, settling.home)}/`;
	for (const tree of trees) {
		if (!wholeAt(tree.path, settling.home).startsWith(top)) continue;
		const one = await judge(settling, tree, carried);
		if (one.kind !== "kept") continue;
		return `A tree of the same carry lies inside it, ${codesShown(tree.path)}, and is kept (${one.why}), so this one stays with it.`;
	}
	return undefined;
}

/** One named tree's judgement, as a session that asked for it alone reads it. */
async function judgedAlone(
	settling: Judging,
	tree: HandedTree,
	trees: readonly HandedTree[],
	carried: Carried,
): Promise<Judged> {
	const one = await judge(settling, tree, carried);
	if (one.kind === "kept" || one.kind === "gone") return one;
	if (one.kind === "stays") {
		return one.why === undefined ? { kind: "stays", why: OWN_CHECKOUT } : one;
	}
	const inner = await keptWithin(settling, tree, trees, carried);
	return inner === undefined ? one : { kind: "kept", why: inner };
}

/** What a settle judges by, of what it is handed. */
type Judging = Pick<
	Settling,
	| "exec"
	| "from"
	| "session"
	| "home"
	| "holderOf"
	| "seated"
	| "room"
	| "noted"
>;

/**
 * What a carry left, as its done file says it or, for an asker that
 * holds this machine's own word of the carry, as that word does.
 */
type Left = Pick<Handover, "quest" | "trees"> & {
	readonly cwd?: string;
	readonly at?: unknown;
};

/**
 * The trees a settle is to judge, each where it stands here, one
 * named at a place of its own where it stood, beside every tree its
 * carry left and what the carry was of; or why none is judged, and
 * how the settle then ends.
 */
function leftBy(
	settling: Judging & Pick<Settling, "runsHere" | "tree" | "cameBack">,
):
	| { trees: HandedTree[]; all: HandedTree[]; carried: Carried; done: Left }
	| { why: string; end: SettleEnd } {
	const { from, session, home, tree: asked, noted } = settling;
	const done: Left | undefined =
		noted === undefined
			? readHandover(doneFileOf(from, session))
			: { quest: noted.quest, trees: noted.trees.map(({ tree }) => tree) };
	if (done === undefined) {
		const why = `No done file in ${from} names session ${session}, so nothing here was carried to let go.`;
		return { why, end: "kept" };
	}
	if (settling.runsHere) {
		const why = `Session ${session} runs on this machine again, so its place here is still in use.`;
		return { why, end: "kept" };
	}
	if (settling.cameBack?.(Date.parse(String(done.at)))) {
		const why = `This machine has had session ${session} arrive back since the carry asked of left it, so what that carry left here is the session's again and nothing is let go; ask again once the session has next left this machine.`;
		return { why, end: "kept" };
	}
	const left = (tree: HandedTree) => asLeft(tree, home);
	const all = done.trees.map(left);
	const trees =
		asked === undefined ? all : leftAt(done.trees, home, asked).map(left);
	if (asked !== undefined && trees.length === 0) {
		return { why: noTreeAt(session, asked, all), end: "unnamed" };
	}
	const carried: Carried = { hypha: hyphaOf(from), named: done.quest };
	return { trees, all, carried, done };
}

/**
 * Whether a settle of the one tree `settling.tree` names would let
 * it go now as a worktree, and why not where it wouldn't and a
 * reason can be said. It judges as {@link settleTo} does and lets
 * nothing go, so what asks before it settles reads the one judgement
 * (left-placed.ts).
 */
export async function wouldGo(
	settling: Judging & Pick<Settling, "runsHere"> & { readonly tree: string },
): Promise<{ readonly goes: boolean; readonly why?: string }> {
	const left = leftBy(settling);
	if ("why" in left) return { goes: false, why: left.why };
	for (const tree of left.trees) {
		const one = await judgedAlone(settling, tree, left.all, left.carried);
		if (one.kind === "whole" && one.top === undefined) continue;
		return "why" in one && one.why !== undefined
			? { goes: false, why: one.why }
			: { goes: false };
	}
	return { goes: true };
}

/** Settles as {@link settle} does, and answers how it ended. */
export async function settleTo(settling: Settling): Promise<SettleEnd> {
	const { exec, from, session, say } = settling;
	const left = leftBy(settling);
	if ("why" in left) {
		say({ kind: "failed", why: left.why });
		return left.end;
	}
	const { trees, all, carried, done } = left;
	const { tree: asked } = settling;
	const judged: [HandedTree, Judged][] = [];
	for (const tree of trees) {
		const one =
			asked === undefined
				? await judge(settling, tree, carried)
				: await judgedAlone(settling, tree, all, carried);
		judged.push([tree, one]);
	}
	const shed = async (kept?: string): Promise<void> => {
		// One tree asked of leaves the hypha's temporary folder to a
		// settle of the whole carry, which alone says whether a tree stays.
		if (settling.temp === undefined || asked !== undefined) return;
		const { home, holderOf, seated } = settling;
		const at = { ...settling.temp, from, session, home, holderOf, seated };
		await shedTemp({ ...at, say }, kept);
	};
	const keeps = judged.find(([, one]) => one.kind === "kept")?.[0].path;
	const held = judged.filter(([, one]) => one.kind === "kept").length;
	if (held > 0) {
		for (const [tree, one] of judged) {
			say(
				one.kind === "whole"
					? {
							kind: "tree",
							path: tree.path,
							did: "kept",
							why: "Another of its trees holds work the carry lacks, so none is let go.",
						}
					: treeLine(tree, one.kind === "left" ? { kind: "gone" } : one),
			);
		}
		await shed(keeps);
		say({
			kind: "failed",
			why: `${held} of session ${session}'s trees hold work the carry lacks; carry it again or record it, then settle.`,
		});
		return "kept";
	}
	let let_ = 0;
	let stuck: string | undefined;
	let byGit = true;
	for (const [tree, one] of judged) {
		if (one.kind !== "whole" && one.kind !== "left") {
			say(treeLine(tree, one));
			continue;
		}
		const kept =
			one.kind === "left" || one.top !== undefined
				? await letRoomGo(settling, tree, one, carried)
				: await letGo(exec, one);
		if (kept === undefined) {
			// One whose removal an earlier settle began is let go by this one.
			settling.forget(one.folder);
			let_++;
			say({ kind: "tree", path: tree.path, did: "let go" });
		} else {
			stuck ??= tree.path;
			byGit &&= one.kind === "whole" && one.top === undefined;
			say({
				kind: "tree",
				path: tree.path,
				did: "kept",
				why: kept,
			});
		}
	}
	await shed(stuck);
	if (stuck !== undefined) {
		say({
			kind: "failed",
			why: byGit
				? `git kept some of session ${session}'s trees; settle again once it says why no longer holds.`
				: `Some of session ${session}'s trees wouldn't go whole; run \`pi-carry settle\` again once what their lines say no longer holds.`,
		});
		return "kept";
	}
	// One tree asked of leaves the folder the session began in, as it
	// leaves the temporary folder, to a settle of the whole carry.
	const lane =
		asked === undefined && done.cwd !== undefined
			? await settling.lane?.({
					folder: underHome(done.cwd, settling.home),
					session,
					quest: done.quest,
				})
			: undefined;
	if (lane !== undefined) say(lane);
	say({ kind: "settled", session, let: let_ });
	return "settled";
}

/**
 * Lets a room's tree go, or what a removal cut short left of one;
 * answers why it stayed, or nothing once it is gone. A whole tree is
 * judged once more first, since the trees before it may have taken
 * minutes to go and its repository goes with it. Its going is written
 * in the machine's record before it begins, and what came of it
 * after: no line a settle says of a tree is kept anywhere else on
 * the machine it ran on.
 */
async function letRoomGo(
	settling: Settling,
	tree: HandedTree,
	one: Extract<Judged, { kind: "whole" | "left" }>,
	carried: Carried,
): Promise<string | undefined> {
	const top = one.top ?? "";
	const now = settling.temp?.now ?? Date.now;
	const wrote = (did: string, why?: string): boolean => {
		const { temp, session } = settling;
		const entry = { hypha: carried.hypha, session, path: one.folder, did };
		return (
			temp !== undefined &&
			recorded(temp.state, now(), why === undefined ? entry : { ...entry, why })
		);
	};
	if (one.kind === "whole") {
		const again = await judge(settling, tree, carried);
		if (again.kind !== "whole" || again.top !== top) {
			return "why" in again && again.why !== undefined
				? again.why
				: "It is no longer as it was when this settle judged it, so a settle after this one judges it anew.";
		}
	}
	if (!wrote("going")) {
		return "It couldn't be written down in this machine's record before it goes, so it stays.";
	}
	const kept = one.kind === "whole" ? letRoomTreeGo(top) : takeLeft(top);
	wrote(kept === undefined ? "let go" : "kept", kept);
	return kept;
}

/** Lets one whole worktree go; answers why it stayed, or nothing once it is gone. */
async function letGo(
	exec: Exec,
	one: Extract<Judged, { kind: "whole" }>,
): Promise<string | undefined> {
	const removed = await exec("git", [
		`--git-dir=${one.gitDir}`,
		"worktree",
		"remove",
		"--force",
		one.folder,
	]);
	return removed.code === 0
		? undefined
		: `git wouldn't let it go: ${removed.stderr.trim()}`;
}

function treeLine(
	tree: HandedTree,
	one: Exclude<Judged, { kind: "whole" | "left" }>,
): SettleLine {
	if (one.kind === "gone")
		return { kind: "tree", path: tree.path, did: "gone" };
	return one.why === undefined
		? { kind: "tree", path: tree.path, did: "stays" }
		: { kind: "tree", path: tree.path, did: one.kind, why: one.why };
}

/** What a settle's carry was of, for judging a checkout of its own. */
interface Carried {
	/** The hypha its handover folder lies in the scratch of. */
	readonly hypha: string;
	/** The hypha its done file names, which a fenced command may have written. */
	readonly named: string;
}

/** Whether a carried tree holds only what went, and so may go. */
async function judge(
	settling: Judging,
	tree: HandedTree,
	carried: Carried,
): Promise<Judged> {
	const { from, home } = settling;
	const exec = ownSettingsAsideOnRoom(settling.exec, settling.room);
	const folder = underHome(tree.path, home);
	if (!existsSync(folder)) {
		const top = leftOf(folder, carried.hypha, settling.room);
		return top === undefined ? { kind: "gone" } : { kind: "left", folder, top };
	}
	const ask = async (...args: string[]) => {
		const said = await exec("git", ["-C", folder, ...args]);
		return said.code === 0 ? said.stdout.trim() : undefined;
	};
	const gitDir = await ask("rev-parse", "--path-format=absolute", "--git-dir");
	const common = await ask(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (gitDir === undefined || common === undefined) {
		return { kind: "kept", why: "git couldn't say what it is." };
	}
	const own =
		gitDir === common ? ownCheckout(folder, carried, settling.room) : undefined;
	if (own !== undefined) {
		if (!("top" in own)) return { kind: "stays", ...own };
		// As before this let one go, a tree that stays for these holds
		// no other tree back.
		const why =
			settling.seated(carried.hypha, settling.session) ??
			(await worktreesBeside(ask));
		if (why !== undefined) return { kind: "stays", why };
	}
	const shared = sharedStill(tree, folder, home, () =>
		settling.seated(carried.hypha, settling.session),
	);
	if (shared !== undefined) return { kind: "stays", why: shared };
	// Before any git reads its files: its changes are taken anew below,
	// by an add that reads whichever folder its settings name.
	const top = await ask("rev-parse", "--show-toplevel");
	if (top === undefined) {
		return { kind: "kept", why: "git couldn't say where its top lies." };
	}
	const elsewhere = await whyTopElsewhere(exec, folder, top);
	if (elsewhere !== undefined) return { kind: "kept", why: elsewhere };
	const holder = await settling.holderOf(folder);
	if (holder !== undefined) return { kind: "kept", why: holder };
	const branch = await ask("symbolic-ref", "--short", "-q", "HEAD");
	if (branch !== tree.branch) {
		return {
			kind: "kept",
			why: `It is on ${branch ?? "no branch"} now, not ${tree.branch} as carried.`,
		};
	}
	if ((await ask("rev-parse", "HEAD")) !== tree.head) {
		return {
			kind: "kept",
			why: `It has commits since the carry, which stood at ${tree.head.slice(0, 12)}.`,
		};
	}
	const unseen = await passedOver(exec, folder);
	if (unseen !== undefined) return { kind: "kept", why: unseen };
	const changes = await sameChanges(exec, folder, tree, from, settling.noted);
	if (changes !== true) return { kind: "kept", why: changes };
	if (own === undefined) return { kind: "whole", folder, gitDir: common };
	// As the checks before the worktree's: one that holds more stays, as
	// it did before this let one go, and holds no other tree back.
	const more =
		(await heldUnderOtherNames(ask, tree.head)) ?? repositoryIn(folder);
	return more === undefined
		? { kind: "whole", folder, gitDir: common, top: own.top }
		: { kind: "stays", why: more };
}

/**
 * The patch that went with `tree`, or nothing where none did: its
 * bytes as they lie in `from`, or, where the carry is held by the
 * machine's own word `noted`, their SHA-256 as that word says it,
 * which no sum equals where it says none.
 */
function wentWith(
	tree: HandedTree,
	from: string,
	noted: LeftBy | undefined,
): Buffer | string | undefined {
	const { patch } = tree;
	if (patch === undefined) return undefined;
	if (noted === undefined) return readFileSync(join(from, patch));
	return noted.trees.find((one) => one.tree.patch === patch)?.changes ?? "";
}

/**
 * Whether the tree's uncommitted changes are the patch that went, byte
 * for byte, or none when none went; else why not.
 */
async function sameChanges(
	exec: Exec,
	folder: string,
	tree: HandedTree,
	from: string,
	noted: LeftBy | undefined,
): Promise<true | string> {
	const scratch = mkdtempSync(join(tmpdir(), "pi-carry-settle-"));
	try {
		const now = await patchChanges(exec, folder, scratch, "now");
		if (now.kind === "refused") return now.reason;
		const went = wentWith(tree, from, noted);
		const here =
			now.kind === "patched"
				? readFileSync(join(scratch, now.patch))
				: undefined;
		const same =
			went === undefined || here === undefined
				? went === here
				: typeof went === "string"
					? went === createHash("sha256").update(here).digest("hex")
					: went.equals(here);
		return same
			? true
			: "Its uncommitted changes differ from the ones carried.";
	} finally {
		tidyTree(scratch);
	}
}

/**
 * Why something live here stands in `folder`, or nothing: a session the
 * work broker's record says holds it, or any process working inside it,
 * which letting it go would pull the folder out from under.
 */
export async function holderIn(
	folder: string,
	holders: Holders,
): Promise<string | undefined> {
	const held = await holders.brokerHolds(folder);
	if (held > 0) {
		return `The work broker's record says ${count(held, "live session")} ${verb(held, "holds", "hold")} it.`;
	}
	const root = canonical(folder);
	const inside = (await holders.cwds()).find(
		({ pid, cwd }) =>
			pid !== holders.self && (cwd === root || cwd.startsWith(root + sep)),
	);
	return inside === undefined
		? undefined
		: `Process ${inside.pid} works inside it, so letting it go would pull its folder out from under it.`;
}

/**
 * Each running process's working folder: read from /proc where there is
 * one, else from `lsof`, as a Mac has it. One that can't be read, gone
 * or another user's, is left out.
 */
export async function processCwds(
	exec: Exec,
	proc = "/proc",
): Promise<ProcessCwd[]> {
	if (existsSync(proc)) {
		return readdirSync(proc).flatMap((name) => {
			if (!/^\d+$/.test(name)) return [];
			try {
				return [
					{ pid: Number(name), cwd: readlinkSync(join(proc, name, "cwd")) },
				];
			} catch {
				// Gone since the listing, or not ours to read: it can't be
				// standing in one of our trees as far as we can know.
				return [];
			}
		});
	}
	const said = await exec("lsof", ["-n", "-d", "cwd", "-Fn"]);
	return lsofCwds(said.stdout);
}

/** The working folders in `lsof -d cwd -Fn`'s output: a `p` line, then its `n`. */
export function lsofCwds(said: string): ProcessCwd[] {
	const found: ProcessCwd[] = [];
	let pid: number | undefined;
	for (const line of said.split("\n")) {
		if (line.startsWith("p")) pid = Number(line.slice(1));
		else if (line.startsWith("n") && pid !== undefined) {
			found.push({ pid, cwd: line.slice(1) });
		}
	}
	return found;
}

/** A path as the disk names it, links followed, where it can be. */
function canonical(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Not there: compared as written.
		return path;
	}
}
