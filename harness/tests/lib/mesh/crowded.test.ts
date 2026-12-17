/**
 * Crowded paths: the files many cells' pushed heads change, told to
 * the one session whose head changes each most.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import {
	CROWDED_FROM,
	CROWDED_RULE,
	type CrowdedPath,
	crowdedCells,
	crowdedFound,
	crowdedSaid,
	MOST_CROWD_SAID,
	MOST_CROWDED_SAID,
} from "../../../lib/mesh/crowded.ts";
import { headsFound } from "../../../lib/mesh/heads.ts";
import {
	type RemoteHeads,
	remoteHeads,
	withLine,
	withLines,
} from "../../extensions/mesh-workflow/support/remote-heads.ts";

describe("the crowded paths a head changes most", () => {
	let remote: RemoteHeads;
	const exec = spawnExec({ timeoutMs: 30_000 });
	const other = (branch: string, address: string) => ({
		branch,
		cells: [{ address }],
	});
	/** Another cell pushes `branch`, changing `shared.txt` to `text`. */
	const pushed = (branch: string, text: string) =>
		remote.land(remote.theirs, branch, { "shared.txt": text });
	/** This session pushes its branch, changing three lines of the file. */
	const mostly = () =>
		remote.land(remote.mine, "mine", {
			"shared.txt": withLines([2, 3, 4], "mine"),
		});
	/** This session pushes its branch, changing one line of the file. */
	const lightly = () =>
		remote.land(remote.mine, "mine", { "shared.txt": withLine(2, "mine") });
	/** Three other cells, each changing one far line of `shared.txt`. */
	const three = async () => {
		await pushed("b-eight", withLine(8, "b"));
		await pushed("c-ten", withLine(10, "c"));
		await pushed("d-twelve", withLine(12, "d"));
		return [other("b-eight", "B"), other("c-ten", "C"), other("d-twelve", "D")];
	};
	/** What this session's head on `branch` is found to change most. */
	const crowded = async (
		branch: string,
		others: Parameters<typeof headsFound>[3],
	) => {
		const found = await headsFound(exec, remote.mine, branch, others);
		if (found === undefined) throw new Error("the remote gave no answer");
		return crowdedFound(exec, remote.mine, found);
	};

	beforeEach(async () => {
		remote = await remoteHeads();
	});
	afterEach(() => remote.dispose());

	it("names a file four cells' heads change to the session whose head changes it most", async () => {
		const others = await three();
		await mostly();

		expect(await crowded("mine", others)).toEqual([
			{
				path: "shared.txt",
				cells: [{ address: "B" }, { address: "C" }, { address: "D" }],
			},
		]);
	});

	it("says nothing to a session whose head changes the file less than another's", async () => {
		const others = await three();
		await pushed("e-many", withLines([5, 6, 7], "e"));
		await lightly();

		expect(await crowded("mine", [...others, other("e-many", "E")])).toEqual(
			[],
		);
	});

	it("says nothing of a file fewer cells change", async () => {
		const others = (await three()).slice(0, CROWDED_FROM - 2);
		await mostly();

		expect(await crowded("mine", others)).toEqual([]);
	});

	it("counts a cell once, whatever branches of its own change the file", async () => {
		const [first, second, third] = await three();
		await mostly();
		const oneCell = [first, second, third].map((one) => ({
			branch: one?.branch ?? "",
			cells: [{ address: "B" }],
		}));

		expect(await crowded("mine", oneCell)).toEqual([]);
	});

	it("gives it, where two heads change the file alike, to the branch whose name sorts first", async () => {
		const others = await three();
		await lightly();

		expect(
			(await crowded("a-first", others)).map((one) => one.path),
			"a branch named before every other",
		).toEqual(["shared.txt"]);
		expect(
			await crowded("z-last", others),
			"a branch named after them",
		).toEqual([]);
	});

	it("weighs nothing where the remote gave no trunk", async () => {
		const asked: string[][] = [];
		const kept: typeof exec = (command, args) => {
			asked.push(args);
			return exec(command, args);
		};

		const found = await crowdedFound(kept, remote.mine, {
			branch: "mine",
			head: "1".repeat(40),
			behind: [],
			clashes: [],
			shared: [
				{ ...other("b", "B"), head: "2".repeat(40), paths: ["p"] },
				{ ...other("c", "C"), head: "3".repeat(40), paths: ["p"] },
				{ ...other("d", "D"), head: "4".repeat(40), paths: ["p"] },
			],
		});

		expect(found).toEqual([]);
		expect(asked).toEqual([]);
	});
});

describe("what a session is told of the crowded paths it changes most", () => {
	const path = (name: string, cells: readonly string[]): CrowdedPath => ({
		path: name,
		cells: cells.map((address) => ({ address })),
	});

	it("is told nothing where there are none", () => {
		expect(crowdedSaid("mine", [])).toBeNull();
	});

	it("names each file, the cells that change it too, its own branch and the rule", () => {
		const said = crowdedSaid("mine", [
			path("lib/list.ts", ["ABC123", "DEF456", "GHI789"]),
		]);

		expect(said).toContain(
			"lib/list.ts, changed too by ABC123, DEF456, GHI789.",
		);
		expect(said).toContain("head on mine changes each more");
		expect(said).toContain(CROWDED_RULE);
	});

	it("counts the cells and the files it doesn't name", () => {
		const cells = Array.from(
			{ length: MOST_CROWD_SAID + 2 },
			(_, at) => `CELL${at}`,
		);
		const paths = Array.from({ length: MOST_CROWDED_SAID + 4 }, (_, at) =>
			path(`p${at}`, cells),
		);

		const said = crowdedSaid("mine", paths);

		expect(said).toContain(`CELL${MOST_CROWD_SAID - 1} and 2 more;`);
		expect(said).toContain("; and 4 more files.");
		expect(said).not.toContain(`p${MOST_CROWDED_SAID},`);
	});

	it("lists each cell the paths name once", () => {
		expect(
			crowdedCells([path("p", ["B", "A"]), path("q", ["A", "C"])]),
		).toEqual(["A", "B", "C"]);
	});
});
