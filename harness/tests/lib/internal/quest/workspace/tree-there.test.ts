/**
 * What a session is told when `tree-release` asks the machine it was
 * carried from to let go the trees its carry left there: that
 * machine's word of each tree, or why nothing is known of them, with
 * a way on.
 */

import { describe, expect, it } from "vitest";
import {
	type AsksThere,
	releasedThere,
	treeReleasedThere,
} from "../../../../../lib/internal/quest/workspace/tree-there.ts";
import type { SettledThere } from "../../../../../lib/mesh/settled-there.ts";

/** A release asked of kestrel that is answered `answer`. */
const released = (answer: SettledThere) =>
	treeReleasedThere({ machine: "kestrel" }, undefined, async () => answer);

/** What that machine settled, as the node's answer is read. */
const settled = (
	said: Partial<Extract<SettledThere, { kind: "settled" }>>,
): SettledThere => ({
	kind: "settled",
	trees: [],
	scratch: [],
	let: 0,
	unread: 0,
	...said,
});

/** The asks made, and a way of asking that keeps each and settles nothing. */
function asking(): { asked: unknown[]; asks: AsksThere } {
	const asked: unknown[] = [];
	return {
		asked,
		asks: async (one) => {
			asked.push(one);
			return settled({});
		},
	};
}

describe("a call of the hypha tool", () => {
	it.each([
		["a release that names no machine", { action: "tree-release" }],
		[
			"a release whose machine is blank",
			{ action: "tree-release", machine: " " },
		],
		["another action", { action: "inoculate", machine: "kestrel" }],
	])("asks no machine where it is %s", (_what, call) => {
		const { asked, asks } = asking();

		expect(releasedThere(call, undefined, asks)).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("asks the machine a release names, this machine's own name too, which its node refuses", async () => {
		const { asked, asks } = asking();

		await releasedThere(
			{ action: "tree-release", machine: "osprey" },
			undefined,
			asks,
		);

		expect(asked).toEqual([{ machine: "osprey", tree: undefined }]);
	});
});

describe("a release asked of the machine a session was carried from", () => {
	it("asks that machine of the one tree named, and of every tree where none is", async () => {
		const { asked, asks } = asking();

		await treeReleasedThere({ machine: "kestrel" }, undefined, asks);
		await treeReleasedThere(
			{ machine: " kestrel ", cwd: " /home/tern/trees/app-topic " },
			undefined,
			asks,
		);
		await treeReleasedThere({ machine: "kestrel", cwd: " " }, undefined, asks);

		expect(asked).toEqual([
			{ machine: "kestrel", tree: undefined },
			{ machine: "kestrel", tree: "/home/tern/trees/app-topic" },
			{ machine: "kestrel", tree: undefined },
		]);
	});

	it.each([
		["its older name", { target: "/home/tern/trees/app-topic" }],
		["its oldest name", { ref: "/home/tern/trees/app-topic" }],
		[
			"an older name beside a blank `cwd`",
			{ cwd: " ", target: "/home/tern/trees/app-topic" },
		],
	])(
		"asks of the one tree, never of every tree, where it is named by %s",
		async (_what, named) => {
			const { asked, asks } = asking();

			await treeReleasedThere(
				{ machine: "kestrel", ...named },
				undefined,
				asks,
			);

			expect(asked).toEqual([
				{ machine: "kestrel", tree: "/home/tern/trees/app-topic" },
			]);
		},
	);

	it("says what became of each tree and scratch folder, in that machine's words", async () => {
		const result = await released(
			settled({
				trees: [
					{ path: "~/trees/app-topic", did: "let go" },
					{ path: "~/trees/app-other", did: "kept", why: "2 commits since." },
					{ path: "~/src/app", did: "stays", why: "It is no worktree." },
					{ path: "~/trees/app-old", did: "gone" },
				],
				scratch: [{ path: "/scratch/QEST-1/tmp", did: "let go" }],
				let: 1,
			}),
		);

		expect(result).toEqual({
			ok: true,
			message: [
				"kestrel judged 4 trees this session's carry left there: 1 let go, 2 still there, 1 gone before.",
				"  ~/trees/app-topic: let go",
				"  ~/trees/app-other: kept (2 commits since.)",
				"  ~/src/app: stays (It is no worktree.)",
				"  ~/trees/app-old: gone",
				"  /scratch/QEST-1/tmp: let go",
				"Carried back to kestrel, this session can record what a kept tree holds and release it there.",
			].join("\n"),
			details: undefined,
		});
	});

	it("is refused, with the way on, where that machine let nothing go and kept a tree", async () => {
		const result = await released(
			settled({
				trees: [
					{ path: "~/trees/app-topic", did: "kept", why: "It is in use." },
				],
			}),
		);

		expect(result).toEqual({
			ok: false,
			guidance: [
				"⊘ kestrel judged 1 tree this session's carry left there: 0 let go, 1 still there.",
				"  ~/trees/app-topic: kept (It is in use.)",
				"Carried back to kestrel, this session can record what a kept tree holds and release it there.",
			].join("\n"),
		});
	});

	it("is refused where the one tree only stays, whatever that machine counts as let go", async () => {
		const result = await released(
			settled({
				trees: [{ path: "~/src/app", did: "stays", why: "It is no worktree." }],
				let: 3,
			}),
		);

		expect(result).toEqual({
			ok: false,
			guidance: [
				"⊘ kestrel judged 1 tree this session's carry left there: 0 let go, 1 still there.",
				"  ~/src/app: stays (It is no worktree.)",
				"kestrel counts 3 let go and its rows show 0, so read the rows.",
			].join("\n"),
		});
	});

	it("is refused where nothing was let go and a row can't be read, which may be a tree there yet", async () => {
		const result = await released(settled({ unread: 2 }));

		expect(result).toEqual({
			ok: false,
			guidance: [
				"⊘ kestrel judged 0 trees this session's carry left there: 0 let go.",
				"Its answer held 2 more rows this harness can't read, so more may stand there than is said; ask again, which says what became of each tree.",
			].join("\n"),
		});
	});

	it("says so where that machine judged no tree, or found each gone before", async () => {
		expect(await released(settled({}))).toMatchObject({
			ok: true,
			message:
				"kestrel judged 0 trees this session's carry left there: 0 let go.",
		});
		expect(
			await released(
				settled({ trees: [{ path: "~/trees/app-old", did: "gone" }] }),
			),
		).toMatchObject({
			ok: true,
			message: [
				"kestrel judged 1 tree this session's carry left there: 0 let go, 1 gone before.",
				"  ~/trees/app-old: gone",
			].join("\n"),
		});
	});

	it("says the first twenty rows of an answer and counts the rest", async () => {
		const trees = Array.from({ length: 23 }, (_, at) => ({
			path: `~/trees/app-${at}`,
			did: "let go",
		}));

		const result = await released(settled({ trees, let: 23 }));

		const said = result.ok ? result.message.split("\n") : [];
		expect(said).toHaveLength(22);
		expect(said.slice(-2)).toEqual([
			"  ~/trees/app-19: let go",
			"  and 3 more, not said here.",
		]);
	});

	it.each([
		[
			"a refusal, in the words of the machine that refused",
			{
				kind: "refused",
				why: "kestrel is settling that carry now; ask again.",
			},
			"⊘ kestrel let no tree go: this machine's node or kestrel refused the ask, saying: kestrel is settling that carry now; ask again.",
		],
		[
			"a node from before the ask",
			{ kind: "before" },
			"⊘ This machine's node is from before this ask, so kestrel was asked nothing and let no tree go; ask again once this machine runs a node that takes it.",
		],
		[
			"an answer that can't be read",
			{ kind: "unread", text: '{"Ok":"Present"}' },
			'⊘ This machine\'s node answered what this harness can\'t read ({"Ok":"Present"}), so what kestrel let go is not known; ask again, which says what became of each tree.',
		],
		[
			"no answer in time",
			{ kind: "silent", hungUp: false },
			"⊘ This machine's node took the ask and gave no answer in 150 seconds, so kestrel may be settling yet; ask again, which says what became of each tree.",
		],
		[
			"a node that hung up",
			{ kind: "silent", hungUp: true },
			"⊘ This machine's node took the ask and hung up with no answer, so kestrel may be settling yet; ask again, which says what became of each tree.",
		],
		[
			"an ask stopped once the node took it",
			{ kind: "stopped", sent: true },
			"⊘ This ask was stopped after this machine's node took it, so kestrel may be settling yet; ask again, which says what became of each tree.",
		],
		[
			"an ask stopped before the node took it",
			{ kind: "stopped", sent: false },
			"⊘ This ask was stopped before this machine's node took it, so kestrel was asked nothing and let no tree go; ask again to have it asked.",
		],
		[
			"no node",
			{ kind: "unreached" },
			"⊘ No node answered on this machine, so kestrel was asked nothing and let no tree go; ask again once one answers.",
		],
	] satisfies [string, SettledThere, string][])(
		"is refused, saying what is known and a way on, for %s",
		async (_what, answer, guidance) => {
			expect(await released(answer)).toEqual({ ok: false, guidance });
		},
	);

	it("shows the machine's name as it was written, whatever it holds", async () => {
		const result = await treeReleasedThere(
			{ machine: "kes\u001btrel" },
			undefined,
			async () => settled({}),
		);

		expect(result).toMatchObject({
			message:
				"kes\\x1btrel judged 0 trees this session's carry left there: 0 let go.",
		});
	});
});
