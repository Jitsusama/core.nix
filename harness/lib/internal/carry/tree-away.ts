/**
 * One tree carried away: its bundle and its patch written, or why it
 * stays (carry-away.ts says what a carry does with all of them).
 *
 * It lies apart from the carry that calls it because a hand loads it
 * (tree-hand.ts): a carry leaving a cloud room starts a process for
 * each tree, twenty at once, and each compiles every file it loads
 * before it packs anything. In the carry's own file this packing
 * brought 356 of the package's files with it where it reaches 150
 * here, and a hand's start was most of what a twenty-tree session
 * took to leave (18 December 2026). So this file imports what
 * packing one tree needs and nothing a whole carry needs;
 * tests/package/shipping/a-hand-loads-little.test.ts holds it to
 * that.
 */

import type { Exec } from "../../core/exec/index.ts";
import { bundleTree } from "../../core/work/carry.ts";
import { branchesAlong } from "./branches-along.ts";
import { patchChanges } from "./changes.ts";
import { nameFor } from "./handed-name.ts";
import {
	type HandedTree,
	HELPER_ORIGIN,
	helperIn,
	withinHome,
} from "./handover.ts";
import {
	checkoutSaid,
	GIT_GAVE_UP,
	type Pins,
	refusedAsLastCopy,
	refusedAsUnfinished,
	refusedAsUnread,
} from "./last-copy.ts";
import { madeSince, type NeverAdded, neverAddedSaid } from "./never-added.ts";
import { whyTopElsewhere } from "./own-top.ts";
import { storeHolding } from "./room-store.ts";
import { sparseOf } from "./sparse.ts";
import { packedAway } from "./start-fenced.ts";
import type { StartPlaced } from "./start-placed.ts";
import { goneCheckoutOf, headOf, standing } from "./stays-here.ts";

/** What became of one tree. */
export type TreeCarried =
	| {
			readonly kind: "carried";
			readonly path: string;
			readonly tree: HandedTree;
			/** Of the checkout its session was started in: what its done file says of its files never added (never-added.ts). */
			readonly never?: NeverAdded;
	  }
	| { readonly kind: "skipped"; readonly path: string; readonly why: string }
	| { readonly kind: "refused"; readonly path: string; readonly why: string };

/**
 * One tree, carried into `into` or named with why not.
 *
 * A tree git reads as no tree is refused, since what it holds can't be
 * told; but one the work tool `pinned` as a snapshot stays here
 * instead. A snapshot is a worktree of the checkout it was cut from,
 * cut to be read at a commit: with that checkout gone git reads no
 * tree in it, so nothing of it could be carried by anyone, and refused
 * it kept a session, or every other tree of its quest, here (8
 * December: one such snapshot, six trees held back with it). That the
 * checkout is gone is read from the disk (`goneCheckoutOf`), since git
 * gives up the same way for a config it can't parse or a folder it
 * doesn't trust, where the snapshot may hold work; the why names the
 * checkout, since one renamed or not mounted reads the same. And git
 * must have run and given up: one that was stopped or never started
 * ends otherwise, and is refused whatever the tree, so a carry stopped
 * part-way never reads as whole. A snapshot git can read is carried or
 * refused as any tree, since one put on a branch may hold commits
 * nothing else has; and one its owner's earlier done file names work
 * of is refused, saying which and what ends it, since this carry would
 * take that done file out and its bundle with it.
 */
export async function carryTreeAway(
	exec: Exec,
	path: string,
	into: string,
	home: string,
	owner: string,
	pins: Pins | undefined,
	store: string | undefined,
	own?: StartPlaced,
): Promise<TreeCarried> {
	const ask = async (...args: string[]) => {
		const said = await exec("git", ["-C", path, ...args]);
		return said.code === 0 ? said.stdout.trim() : undefined;
	};
	const no = (why: string): TreeCarried => ({ kind: "refused", path, why });
	// One a fenced command can write the settings of: no git is started here.
	if (own?.fenced !== undefined) {
		return packedAway(own.fenced, path, into, nameFor(own.place, owner), home);
	}
	// A record outlives a tree removed by hand: 16 of 18 refused at once.
	// Only a path that isn't there is gone; one that can't be told is refused.
	const stood = standing(path);
	if (stood.kind === "gone") {
		return {
			kind: "skipped",
			path,
			why: "It is gone from this machine, so there is nothing of it to carry.",
		};
	}
	if (stood.kind === "unread") {
		return no(`It can't be read here: ${stood.why}`);
	}
	// git -C walks up, so a folder inside another tree would be read as
	// that tree; and a git that never started answers nothing at all.
	const asked = await exec("git", ["-C", path, "rev-parse", "--show-toplevel"]);
	// One that wasn't run on a room is said in its refusal's words,
	// whatever is said of it here (carry-away.ts's stageTrees).
	if (asked.code !== 0) {
		const gone =
			pins !== undefined && asked.code === GIT_GAVE_UP
				? goneCheckoutOf(path)
				: undefined;
		const worked = pins?.worked().includes(path) === true;
		if (gone === undefined) {
			if (pins === undefined || !worked) {
				return no("git couldn't read it as a tree.");
			}
			// One that was stopped or never started read nothing of it.
			return no(
				asked.code === GIT_GAVE_UP
					? refusedAsUnread(pins)
					: refusedAsUnfinished(pins, asked.code),
			);
		}
		if (pins !== undefined && worked) {
			return no(refusedAsLastCopy(pins, gone));
		}
		return {
			kind: "skipped",
			path,
			why: `The work tool pinned it as a snapshot and the checkout it was cut from, ${checkoutSaid(gone)}, is gone, so git reads no tree in it and there is nothing of it to carry: its folder stays here as it is, and one is cut again there when it is wanted.`,
		};
	}
	const top = asked.stdout.trim();
	const elsewhere = await whyTopElsewhere(exec, path, top);
	if (elsewhere !== undefined) {
		return no(
			pins?.worked().includes(path) === true
				? refusedAsUnread(pins, top)
				: elsewhere,
		);
	}
	const on = await headOf(exec, path);
	if (on.kind === "none") {
		return {
			kind: "skipped",
			path,
			why: "It is on no branch, so it isn't carried: a snapshot is cut again there when it is wanted, and anything changed in it stays here.",
		};
	}
	if (on.kind === "unread") {
		return no(`git couldn't read its branch: ${on.why}`);
	}
	const origin = await ask("config", "--get", "remote.origin.url");
	if (origin === undefined) {
		return no(
			"It has no origin, so the other machine has nowhere to clone it from.",
		);
	}
	// A key written with nothing after it answers well and says nothing,
	// and a done file naming a tree with no origin is taken by no machine.
	if (origin === "") {
		return no(
			"Its origin is written with no address, so the other machine has nowhere to clone it from.",
		);
	}
	if (helperIn({ origin }) !== undefined) return no(HELPER_ORIGIN);
	// Before anything is written, so a refused tree leaves nothing behind.
	const sparse = await sparseOf(ask);
	if (sparse !== undefined && "why" in sparse) return no(sparse.why);
	// Under the name its done file gives it, so a later carry of its
	// owner finds these files by that done file and takes them out.
	const name = nameFor(own?.place ?? path, owner);
	// A store of another repository holds nothing of this tree's.
	const holding = await storeHolding(exec, store, origin);
	const bundled = await bundleTree(exec, path, into, name, holding);
	if (bundled.kind === "refused") return no(bundled.reason);
	const head = bundled.kind === "bundled" ? bundled.carried.head : bundled.head;
	// Read as it lay: what was made or written again since stays, unread.
	const left = own?.inside ?? [];
	const since =
		own?.read === true ? await madeSince(exec, path, own.went ?? [], left) : [];
	if ("why" in since) return no(since.why);
	const out = [...left, ...since];
	const patched = await patchChanges(exec, path, into, name, out);
	if (patched.kind === "refused") return no(patched.reason);
	const never = own && neverAddedSaid(own.went, own.kept, since);
	const branch =
		bundled.kind === "bundled" ? bundled.carried.branch : bundled.branch;
	// Last, once nothing can refuse the tree, so none is written for one.
	const others = await branchesAlong(exec, path, into, name, branch);
	const tree: HandedTree = {
		path: withinHome(path, home),
		origin,
		branch,
		head,
		...(bundled.kind === "bundled" ? { bundle: bundled.carried.bundle } : {}),
		needs: bundled.kind === "bundled" ? bundled.carried.needs : bundled.needs,
		...(patched.kind === "patched" ? { patch: patched.patch } : {}),
		...(sparse === undefined ? {} : { sparse }),
		...(others === undefined ? {} : { others }),
	};
	return { kind: "carried", path, tree, ...(never ? { never } : {}) };
}
