/**
 * How a carry that went says which trees it left, and which its
 * leaving removed: on the session's screen where one takes it, and
 * on standard error a line a tree.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	saidOnScreen,
	saidUnseen,
	stayedOf,
} from "../../../../lib/internal/carry/stayed-said.ts";

afterEach(() => vi.restoreAllMocks());

const ON_NO_BRANCH = { path: "/home/joel/src/a", why: "it is on no branch" };
const ABSENT = { path: "/home/joel/src/b", why: "it is gone" };
const STAYED = [ON_NO_BRANCH, ABSENT];

describe("what a carry left here, of the trees it took up", () => {
	it("is each tree refused or skipped with why, and each that went without some of its other branches with which", () => {
		const tree = {
			path: "~/src/c",
			origin: "git@example.com:o/c.git",
			branch: "topic",
			head: "a".repeat(40),
			needs: [],
		};

		expect(
			stayedOf({
				trees: [
					...STAYED.map((one, at) => ({
						kind: at === 0 ? ("refused" as const) : ("skipped" as const),
						...one,
					})),
					{ kind: "carried", path: "/home/joel/src/c", tree },
					{
						kind: "carried",
						path: "/home/joel/src/d",
						tree: {
							...tree,
							others: {
								branches: [],
								stayed: '1 of its other local branches stayed: "far".',
							},
						},
					},
				],
			}),
		).toEqual([
			...STAYED,
			{
				path: "/home/joel/src/d",
				why: 'It went, but 1 of its other local branches stayed: "far".',
			},
		]);
	});
});

/** A tree the leaving removed, as `stayedOf` names it. */
const GONE = {
	path: "~/trees/given",
	why: "This machine removed it and carried it no further, since the session released it on the machine it came back from; its branch is kept in its repository on this machine, where the work tool cuts a tree of it again.",
	letGo: true as const,
};

describe("the trees a leaving removed, which the session had given back", () => {
	it("are each one its settle let go, after those that stayed, and none it kept or said otherwise of", () => {
		const said = stayedOf({
			trees: [{ kind: "skipped", ...ABSENT }],
			released: [
				{ kind: "tree", path: "~/trees/given", did: "let go" },
				{
					kind: "tree",
					path: "~/trees/held",
					did: "kept",
					why: "It holds work.",
				},
				{ kind: "tree", path: "~/trees/absent", did: "gone" },
				{ kind: "settled", session: "s-1", let: 1 },
				{ kind: "failed", why: "Nothing was carried." },
			],
		});

		expect(said).toEqual([ABSENT, GONE]);
	});

	it("are told on the screen under words of their own, after those that stay", () => {
		const shown: string[] = [];
		const notify = (text: string) => void shown.push(text);
		const removed =
			"This machine removed these trees and carried them no further, since the session released each on the machine it came back from. Each one's branch is kept in its repository on this machine, where the work tool cuts a tree of it again:\n~/trees/given";

		saidOnScreen({ hasUI: true, ui: { notify } }, "skiff", [
			ON_NO_BRANCH,
			GONE,
		]);
		saidOnScreen({ hasUI: true, ui: { notify } }, "skiff", [GONE]);

		expect(shown).toEqual([
			`Carried to skiff, but these trees stay here:\n/home/joel/src/a: it is on no branch\n${removed}`,
			`Carried to skiff.\n${removed}`,
		]);
	});

	it("are a line each on standard error, which says the tree is gone from here", () => {
		const lines: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((text) => {
			lines.push(String(text));
			return true;
		});

		saidUnseen("carry", "s-1", "skiff", [GONE]);

		expect(lines).toEqual([
			`carry: s-1: Carried to skiff, and this tree is gone from here: ~/trees/given: ${GONE.why}\n`,
		]);
	});
});

describe("a carry's trees that stayed, said on the session's screen", () => {
	it("are said once, each with why, where the session has a screen", () => {
		const shown: string[] = [];
		const seen = saidOnScreen(
			{ hasUI: true, ui: { notify: (text) => void shown.push(text) } },
			"skiff",
			STAYED,
		);

		expect(seen, "the screen took them").toBe(true);
		expect(shown).toEqual([
			"Carried to skiff, but these trees stay here:\n/home/joel/src/a: it is on no branch\n/home/joel/src/b: it is gone",
		]);
	});

	it("are not, where it has none or its screen throws", () => {
		const shown: string[] = [];
		const none = saidOnScreen(
			{ hasUI: false, ui: { notify: (text) => void shown.push(text) } },
			"skiff",
			STAYED,
		);
		const stale = saidOnScreen(
			{
				hasUI: true,
				ui: {
					notify: () => {
						throw new Error("stale");
					},
				},
			},
			"skiff",
			STAYED,
		);

		expect(none, "a session with no screen").toBe(false);
		expect(stale, "a screen that throws").toBe(false);
		expect(shown).toEqual([]);
	});

	it("are a line a tree, whatever breaks a path or a why holds", () => {
		const shown: string[] = [];
		saidOnScreen(
			{ hasUI: true, ui: { notify: (text) => void shown.push(text) } },
			"skiff",
			[{ path: "/home/joel/src/odd\n/etc", why: "it is\ngone" }],
		);

		expect(shown).toEqual([
			"Carried to skiff, but these trees stay here:\n/home/joel/src/odd\\x0a/etc: it is gone",
		]);
	});
});

describe("a carry's trees that stayed, said on standard error", () => {
	it("are a line a tree, naming who says it, the session and the machine", () => {
		const lines: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((text) => {
			lines.push(String(text));
			return true;
		});

		saidUnseen("carry", "s-1", "skiff", STAYED);

		expect(lines).toEqual([
			"carry: s-1: Carried to skiff, but this tree stays here: /home/joel/src/a: it is on no branch\n",
			"carry: s-1: Carried to skiff, but this tree stays here: /home/joel/src/b: it is gone\n",
		]);
	});

	it("write a path's line break as a code, so it forges no line", () => {
		const lines: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((text) => {
			lines.push(String(text));
			return true;
		});

		saidUnseen("carry", "s-1", "skiff", [
			{ path: "/home/joel/src/odd\ncarry: s-2: forged", why: "it is gone" },
		]);

		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain("odd\\x0acarry: s-2: forged");
	});

	it("write a why on one line, so a file's name in it forges no line", () => {
		const lines: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((text) => {
			lines.push(String(text));
			return true;
		});

		saidUnseen("carry", "s-1", "skiff", [
			{
				path: "/home/joel/src/a",
				why: "the done file of odd\ncarry: s-2: forged couldn't be read",
			},
		]);

		expect(lines).toEqual([
			"carry: s-1: Carried to skiff, but this tree stays here: /home/joel/src/a: the done file of odd carry: s-2: forged couldn't be read\n",
		]);
	});

	// A machine's name is whatever a carry was asked to go to.
	it("write the machine's name on one line, so it forges no line", () => {
		const lines: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((text) => {
			lines.push(String(text));
			return true;
		});

		saidUnseen("carry", "s-1", "skiff\ncarry: s-2: forged", [
			{ path: "/home/joel/src/a", why: "it is gone" },
		]);

		expect(lines).toEqual([
			"carry: s-1: Carried to skiff carry: s-2: forged, but this tree stays here: /home/joel/src/a: it is gone\n",
		]);
	});

	// The carry went: a write that throws is no reason to say it
	// didn't, and the trees after the first are still tried.
	it("go on where a write to standard error throws, trying each tree", () => {
		let tried = 0;
		vi.spyOn(process.stderr, "write").mockImplementation(() => {
			tried += 1;
			throw new Error("write EPIPE");
		});

		expect(() => saidUnseen("carry", "s-1", "skiff", STAYED)).not.toThrow();
		expect(tried, "a line a tree was tried").toBe(2);
	});
});
