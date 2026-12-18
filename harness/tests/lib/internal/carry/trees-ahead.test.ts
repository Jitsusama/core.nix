/**
 * A session's trees as its ahead file names them
 * (lib/internal/carry/trees-ahead.ts): the four things said of each,
 * what is left out because git could read it as a flag or a program,
 * and the bounds a fenced command's file is read within.
 */

import { describe, expect, it } from "vitest";
import {
	AHEAD_TREES_MOST,
	type AheadTree,
	asHanded,
	treesAheadIn,
	treesAheadSaid,
} from "../../../../lib/internal/carry/trees-ahead.ts";

/** A commit's name, forty of one digit. */
const commit = (digit: string) => digit.repeat(40);

/** A tree named ahead, on `topic-<name>`, standing on one commit of origin's main. */
function named(name: string, more: Partial<AheadTree> = {}): AheadTree {
	return {
		path: `~/work/trees/${name}`,
		origin: "https://example.com/app.git",
		branch: `topic-${name}`,
		needs: [{ commit: commit("a"), on: "origin/main" }],
		...more,
	};
}

describe("a session's trees named ahead of its carry", () => {
	it("say where each lies, its origin, its branch and the commits it stands on, and nothing else given", () => {
		const given = { ...named("a"), head: commit("b"), bundle: "a.bundle" };

		expect(treesAheadSaid([given])).toEqual([named("a")]);
	});

	it("stand, as a done file would say them, at the first commit they need", () => {
		const tree = named("a", {
			needs: [
				{ commit: commit("c"), on: "origin/main" },
				{ commit: commit("d") },
			],
		});

		expect(asHanded(tree)).toEqual({ ...tree, head: commit("c") });
	});

	it("leave out a tree that stands on no commit, on more than sixteen, or on what is no commit", () => {
		const many = Array.from({ length: 17 }, () => ({ commit: commit("a") }));
		const trees = [
			named("none", { needs: [] }),
			named("many", { needs: many }),
			named("short", { needs: [{ commit: "abc" }] }),
			named("kept"),
		];

		expect(treesAheadSaid(trees).map((tree) => tree.branch)).toEqual([
			"topic-kept",
		]);
	});

	it("leave out a tree git could read a flag in, or whose origin names a program to start", () => {
		const trees = [
			named("flag", { origin: "--upload-pack=touch /tmp/x" }),
			named("branch", { branch: "-topic" }),
			named("on", { needs: [{ commit: commit("a"), on: "origin/-x" }] }),
			named("helper", { origin: "ext::sh -c touch% /tmp/x" }),
			named("climbs", { path: "~/work/../../etc" }),
			named("kept"),
		];

		expect(treesAheadSaid(trees).map((tree) => tree.branch)).toEqual([
			"topic-kept",
		]);
	});

	it("are no more than sixty-four, the first of them", () => {
		const trees = Array.from({ length: AHEAD_TREES_MOST + 6 }, (_, at) =>
			named(`t${at}`),
		);

		expect(treesAheadSaid(trees)).toEqual(trees.slice(0, AHEAD_TREES_MOST));
	});

	it("are held to sixty-four kibibytes in all, the first that fit", () => {
		// Sixteen commits on long branches: about 2,900 bytes a tree.
		const needs = Array.from({ length: 16 }, (_, at) => ({
			commit: commit("a"),
			on: `origin/${"long-".repeat(20)}${at}`,
		}));
		const trees = Array.from({ length: 40 }, (_, at) =>
			named(`t${at}`, { needs }),
		);

		const said = treesAheadSaid(trees);

		expect(said.length).toBeGreaterThan(10);
		expect(said.length).toBeLessThan(40);
		expect(said).toEqual(trees.slice(0, said.length));
		expect(Buffer.byteLength(JSON.stringify(said))).toBeLessThan(66 * 1024);
	});
});

describe("the trees an ahead file names, read", () => {
	it("are those under its trees key that hold up, one for a path", () => {
		const file = {
			session: "s",
			scratch: { parts: [] },
			trees: [
				named("a"),
				"no tree",
				named("a", { branch: "other" }),
				named("b"),
			],
		};

		expect(treesAheadIn(file)).toEqual([named("a"), named("b")]);
	});

	it("are none where the file names none, or says something else there", () => {
		expect(treesAheadIn({ session: "s" })).toEqual([]);
		expect(treesAheadIn({ trees: "all of them" })).toEqual([]);
		expect(treesAheadIn({ trees: { 0: named("a") } })).toEqual([]);
		expect(treesAheadIn("no record")).toEqual([]);
		expect(treesAheadIn(null)).toEqual([]);
	});

	it("are looked for among the file's first 256 entries alone", () => {
		const junk = Array.from({ length: 4 * AHEAD_TREES_MOST }, () => "junk");

		expect(treesAheadIn({ trees: [...junk, named("late")] })).toEqual([]);
		expect(treesAheadIn({ trees: [...junk.slice(1), named("in")] })).toEqual([
			named("in"),
		]);
	});
});
