/**
 * The files never added that go with a carry, each as it lay when
 * its checkout was read (never-added.ts): what a patch leaves out of
 * those made or written again since, through real git and a real
 * disk, and what a done file says of them.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	lying,
	madeSince,
	neverAddedIn,
	neverAddedSaid,
} from "../../../../lib/internal/carry/never-added.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { moment, started as startedIn, write } from "./support/start.ts";

const { rm, stat, utimes, writeFile } = await import("node:fs/promises");

/** The folders a case makes, each removed once it ends. */
const made: string[] = [];
afterEach(() => removeAll(made));

describe("the files never added that lie in a checkout when its patch is made", () => {
	it("leaves out one made since the read, one written again and one put back under its name, and none that lies as it did", async () => {
		const { tree } = await startedIn(made);
		write(tree, "same.txt", "again.txt", "swapped.txt", "sub/deep.txt");
		const went = lying(tree, [
			"same.txt",
			"again.txt",
			"swapped.txt",
			"sub/deep.txt",
		]);
		const before = await stat(join(tree, "again.txt"));
		await moment();
		write(tree, "late.txt");
		// Written again to the same size, and its time put back.
		await writeFile(join(tree, "again.txt"), "AGAIN.TXT\n");
		await utimes(join(tree, "again.txt"), before.atime, before.mtime);
		await rm(join(tree, "swapped.txt"));
		write(tree, "swapped.txt");

		expect(await madeSince(exec, tree, went, [])).toEqual([
			"again.txt",
			"late.txt",
			"swapped.txt",
		]);
	});

	it("passes over a file its patch leaves out already, and one gone since", async () => {
		const { tree } = await startedIn(made);
		write(tree, "old.txt", "new.txt", "gone.txt");
		const went = lying(tree, ["new.txt", "gone.txt"]);
		await rm(join(tree, "gone.txt"));

		expect(await madeSince(exec, tree, went, ["old.txt"])).toEqual([]);
	});

	it("leaves out every file where none was let go", async () => {
		const { tree } = await startedIn(made);
		write(tree, "one.txt", "two.txt");

		expect(await madeSince(exec, tree, [], [])).toEqual(["one.txt", "two.txt"]);
	});

	it("says why where git can't list them", async () => {
		const said = await madeSince(exec, folder(made, "no-checkout"), [], []);

		expect(said).toEqual({
			why: expect.stringMatching(
				/^git couldn't list its files never added before its patch was made: /,
			),
		});
	});

	it("takes each file as it lies, with its bytes, and none that is gone", async () => {
		const { tree } = await startedIn(made);
		write(tree, "new.txt");

		const went = lying(tree, ["new.txt", "gone.txt"]);

		expect(went).toEqual([
			{
				name: "new.txt",
				bytes: 8,
				lay: expect.stringMatching(/^\d+:8:\d+:\d+$/),
			},
		]);
	});
});

describe("the files never added, as a done file says them", () => {
	it("names each that went with its bytes, and says how many and how much in all", () => {
		expect(
			neverAddedSaid([
				{ name: "notes.txt", bytes: 7, lay: "1:7:2:3" },
				{ name: "src/new.ts", bytes: 120 },
			]),
		).toEqual({
			count: 2,
			bytes: 127,
			files: [
				{ name: "notes.txt", bytes: 7 },
				{ name: "src/new.ts", bytes: 120 },
			],
		});
	});

	it("names five hundred at the most, and still counts every one", () => {
		const went = Array.from({ length: 501 }, (_, nth) => ({
			name: `file-${nth}`,
			bytes: 2,
		}));

		const said = neverAddedSaid(went);

		expect(said?.count).toBe(501);
		expect(said?.bytes).toBe(1002);
		expect(said?.files).toHaveLength(500);
	});

	it("counts those a read kept back, with why and no name, and those made since, which it takes from those that went", () => {
		expect(
			neverAddedSaid(
				[
					{ name: "notes.txt", bytes: 7 },
					{ name: "late.txt", bytes: 9 },
				],
				{
					matched: 1,
					unread: 2,
					why: "gitleaks ended badly",
					codes: ["ended"],
					names: ["key.pem", "a.zip", "b.zip"],
				},
				["late.txt", "later.txt"],
			),
		).toEqual({
			count: 1,
			bytes: 7,
			files: [{ name: "notes.txt", bytes: 7 }],
			kept: { matched: 1, unread: 2, why: "gitleaks ended badly" },
			since: 2,
		});
	});

	it("says nothing where none went, none was kept back and none was made since", () => {
		expect(neverAddedSaid([])).toBeUndefined();
		expect(neverAddedSaid(undefined)).toBeUndefined();
	});

	it("is what the tree of the checkout says, and else what a read kept back of a checkout that went as no tree", () => {
		const never = { count: 3 };
		const kept = { matched: 1, unread: 0, names: ["key.pem"] };

		expect(
			neverAddedIn(
				[{ kind: "carried" }, { kind: "carried", never }, { kind: "skipped" }],
				kept,
			),
			"the tree's own",
		).toEqual({ neverAdded: never });
		expect(neverAddedIn([{ kind: "skipped" }], kept), "what was kept").toEqual({
			neverAdded: {
				count: 0,
				bytes: 0,
				files: [],
				kept: { matched: 1, unread: 0 },
			},
		});
		expect(neverAddedIn([{ kind: "carried" }]), "nothing").toEqual({});
	});
});
