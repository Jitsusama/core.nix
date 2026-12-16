/**
 * The trees arrivals put aside on a room, listed as kept work: how
 * each is dated and named, what keeps one a run more, and what its
 * taking removes.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { earlierTreesKept } from "../../../../lib/internal/carry/earlier-kept.ts";
import { NOT_HELD } from "../../../../lib/internal/carry/held-folder.ts";
import { removeTree } from "../../../../lib/internal/files/remove-tree.ts";

const DAY = 24 * 60 * 60 * 1000;
const MOVED = Date.parse("2026-11-10T08:00:00Z");

let top = "";
let aside = "";

beforeEach(() => {
	// Its real place, since a held folder is one with no link on the
	// way to it, and a machine's temporary folder may lie through one.
	top = realpathSync(mkdtempSync(join(tmpdir(), "earlier-kept-")));
	aside = join(top, ".returned");
	mkdirSync(aside);
});

afterEach(() => {
	removeTree(top);
});

/** A tree put aside at `at` from the place `place`, its git last moved `movedAt`. */
function putAside(place: string, at = MOVED, movedAt = at - DAY): string {
	const tree = join(aside, `${place}.earlier-${at}`);
	mkdirSync(join(tree, ".git"), { recursive: true });
	writeFileSync(join(tree, ".git", "HEAD"), "ref: refs/heads/topic\n");
	writeFileSync(join(tree, "kept.txt"), "what it was left with\n");
	utimesSync(join(tree, ".git", "HEAD"), new Date(movedAt), new Date(movedAt));
	return tree;
}

it("lists each tree put aside by its path and the moment its name carries", () => {
	const plain = putAside("skiff");
	const deep = putAside("lane-a+trees+tern", MOVED + DAY);

	expect(
		earlierTreesKept({ aside }).map(({ kind, name, madeAt }) => ({
			kind,
			name,
			madeAt,
		})),
	).toEqual([
		{ kind: "tree", name: deep, madeAt: MOVED + DAY },
		{ kind: "tree", name: plain, madeAt: MOVED },
	]);
});

it("knows the place it was put aside from, whole, and no other tree of the same last name", () => {
	putAside("app+src");
	putAside("with+plus");
	const trees = "/room/trees";

	const [app, plus] = earlierTreesKept({ aside, trees });

	expect(
		[
			"/room/trees/app/src",
			"/room/trees/lib/src",
			"/room/trees/src",
			"/elsewhere/app/src",
		].map((tree) => app?.keptFrom?.(tree)),
	).toEqual([true, false, false, false]);
	// A plus in a tree's own name is written as a folder's parting is,
	// so either reads as its place: it is kept for both, never for neither.
	expect(
		["/room/trees/with+plus", "/room/trees/with/plus"].map((tree) =>
			plus?.keptFrom?.(tree),
		),
	).toEqual([true, true]);
	expect(
		earlierTreesKept({ aside })[0]?.keptFrom,
		"no place is read where the room's trees aren't given",
	).toBeUndefined();
});

it("knows its place where a hypha lists the tree through a link, or the room's trees are given through one", () => {
	putAside("lane+skiff");
	const trees = join(top, "trees");
	mkdirSync(join(trees, "lane", "skiff"), { recursive: true });
	mkdirSync(join(trees, "lane", "tern"));
	const linked = join(top, "linked");
	symlinkSync(trees, linked);
	const lane = join(top, "lane-linked");
	symlinkSync(join(trees, "lane"), lane);

	const [led] = earlierTreesKept({ aside, trees });
	const [through] = earlierTreesKept({ aside, trees: linked });

	expect(
		[
			join(linked, "lane", "skiff"),
			join(lane, "skiff"),
			join(trees, "lane", "skiff"),
			join(lane, "tern"),
			// One that stands nowhere is known as it is spelled.
			join(linked, "lane", "gone"),
		].map((tree) => led?.keptFrom?.(tree)),
	).toEqual([true, true, true, false, false]);
	expect(
		[join(trees, "lane", "skiff"), join(lane, "skiff")].map((tree) =>
			through?.keptFrom?.(tree),
		),
	).toEqual([true, true]);
});

it("stays a run where its git moved since it was listed, and where nothing can say what works in it", async () => {
	const tree = putAside("skiff");
	const [listed] = earlierTreesKept({
		aside,
		busyAmong: async () => new Set(),
	});
	const [unasked] = earlierTreesKept({ aside });
	expect(await listed?.staysFor?.(), "as listed").toBeUndefined();

	const later = new Date(MOVED + 3 * DAY);
	utimesSync(join(tree, ".git", "HEAD"), later, later);

	expect(await listed?.staysFor?.()).toBe("its git moved since it was listed");
	expect(await unasked?.staysFor?.()).toBe("its git moved since it was listed");
	expect(
		await earlierTreesKept({ aside })[0]?.staysFor?.(),
		"listed anew, with nothing to ask",
	).toBe("nothing was given to say whether a process works in it");
});

it("counts its days again from the last time its own git moved", () => {
	putAside("skiff", MOVED, MOVED + 5 * DAY);

	expect(earlierTreesKept({ aside })[0]?.madeAt).toBe(MOVED + 5 * DAY);
});

it("leaves out what is no tree put aside: another name, a file, a link", () => {
	mkdirSync(join(aside, "laid-by-hand"));
	writeFileSync(join(aside, `skiff.earlier-${MOVED}`), "a file named as one");
	const elsewhere = mkdtempSync(join(tmpdir(), "earlier-else-"));
	symlinkSync(elsewhere, join(aside, `tern.earlier-${MOVED}`));

	try {
		expect(earlierTreesKept({ aside })).toEqual([]);
	} finally {
		removeTree(elsewhere);
	}
});

it("lists none where the folder for trees put aside is a link, or isn't there", () => {
	putAside("skiff");
	const linked = join(top, "linked");
	symlinkSync(aside, linked);

	expect(earlierTreesKept({ aside: linked })).toEqual([]);
	expect(earlierTreesKept({ aside: join(top, "none") })).toEqual([]);
});

it("stays a run while a process works in it, and where the machine can't say", async () => {
	putAside("skiff");

	const busy = earlierTreesKept({
		aside,
		busyAmong: async (paths) => new Set(paths),
	})[0];
	const blind = earlierTreesKept({
		aside,
		busyAmong: async () => undefined,
	})[0];
	const free = earlierTreesKept({ aside, busyAmong: async () => new Set() })[0];

	expect(await busy?.staysFor?.()).toBe("a process works in it");
	expect(await blind?.staysFor?.()).toBe(
		"the machine can't say whether a process works in it",
	);
	expect(await free?.staysFor?.()).toBeUndefined();
});

it("removes the one tree it takes, whole, and no other", () => {
	const gone = putAside("skiff");
	const stays = putAside("tern");

	earlierTreesKept({ aside })
		.find((one) => one.name === gone)
		?.take();

	expect(existsSync(gone), `${gone} is gone`).toBe(false);
	expect(existsSync(join(stays, "kept.txt")), `${stays} stands`).toBe(true);
});

it("won't take through a folder that became a link since it was listed", () => {
	const tree = putAside("skiff");
	const [thing] = earlierTreesKept({ aside });
	const real = join(top, "real");
	renameSync(aside, real);
	symlinkSync(real, aside);

	expect(() => thing?.take()).toThrow(
		`the folder for trees put aside, ${aside}, ${NOT_HELD}`,
	);
	expect(
		existsSync(join(real, basename(tree), "kept.txt")),
		"what the link leads to stands",
	).toBe(true);
});
