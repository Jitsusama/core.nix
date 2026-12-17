/**
 * The tree an arrival clones from a twin beside it
 * ([`arrive-tree.ts`](arrive-tree.ts)), and how the twin's objects come
 * into it: linked where git can link them, and otherwise sent as one
 * pack of what the tree is to hold.
 *
 * A local clone links each file of the twin's objects, which takes a
 * moment and no room. It can't where the twin lies on another volume,
 * under another mount of the same disk, or holds another account's
 * files where the kernel guards links; left to itself git then copies
 * each file instead, every pack the twin holds, one for one. Thirty
 * trees made that way beside one checkout, under another mount of its
 * disk, held 800 packs or more each and 54,935 MB together (17 December
 * 2026). So the clone is told to link (`--local`), which fails rather
 * than copies, and git itself says whether it can: no reading of the
 * two folders' devices would, since two mounts of one disk share a
 * device and still refuse a link between them.
 *
 * Where it can't by the name the arrival knows its folder by, the
 * folder may have another: a disk mounted twice gives it one under each
 * mount ([`other-paths.ts`](other-paths.ts)), and under the twin's the
 * two link after all. So the clone is asked again by each such name,
 * found in the machine's mount table and taken only where it is the
 * same folder. On a worker whose home is a second mount of its disk
 * that linked 19 packs of 278 MB in 0.02 seconds, inside a session's
 * fence as outside one (17 December 2026).
 *
 * Where no name links, the tree takes what it is to name over git's own pack
 * road: the twin's view of origin, or for a twin with none its own
 * branches, as [`origin-view.ts`](origin-view.ts) lends them, with the
 * tags on what those reach, fetched into an empty repository. That
 * writes one pack of what those reach and nothing else: the twin's own
 * branches, which the tree names nowhere, and what the twin no longer
 * reaches stay behind. The whole view is taken, not only the branches
 * the carried one stands on, since a carry onward counts what the tree
 * views of origin as on origin and bundles the rest. What was fetched
 * is the view as the twin held it at that moment, with its objects, so
 * the twin isn't read for it again after: a twin that fetched its
 * origin meanwhile would name commits the tree lacks.
 *
 * The pack costs time where the copy cost room: over a twin of 824
 * packs and 2,455 MB it came to one pack of 436 MB in 49 seconds, on
 * 196 seconds of processor, where the copy took under two (17 December
 * 2026), so it is held to the time its tree has.
 *
 * Not a clone told `--no-local`: that sends the twin's own branches
 * and leaves its view of origin behind, where a checkout's trunk stands
 * behind its view of origin's by all it fetched since. Not a copy folded
 * into one pack after, which writes the twin's every pack first and
 * keeps what nothing reaches: 464 MB in two packs over that twin, in 39
 * seconds. And not the twin's objects borrowed, for the reason
 * {@link twinCloned} gives. The twin is only read either way.
 */

import { readdirSync, statSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
import {
	gitIn,
	type Held,
	holdToOrigin,
	saidOf,
	takeView,
	type ViewGit,
} from "./origin-view.ts";
import { otherPathsOf } from "./other-paths.ts";

/** A twin's view of origin's branches, and where the tree keeps them. */
const VIEW = "refs/remotes/origin/";

/**
 * How a clone from a twin went, or that the time its tree had was
 * spent before its objects could be asked for as a pack.
 */
type FromTwin =
	| { readonly kind: "cloned"; readonly unsure?: string }
	| { readonly kind: "refused"; readonly why: string }
	| "spent";

/**
 * The tree cloned from its twin here at `cloning`, never writing to it, then pointed
 * at its own origin, so the commits it needs come from there one branch
 * at a time. `beside` is what a fence has its clone told besides.
 *
 * Not a clone of the origin with the twin as a reference: that still
 * asks the origin for every branch, and one host refused such a clone on
 * 23 November, as asking for 519,886 objects at once past its bound of
 * 200,000. A clone from the twin asks the network for nothing.
 *
 * A local clone, which hardlinks the twin's objects, or takes one pack
 * of them where git can't link,
 * not `--shared`: a shared clone keeps needing the twin's objects, and
 * a gc in the twin after it deletes a branch leaves it broken. And its
 * branches are the twin's view of origin, not the twin's own branches,
 * which a clone would name as origin's: carrying it on would then leave
 * out commits only the twin holds, as though a remote had them.
 */
export async function twinCloned(
	exec: Exec,
	twin: string,
	origin: string,
	cloning: string,
	left: () => number,
	beside: readonly string[],
): Promise<FromTwin> {
	const took = await twinInto(exec, twin, cloning, left, beside);
	if (took === "spent") return took;
	if (typeof took === "object") {
		const why = `git couldn't clone ${twin}: ${took.said}`;
		return { kind: "refused", why };
	}
	const view = took === "packed" ? undefined : twin;
	const held = await asOrigin(gitIn(exec, cloning), view, origin);
	if (held.why === undefined) {
		return held.unsure === undefined
			? { kind: "cloned" }
			: { kind: "cloned", unsure: held.unsure };
	}
	return { kind: "refused", why: held.why };
}

/**
 * A tree cloned from `twin` made to hold only what `origin` holds: its
 * origin branches the twin's view of origin, held to origin's own list,
 * no branch of its own, and `origin` its remote. A twin with no view of
 * origin, such as a bare clone, lends its own branches as the view, since
 * origin's list then keeps only those that match. A tree that took the
 * view as a pack names no `twin`, which isn't read again. Answers why
 * not, or why it claims less of origin than origin holds, or nothing.
 */
async function asOrigin(
	git: ViewGit,
	twin: string | undefined,
	origin: string,
): Promise<Held> {
	// The one branch a clone makes, the twin's own, goes; checking out
	// the carried branch later makes it again from the carried head.
	const own = await git.said("symbolic-ref", "-q", "HEAD");
	if (
		own !== undefined &&
		(await git.said("rev-parse", "-q", "--verify", own))
	) {
		const dropped = await git.run("update-ref", "-d", own);
		if (dropped.code !== 0) {
			return {
				why: `git couldn't drop the twin's branch: ${dropped.stderr.trim()}`,
			};
		}
	}
	// The clone's pointer to the twin's own branch, which goes with it.
	await git.run("symbolic-ref", "-q", "-d", "refs/remotes/origin/HEAD");
	const why = twin === undefined ? undefined : await takeView(git, twin);
	if (why !== undefined) return { why };
	const pointed = await git.run("remote", "set-url", "origin", origin);
	if (pointed.code !== 0) {
		return {
			why: `git couldn't point it at ${origin}: ${pointed.stderr.trim()}`,
		};
	}
	return holdToOrigin(git);
}

/**
 * Why a twin's objects didn't come: git's words, or that the time the
 * tree had was spent before they could be asked for as a pack.
 */
type Untaken = { readonly said: string } | "spent";

/**
 * The twin cloned into the empty folder `cloning`: its objects linked,
 * or where git can't link them, what its view of origin reaches
 * fetched as one pack, within the seconds `left` says the tree has.
 * Answers which it was, or why it stands as neither.
 */
async function twinInto(
	exec: Exec,
	twin: string,
	cloning: string,
	left: () => number,
	beside: readonly string[],
): Promise<"linked" | "packed" | Untaken> {
	const linked = await exec("git", linking(twin, cloning, beside));
	if (linked.code === 0) return "linked";
	if (
		standsEmpty(cloning) &&
		(await linkedByOther(exec, twin, cloning, beside))
	)
		return "linked";
	// git takes out what a clone that failed made, down to the folder it
	// was given. One that left something there was stopped part way, and
	// is not written over.
	if (!standsEmpty(cloning)) return { said: saidOf(linked) };
	const seconds = left();
	if (seconds <= 0) return "spent";
	const unsent = await twinPacked(exec, twin, cloning, seconds, beside);
	if (unsent === undefined) return "packed";
	// Both, since a clone may fail for more than a link it can't make.
	const said = `${saidOf(linked)}; and a pack of it didn't come: ${unsent}`;
	return { said };
}

/** git's words for a clone of `twin` at `into` that links its objects or fails. */
const linking = (twin: string, into: string, beside: readonly string[]) => [
	"clone",
	"-q",
	"--local",
	"--no-checkout",
	...beside,
	"--",
	twin,
	into,
];

/** The most other names of its folder a clone is asked by. */
const OTHERS = 3;

/**
 * Whether the twin was cloned into the empty folder `cloning` by
 * another name its disk gives that folder, git linking by it what it
 * couldn't by the name given. The mount table is read through `exec`,
 * so inside a fence it is the fence's own; and a name is taken only
 * where it is this very folder, never one a later mount lies over.
 */
async function linkedByOther(
	exec: Exec,
	twin: string,
	cloning: string,
	beside: readonly string[],
): Promise<boolean> {
	const table = await exec("cat", ["/proc/self/mountinfo"]).catch(
		() => undefined,
	);
	if (table === undefined || table.code !== 0) return false;
	const others = otherPathsOf(cloning, table.stdout).filter((other) =>
		sameFolder(other, cloning),
	);
	for (const other of others.slice(0, OTHERS)) {
		const linked = await exec("git", linking(twin, other, beside));
		// Left as it found it, a clone that failed asks the next name.
		if (!standsEmpty(cloning)) return linked.code === 0;
	}
	return false;
}

/** Whether `other` is the folder `folder`, under another name. */
function sameFolder(other: string, folder: string): boolean {
	try {
		const [one, same] = [statSync(other), statSync(folder)];
		return one.isDirectory() && one.dev === same.dev && one.ino === same.ino;
	} catch {
		// No such name here, so not the folder.
		return false;
	}
}

/** Whether `folder` is there with nothing in it. */
function standsEmpty(folder: string): boolean {
	try {
		return readdirSync(folder).length === 0;
	} catch {
		// Gone or unreadable, so not the empty folder a clone was given.
		return false;
	}
}

/**
 * The empty folder `cloning` made a repository whose origin is the
 * twin, as a clone of it leaves one, holding what the twin's view of
 * origin reaches and the tags on that, fetched as one pack within
 * `seconds`. Answers why not, in git's words, or nothing.
 */
async function twinPacked(
	exec: Exec,
	twin: string,
	cloning: string,
	seconds: number,
	beside: readonly string[],
): Promise<string | undefined> {
	const git = gitIn(exec, cloning);
	const inTwin = async (...args: string[]) =>
		(await git.said(`--git-dir=${twin}`, ...args)) ?? "";
	const hashed = await inTwin("rev-parse", "--show-object-format");
	const begun = await exec("git", [
		"init",
		"-q",
		...beside,
		...(hashed === "" ? [] : [`--object-format=${hashed}`]),
		"--",
		cloning,
	]);
	if (begun.code !== 0) return saidOf(begun);
	const named = await git.run("remote", "add", "--", "origin", twin);
	if (named.code !== 0) return saidOf(named);
	const viewed = await inTwin(
		"for-each-ref",
		"--count=2",
		"--format=%(refname)",
		VIEW,
	);
	const views = viewed
		.split("\n")
		.some((ref) => ref.startsWith(VIEW) && ref !== `${VIEW}HEAD`);
	const sent = await git.within(seconds).run(
		// Kept as a pack however few its objects, never unpacked one by one.
		"-c",
		"fetch.unpackLimit=1",
		"fetch",
		"-q",
		"--no-write-fetch-head",
		"--no-auto-gc",
		"--",
		twin,
		`+${views ? VIEW : "refs/heads/"}*:${VIEW}*`,
		// The twin's word of origin's trunk, which a fetch would write as
		// a branch; the tree takes origin's own word of it later.
		`^${VIEW}HEAD`,
	);
	return sent.code === 0 ? undefined : saidOf(sent);
}
