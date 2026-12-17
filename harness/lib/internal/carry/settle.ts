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
 * settle.
 */

import {
	existsSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	realpathSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { count, verb } from "../../ui/count.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { passedOver, patchChanges } from "./changes.ts";
import {
	doneFileOf,
	type HandedTree,
	readHandover,
	underHome,
} from "./handover.ts";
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

/** One line settling says, as `pi-carry settle` prints it. */
export type SettleLine =
	| {
			readonly kind: "tree";
			/** Within home, as the done file names it. */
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
	const { exec, from, session, say } = settling;
	const done = readHandover(doneFileOf(from, session));
	if (done === undefined) {
		say({
			kind: "failed",
			why: `No done file in ${from} names session ${session}, so nothing here was carried to let go.`,
		});
		return false;
	}
	if (settling.runsHere) {
		say({
			kind: "failed",
			why: `Session ${session} runs on this machine again, so its place here is still in use.`,
		});
		return false;
	}
	const carried: Carried = { hypha: hyphaOf(from), named: done.quest };
	const judged: [HandedTree, Judged][] = [];
	for (const tree of done.trees) {
		judged.push([tree, await judge(settling, tree, carried)]);
	}
	const shed = async (kept?: string): Promise<void> => {
		if (settling.temp === undefined) return;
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
		return false;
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
		return false;
	}
	const lane = await settling.lane?.({
		folder: underHome(done.cwd, settling.home),
		session,
		quest: done.quest,
	});
	if (lane !== undefined) say(lane);
	say({ kind: "settled", session, let: let_ });
	return true;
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
	settling: Settling,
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
	const changes = await sameChanges(exec, folder, tree, from);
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
 * Whether the tree's uncommitted changes are the patch that went, byte
 * for byte, or none when none went; else why not.
 */
async function sameChanges(
	exec: Exec,
	folder: string,
	tree: HandedTree,
	from: string,
): Promise<true | string> {
	const scratch = mkdtempSync(join(tmpdir(), "pi-carry-settle-"));
	try {
		const now = await patchChanges(exec, folder, scratch, "now");
		if (now.kind === "refused") return now.reason;
		const went =
			tree.patch === undefined
				? undefined
				: readFileSync(join(from, tree.patch));
		const here =
			now.kind === "patched"
				? readFileSync(join(scratch, now.patch))
				: undefined;
		const same =
			went === undefined || here === undefined
				? went === here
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
