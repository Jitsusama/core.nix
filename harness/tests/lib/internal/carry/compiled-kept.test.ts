/**
 * Where pi-carry keeps what node compiled of it between its starts:
 * the folder no fenced command can write, and nowhere for a start
 * that names a place of its own, runs inside a session's fence, or
 * has no such folder.
 */

import { describe, expect, it } from "vitest";
import {
	compiledKeptIn,
	keepCompiled,
} from "../../../../lib/internal/carry/compiled-kept.ts";

const KEPT = "/run/user/1000/pi-compile/node";

describe("where a start of pi-carry keeps its compiled code", () => {
	it.each([
		["an arrival", ["arrive", "QEST-1", "--from", "kestrel"]],
		["a launcher's question", ["begins", "--session", "one"]],
		["a carry of the rest", ["QEST-1", "--to", "osprey"]],
		["a start asked nothing", []],
	])("is the folder no fenced command can write, for %s", (_what, words) => {
		expect(compiledKeptIn(words, {}, () => KEPT)).toBe(KEPT);
	});

	it.each(["reads", "packs"])(
		"is nowhere for `%s`, which a carry runs inside a session's fence",
		(form) => {
			expect(compiledKeptIn([form, "/a/checkout"], {}, () => KEPT)).toBe(
				undefined,
			);
		},
	);

	it("is nowhere of its own where the start already names node a place", () => {
		const env = { NODE_COMPILE_CACHE: "/somewhere/else" };

		expect(compiledKeptIn(["arrive"], env, () => KEPT)).toBeUndefined();
	});

	it("is nowhere where the machine has no such folder, asking for none other", () => {
		expect(compiledKeptIn(["arrive"], {}, () => undefined)).toBeUndefined();
	});

	it("looks for no folder where it would use none", () => {
		let looked = 0;
		const folder = () => {
			looked += 1;
			return KEPT;
		};

		compiledKeptIn(["reads", "/a/checkout"], {}, folder);
		compiledKeptIn(["arrive"], { NODE_COMPILE_CACHE: "/else" }, folder);

		expect(looked).toBe(0);
	});
});

describe("a start of pi-carry turning node's compile cache on", () => {
	it("turns it on in the folder it keeps", () => {
		const enabled: string[] = [];

		keepCompiled(["arrive"], {
			env: {},
			folder: () => KEPT,
			enable: (folder) => enabled.push(folder),
		});

		expect(enabled).toEqual([KEPT]);
	});

	it("turns nothing on where it keeps none", () => {
		const enabled: string[] = [];

		keepCompiled(["packs", "/a/checkout"], {
			env: {},
			folder: () => KEPT,
			enable: (folder) => enabled.push(folder),
		});

		expect(enabled).toEqual([]);
	});

	it.each([
		[
			"the folder can't be looked for",
			{
				folder: () => {
					throw new Error("EACCES");
				},
				enable: () => undefined,
			},
		],
		[
			"node can't turn it on",
			{
				folder: () => KEPT,
				enable: () => {
					throw new Error("no such function");
				},
			},
		],
	])("goes on, saying nothing, where %s", (_what, through) => {
		expect(() =>
			keepCompiled(["arrive"], { env: {}, ...through }),
		).not.toThrow();
	});
});
