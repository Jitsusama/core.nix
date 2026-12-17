/**
 * Heads that clash: which other cells' pushed work git can't join with
 * a session's own, found from presences and the remote alone.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../lib/core/exec/index.ts";
import {
	clashingCells,
	HEADS_RULE,
	type HeadsFound,
	headsFound,
	headsSaid,
	MOST_CLASHES_SAID,
	MOST_PATHS_SAID,
	otherHeads,
	UNNAMED_CELL,
} from "../../../lib/mesh/heads.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import {
	type RemoteHeads,
	remoteHeads,
	withLine,
} from "../../extensions/mesh-workflow/support/remote-heads.ts";
import { presence as published } from "./presence/support/presences.ts";

const REPO = "github:kestrel/skiff";

/** A peer's presence under `session`, answering to it in capitals. */
const presence = (session: string, over: Partial<Presence> = {}): Presence =>
	published({ session, addresses: [session.toUpperCase()], ...over });

const tree = (branch: string, repo = REPO) => ({ key: branch, repo, branch });

describe("the branches other sessions hold in a repository", () => {
	const self = { session: "self" };

	it("names each branch once, with the cells on it by address and machine", () => {
		const heads = otherHeads(self, REPO, new Set(["mine"]), [
			presence("self", { trees: [tree("mine")] }),
			presence("b", { trees: [tree("two")], machine: "osprey" }),
			presence("a", { trees: [tree("two"), tree("one")] }),
		]);

		expect(heads).toEqual([
			{ branch: "one", cells: [{ address: "A" }] },
			{
				branch: "two",
				cells: [{ address: "A" }, { address: "B", machine: "osprey" }],
			},
		]);
	});

	it("leaves out this session's own branches, other repositories and pinned commits", () => {
		const heads = otherHeads(self, REPO, new Set(["mine"]), [
			presence("a", {
				trees: [
					tree("mine"),
					tree("elsewhere", "github:kestrel/tern"),
					{ key: "pinned", repo: REPO, commit: "0".repeat(40) },
				],
			}),
		]);

		expect(heads).toEqual([]);
	});

	it("leaves out a session that ended for good, and keeps one at rest", () => {
		const heads = otherHeads(self, REPO, new Set(), [
			presence("gone", {
				trees: [tree("left")],
				ended: "2026-12-16T04:00:00.000Z",
			}),
			presence("rests", { trees: [tree("waits")], state: "parked" }),
		]);

		expect(heads.map((one) => one.branch)).toEqual(["waits"]);
	});

	it("takes no branch whose name could read as an option or a range", () => {
		const heads = otherHeads(self, REPO, new Set(), [
			presence("a", { trees: [tree("--upload-pack=x"), tree("a..b")] }),
		]);

		expect(heads).toEqual([]);
	});
});

describe("where a head stands against the remote's", () => {
	let remote: RemoteHeads;
	let mine: string;
	let theirs: string;
	const asked: string[][] = [];
	const real = spawnExec({ timeoutMs: 30_000 });
	const exec: Exec = (command, args) => {
		asked.push(args);
		return real(command, args);
	};
	const land: RemoteHeads["land"] = (...args) => remote.land(...args);
	const other = (branch: string, address = "OTHER") => ({
		branch,
		cells: [{ address }],
	});

	beforeEach(async () => {
		asked.length = 0;
		remote = await remoteHeads();
		({ mine, theirs } = remote);
	});

	afterEach(() => {
		remote.dispose();
	});

	it("finds the path two branches changed that git can't join", async () => {
		await land(theirs, "same-line", { "shared.txt": withLine(2, "theirs") });
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });

		const found = await headsFound(exec, mine, "mine", [other("same-line")]);

		expect(found?.clashes).toEqual([
			{ ...other("same-line"), paths: ["shared.txt"] },
		]);
		expect(found?.behind).toEqual([]);
	});

	it("says nothing of a branch that changed the same file on lines git joins", async () => {
		await land(theirs, "far-line", { "shared.txt": withLine(11, "theirs") });
		await land(theirs, "elsewhere", { "new.txt": "theirs\n" });
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });

		const found = await headsFound(exec, mine, "mine", [
			other("far-line"),
			other("elsewhere"),
		]);

		expect(found?.clashes).toEqual([]);
	});

	it("names every branch that changes a path this one does, whether or not git joins them", async () => {
		await land(theirs, "same-line", { "shared.txt": withLine(2, "theirs") });
		await land(theirs, "far-line", { "shared.txt": withLine(11, "theirs") });
		await land(theirs, "elsewhere", { "new.txt": "theirs\n" });
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });

		const found = await headsFound(exec, mine, "mine", [
			other("same-line"),
			other("far-line"),
			other("elsewhere"),
		]);

		expect(
			found?.shared.map((one) => [one.branch, one.paths, one.head.length]),
		).toEqual([
			["same-line", ["shared.txt"], 40],
			["far-line", ["shared.txt"], 40],
		]);
		expect(found?.trunk).toMatch(/^[0-9a-f]{40}$/);
	});

	it("lays no clash on a branch for what main changed under it", async () => {
		await land(theirs, "stale", { "moved.txt": "as theirs has it\n" });
		await land(theirs, "main", { "moved.txt": "as main now has it\n" });
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });

		const found = await headsFound(exec, mine, "mine", [other("stale")]);

		expect(found?.clashes).toEqual([]);
		expect(found?.behind).toEqual([]);
	});

	// `shared.txt` as main has it once its line 2 moved, with line 11
	// reading `text`: a branch cut from that main and changing line 11.
	const onMovedMain = (text: string) =>
		withLine(2, "main's").replace("line 11", text);

	it("lays no clash on a path where the other head can't join main itself", async () => {
		await land(theirs, "stale", { "shared.txt": withLine(2, "theirs") });
		await land(theirs, "main", { "shared.txt": withLine(2, "main's") });
		await land(mine, "mine", { "shared.txt": onMovedMain("mine") });

		const found = await headsFound(exec, mine, "mine", [other("stale")]);

		expect(found?.clashes).toEqual([]);
		expect(found?.shared.map((one) => one.branch)).toEqual(["stale"]);
	});

	it("still finds a clash beside a path the other head can't join main on", async () => {
		await land(theirs, "stale", {
			"shared.txt": withLine(2, "theirs"),
			"moved.txt": "as theirs has it\n",
		});
		await land(theirs, "main", { "moved.txt": "as main now has it\n" });
		await land(mine, "mine", {
			"shared.txt": withLine(2, "mine"),
			"moved.txt": "as mine has it\n",
		});

		const found = await headsFound(exec, mine, "mine", [other("stale")]);

		expect(found?.clashes.map((one) => one.paths)).toEqual([["shared.txt"]]);
	});

	it("lays no clash on a path where main moved under this head", async () => {
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });
		await land(theirs, "main", { "shared.txt": withLine(2, "main's") });
		await land(theirs, "fresh", { "shared.txt": onMovedMain("theirs") });

		const found = await headsFound(exec, mine, "mine", [other("fresh")]);

		expect(found?.clashes).toEqual([]);
		expect(found?.behind).toEqual(["shared.txt"]);
	});

	it("finds where main moved under the head, from the remote and not from what was last fetched", async () => {
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });
		await land(theirs, "main", { "shared.txt": withLine(2, "main's") });

		const found = await headsFound(exec, mine, "mine", []);

		expect(found?.behind).toEqual(["shared.txt"]);
	});

	it("passes over a branch the remote doesn't hold", async () => {
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });

		const found = await headsFound(exec, mine, "mine", [other("never-pushed")]);

		expect(found).toMatchObject({ branch: "mine", clashes: [], behind: [] });
	});

	it("asks the remote nothing for a head with nothing unmerged", async () => {
		const found = await headsFound(exec, mine, "main", [other("any")]);

		expect(found).toMatchObject({ branch: "main", clashes: [], behind: [] });
		expect(asked.filter((args) => args.includes("ls-remote"))).toEqual([]);
	});

	it("gives no answer, rather than a clean one, where the remote can't be asked", async () => {
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });
		const down: Exec = (command, args) =>
			args.includes("ls-remote")
				? Promise.resolve({ code: 128, stdout: "", stderr: "no route" })
				: real(command, args);

		const found = await headsFound(down, mine, "mine", [other("any")]);

		expect(found).toBeUndefined();
	});

	it("weighs a pair of heads once while neither moves", async () => {
		await land(theirs, "same-line", { "shared.txt": withLine(2, "theirs") });
		await land(mine, "mine", { "shared.txt": withLine(2, "mine") });
		const kept = new Map<string, readonly string[]>();
		await headsFound(exec, mine, "mine", [other("same-line")], kept);
		asked.length = 0;

		const again = await headsFound(
			exec,
			mine,
			"mine",
			[other("same-line")],
			kept,
		);

		expect(again?.clashes.map((one) => one.paths)).toEqual([["shared.txt"]]);
		expect(
			asked.filter((args) => args.includes("merge-tree")),
			"only the trunk is weighed again",
		).toHaveLength(1);
	});
});

describe("what a session is told of its head", () => {
	const found = (over: Partial<HeadsFound> = {}): HeadsFound => ({
		branch: "mine",
		head: "1".repeat(40),
		behind: [],
		clashes: [],
		shared: [],
		...over,
	});

	it("is told nothing where git joins it with everything", () => {
		expect(headsSaid(found())).toBeNull();
	});

	it("names the cells, their machines, branches and paths, and the rule", () => {
		const said = headsSaid(
			found({
				clashes: [
					{
						branch: "theirs",
						cells: [
							{ address: "ABC123" },
							{ address: "DEF456", machine: "tern" },
						],
						paths: ["lib/a.ts", "lib/b.ts"],
					},
				],
			}),
		);

		expect(said).toContain(
			"ABC123, DEF456 (on tern), on theirs: lib/a.ts, lib/b.ts.",
		);
		expect(said).toContain("unmerged work on mine");
		expect(said).toContain(HEADS_RULE);
	});

	it("names a head no cell is known on by its change, and how its cell is found", () => {
		const said = headsSaid(
			found({
				clashes: [
					{ branch: "far", cells: [], change: 7, paths: ["lib/a.ts"] },
					{
						branch: "near",
						cells: [{ address: "ABC123" }],
						change: 9,
						paths: ["lib/b.ts"],
					},
				],
			}),
		);

		expect(said).toContain("the cell that proposed #7, on far: lib/a.ts;");
		expect(said).toContain("ABC123, on near: lib/b.ts.");
		expect(said).toContain(UNNAMED_CELL);
	});

	it("says nothing of finding a cell where every clash names one", () => {
		const said = headsSaid(
			found({
				clashes: [
					{ branch: "near", cells: [{ address: "ABC123" }], paths: ["p"] },
				],
			}),
		);

		expect(said).not.toContain(UNNAMED_CELL);
	});

	it("counts what it doesn't name", () => {
		const clashes = Array.from({ length: MOST_CLASHES_SAID + 2 }, (_, at) => ({
			branch: `b${at}`,
			cells: [{ address: `CELL${at}` }],
			paths: Array.from({ length: MOST_PATHS_SAID + 3 }, (_, n) => `p${n}`),
		}));

		const said = headsSaid(found({ clashes }));

		expect(said).toContain("and 3 more;");
		expect(said).toContain("; and 2 more branches.");
		expect(said).not.toContain(`CELL${MOST_CLASHES_SAID}`);
	});

	it("says where main moved under it, with no rule where no cell is named", () => {
		const said = headsSaid(found({ behind: ["lib/a.ts"] }));

		expect(said).toContain("Main has moved under mine");
		expect(said).toContain("lib/a.ts");
		expect(said).not.toContain(HEADS_RULE);
	});

	it("lists each clashing cell once", () => {
		const cells = clashingCells(
			found({
				clashes: [
					{
						branch: "x",
						cells: [{ address: "B" }, { address: "A" }],
						paths: ["p"],
					},
					{ branch: "y", cells: [{ address: "A" }], paths: ["q"] },
				],
			}),
		);

		expect(cells).toEqual(["A", "B"]);
	});
});
