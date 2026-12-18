/**
 * What a folder's listing costs in paths: each joined once, while its
 * file stays listed, and the set that says which kept file is listed
 * no longer made only once one is.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
	listedFiles,
	listedPaths,
} from "../../../../lib/internal/files/listed-paths.ts";

const joins = vi.hoisted(() => ({ made: 0 }));

// Each join counted, and made as the real one makes it.
vi.mock("node:path", async (real) => {
	const path = await real<typeof import("node:path")>();
	return {
		...path,
		join: (...parts: string[]) => {
			joins.made += 1;
			return path.join(...parts);
		},
	};
});

describe("the paths of a folder's listed files", () => {
	beforeEach(() => {
		joins.made = 0;
	});

	it("are those of its ending, in the listing's order", () => {
		const pathsOf = listedPaths("/skiff/presence", ".json");

		const paths = pathsOf(["b.json", "a.json.tmp", "a.json", "notes.md"]);

		expect(paths).toEqual(["/skiff/presence/b.json", "/skiff/presence/a.json"]);
	});

	it("are each joined once, however often the folder is listed", () => {
		const pathsOf = listedPaths("/skiff/presence", ".json");
		pathsOf(["a.json", "b.json"]);
		const first = joins.made;

		const again = pathsOf(["b.json", "a.json"]);
		const more = pathsOf(["a.json", "b.json", "c.json"]);

		expect(again).toEqual(["/skiff/presence/b.json", "/skiff/presence/a.json"]);
		expect(more[2]).toBe("/skiff/presence/c.json");
		expect(first, "joins at the first listing").toBe(2);
		expect(joins.made, "joins in all: one more, for the file that came").toBe(
			3,
		);
	});

	it("lets go the names gone once they outnumber those listed, and joins on", () => {
		const pathsOf = listedPaths("/skiff/presence", ".json");
		pathsOf(["a.json", "b.json", "c.json", "d.json", "e.json"]);

		const left = pathsOf(["a.json", "b.json"]);
		const after = pathsOf(["a.json", "b.json"]);

		expect(left).toEqual(["/skiff/presence/a.json", "/skiff/presence/b.json"]);
		expect(after).toEqual(left);
		expect(joins.made, "five, then the two still listed once more").toBe(7);
	});
});

describe("a listing's files by path", () => {
	/** A map that counts each time its keys are asked for. */
	const counted = (paths: string[]) => {
		const kept = new Map(paths.map((path) => [path, true]));
		const keys = vi.spyOn(kept, "keys");
		return { kept, asked: () => keys.mock.calls.length };
	};

	it("says each path as its place among the values says", () => {
		const { kept } = counted(["/a", "/b"]);

		const files = listedFiles(["/b", "/a"], ["second", undefined], kept);

		expect([...files]).toEqual([
			["/b", "second"],
			["/a", undefined],
		]);
	});

	it("lets go what is kept of a file no longer listed", () => {
		const { kept } = counted(["/a", "/b", "/gone"]);

		listedFiles(["/a", "/b"], ["first", "second"], kept);

		expect([...kept.keys()]).toEqual(["/a", "/b"]);
	});

	it("lets go a file gone, where a listed file is kept nothing of", () => {
		const { kept } = counted(["/a", "/gone"]);

		listedFiles(["/a", "/b"], ["first", undefined], kept);

		expect([...kept.keys()]).toEqual(["/a"]);
	});

	it("walks what is kept only where it holds a file not listed", () => {
		const { kept, asked } = counted(["/a", "/b"]);

		listedFiles(["/a", "/b", "/c"], ["first", "second", undefined], kept);

		expect(asked(), "walks of what is kept").toBe(0);
		expect(kept.size).toBe(2);
	});
});
