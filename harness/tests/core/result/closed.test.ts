/**
 * What a conversation kept on disk goes when its host closes it for
 * good: moved aside at once where nothing on the machine holds it,
 * removed after, and never through a link or out of its root.
 */
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	CLOSED,
	type HeldRead,
	setAsideArtifactsOf,
	takeClosedArtifacts,
} from "../../../lib/core/internal/artifacts/closed.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";

const ID = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d01";
const OTHER = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d02";
const unheld = async (): Promise<HeldRead> => "unheld";

let top: string;
let results: string;
let bundles: string;

beforeEach(() => {
	top = fs.mkdtempSync(path.join(os.tmpdir(), "closed-"));
	results = path.join(top, "tool-results");
	bundles = path.join(top, "web-bundles");
	fs.mkdirSync(results);
	fs.mkdirSync(bundles);
});

afterEach(() => {
	removeTree(top);
});

/** A conversation's folder in `root`, holding one file. */
function kept(root: string, id = ID): string {
	const dir = path.join(root, encodeURIComponent(id));
	fs.mkdirSync(dir, { recursive: true });
	fs.writeFileSync(path.join(dir, "owner.json"), "{}");
	return dir;
}

describe("setAsideArtifactsOf", () => {
	it("moves the conversation's folder out of each root, whole, and no other's", async () => {
		const stored = kept(results);
		const read = kept(bundles);
		const theirs = kept(results, OTHER);

		const { aside, left } = await setAsideArtifactsOf(
			ID,
			[results, bundles],
			unheld,
		);

		expect(left).toEqual([]);
		expect(aside).toHaveLength(2);
		expect(fs.existsSync(stored), `${stored} is moved`).toBe(false);
		expect(fs.existsSync(read), `${read} is moved`).toBe(false);
		expect(fs.existsSync(theirs), "another conversation's stands").toBe(true);
		for (const to of aside) {
			expect(path.dirname(path.dirname(to))).toBe(
				to.startsWith(results) ? results : bundles,
			);
			expect(path.basename(path.dirname(to))).toBe(CLOSED);
			expect(
				fs.existsSync(path.join(to, "owner.json")),
				"what it held moved with it",
			).toBe(true);
		}
	});

	it("names what it moves so no conversation's id could, and two closes of one id apart", async () => {
		kept(results);
		const first = await setAsideArtifactsOf(ID, [results], unheld);
		kept(results);
		const second = await setAsideArtifactsOf(ID, [results], unheld);

		const names = [...first.aside, ...second.aside].map((to) =>
			path.basename(to),
		);
		expect(new Set(names).size).toBe(2);
		for (const name of names) {
			expect(name).toMatch(new RegExp(`^${ID},[0-9a-f]{8}$`));
			expect(decodeURIComponent(name)).toBe(name);
		}
	});

	it("makes nothing where the conversation kept nothing, and asks nothing", async () => {
		let asked = 0;

		const said = await setAsideArtifactsOf(ID, [results, bundles], async () => {
			asked += 1;
			return "unheld";
		});

		expect(said).toEqual({ aside: [], left: [] });
		expect(asked, "no roster is read for nothing").toBe(0);
		expect(fs.readdirSync(results)).toEqual([]);
	});

	it.each([
		["held", "a hold on this machine still has the conversation"],
		["unknown", "which holds have the conversation couldn't be read whole"],
	] as const)(
		"leaves every folder where the conversation reads %s",
		async (read, why) => {
			const stored = kept(results);
			const captures = kept(bundles);

			const said = await setAsideArtifactsOf(
				ID,
				[results, bundles],
				async () => read,
			);

			expect(said).toEqual({
				aside: [],
				left: [
					{ dir: stored, why },
					{ dir: captures, why },
				],
			});
			expect(fs.existsSync(stored), `${stored} stands`).toBe(true);
			expect(
				fs.existsSync(path.join(results, CLOSED)),
				"no folder made to move nothing into",
			).toBe(false);
		},
	);

	it("leaves every folder where the reading of the holds fails", async () => {
		const stored = kept(results);

		const said = await setAsideArtifactsOf(ID, [results], async () => {
			throw new Error("the roster folder is locked");
		});

		expect(said.aside).toEqual([]);
		expect(said.left).toEqual([
			{
				dir: stored,
				why: "which holds have the conversation couldn't be read whole",
			},
		]);
	});

	it("leaves a link standing where the folder should be, and what it leads to", async () => {
		const elsewhere = path.join(top, "elsewhere");
		fs.mkdirSync(elsewhere);
		fs.writeFileSync(path.join(elsewhere, "precious.txt"), "kept");
		const laid = path.join(results, ID);
		fs.symlinkSync(elsewhere, laid);

		const said = await setAsideArtifactsOf(ID, [results], unheld);

		expect(said).toEqual({
			aside: [],
			left: [{ dir: laid, why: "it is no folder of its own" }],
		});
		expect(fs.lstatSync(laid).isSymbolicLink(), "the link stands").toBe(true);
		expect(
			fs.existsSync(path.join(elsewhere, "precious.txt")),
			"what the link leads to is untouched",
		).toBe(true);
	});

	it("moves nothing through a link laid where the root's own folder goes, and tries the next root", async () => {
		const stored = kept(results);
		const read = kept(bundles);
		const elsewhere = path.join(top, "elsewhere");
		fs.mkdirSync(elsewhere);
		fs.symlinkSync(elsewhere, path.join(results, CLOSED));

		const said = await setAsideArtifactsOf(ID, [results, bundles], unheld);

		expect(said.left).toEqual([
			{
				dir: stored,
				why: `${path.join(results, CLOSED)} is no folder of its own`,
			},
		]);
		expect(said.aside).toHaveLength(1);
		expect(fs.existsSync(stored), `${stored} stands`).toBe(true);
		expect(fs.existsSync(read), `${read} is moved`).toBe(false);
		expect(fs.readdirSync(elsewhere), "nothing went through the link").toEqual(
			[],
		);
	});

	it.each(["", ".", ".."])(
		"rejects the id %j before anything is touched",
		async (id) => {
			kept(results);

			await expect(setAsideArtifactsOf(id, [results], unheld)).rejects.toThrow(
				"is no conversation's id",
			);
			expect(fs.readdirSync(results)).toEqual([ID]);
		},
	);

	it("keeps an id that spells a path inside its root", async () => {
		const outside = path.join(top, "outside");
		fs.mkdirSync(outside);

		const said = await setAsideArtifactsOf("../outside", [results], unheld);

		expect(said).toEqual({ aside: [], left: [] });
		expect(fs.existsSync(outside), "what the id spells stands").toBe(true);
	});
});

describe("takeClosedArtifacts", () => {
	it("removes everything moved aside, this close's and an earlier one's, and says each", async () => {
		kept(results);
		const { aside } = await setAsideArtifactsOf(ID, [results], unheld);
		const earlier = path.join(bundles, CLOSED, `${OTHER},0a1b2c3d`);
		fs.mkdirSync(path.join(earlier, "r-aaaaaa"), { recursive: true });
		const living = kept(bundles, OTHER);

		const said = await takeClosedArtifacts([results, bundles]);

		expect(said).toEqual({ took: [...aside, earlier], left: [] });
		expect(fs.readdirSync(path.join(results, CLOSED))).toEqual([]);
		expect(fs.readdirSync(path.join(bundles, CLOSED))).toEqual([]);
		expect(fs.existsSync(living), "a conversation's own folder stands").toBe(
			true,
		);
	});

	it("says nothing of a root nothing was ever moved aside in", async () => {
		kept(results);

		expect(await takeClosedArtifacts([results, bundles])).toEqual({
			took: [],
			left: [],
		});
		expect(fs.readdirSync(results)).toEqual([ID]);
	});

	it("passes over a link laid where the root's own folder goes", async () => {
		const elsewhere = path.join(top, "elsewhere");
		fs.mkdirSync(path.join(elsewhere, "precious"), { recursive: true });
		fs.symlinkSync(elsewhere, path.join(results, CLOSED));

		expect(await takeClosedArtifacts([results])).toEqual({
			took: [],
			left: [],
		});
		expect(
			fs.existsSync(path.join(elsewhere, "precious")),
			"what the link leads to is untouched",
		).toBe(true);
	});

	it("says a folder that won't go, in none of rm's words, and takes the rest", async () => {
		kept(results);
		kept(bundles);
		const { aside } = await setAsideArtifactsOf(ID, [results, bundles], unheld);
		const [stuck = "", goes = ""] = aside;
		// A folder its owner can't write holds what rm can't unlink.
		fs.chmodSync(stuck, 0o500);

		try {
			const said = await takeClosedArtifacts([results, bundles]);

			expect(said.took).toEqual([goes]);
			expect(said.left).toHaveLength(1);
			expect(said.left[0]?.dir).toBe(stuck);
			expect(said.left[0]?.why).not.toContain("owner.json");
		} finally {
			fs.chmodSync(stuck, 0o700);
		}
	});
});
