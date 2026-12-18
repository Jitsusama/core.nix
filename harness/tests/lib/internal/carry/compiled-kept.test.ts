/**
 * Where pi-carry keeps what node compiled of it between its starts:
 * the folder no fenced command can write, and nowhere for a start
 * that names a place of its own, runs inside a session's fence, or
 * has no such folder.
 */

import { chmodSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import {
	compiledKeptIn,
	keepCompiled,
	runtimeFolder,
} from "../../../../lib/internal/carry/compiled-kept.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";

const KEPT = "/run/user/1000/pi-compile/node";

describe("the folder a start of pi-carry looks for", () => {
	const scratch = scratchFolder("compiled-kept-");

	/** A login's runtime folder as a machine keeps one: its own, and private. */
	function login(): string {
		const runtime = join(scratch(), "runtime");
		mkdirSync(runtime);
		chmodSync(runtime, 0o700);
		return runtime;
	}

	it("is every pi's node's folder in the login's runtime folder", () => {
		const runtime = login();
		const env = { XDG_RUNTIME_DIR: runtime, HOME: "/home/someone" };

		const kept = join(runtime, "pi-compile", "node");

		expect(runtimeFolder(env, "linux", runtime)).toBe(kept);
		expect(
			compiledKeptIn(["arrive"], env, () =>
				runtimeFolder(env, "linux", runtime),
			),
		).toBe(kept);
	});

	it.each([
		["its starter names no runtime folder", {}],
		["its starter names another's", { XDG_RUNTIME_DIR: "/run/user/0" }],
	])("is none, and never pi's state, where %s", (_what, named) => {
		const state = join(scratch(), "state");
		const env = { ...named, XDG_STATE_HOME: state, HOME: "/home/someone" };

		expect(runtimeFolder(env, "linux", login())).toBeUndefined();
		expect(compiledKeptIn(["arrive"], env)).toBeUndefined();
	});

	it("is none off Linux", () => {
		const runtime = login();
		const env = { XDG_RUNTIME_DIR: runtime, HOME: "/home/someone" };

		expect(runtimeFolder(env, "darwin", runtime)).toBeUndefined();
	});
});

describe("the few lines every caller of pi-carry names", () => {
	const shim = readFileSync(
		fileURLToPath(new URL("../../../../scripts/pi-carry.ts", import.meta.url)),
		"utf8",
	);

	it("load the program only after the cache is on, which an import at their top would not", () => {
		const on = shim.indexOf("keepCompiled(");
		const loads = shim.indexOf('await import("./pi-carry-run.ts")');

		expect(on).toBeGreaterThan(-1);
		expect(loads).toBeGreaterThan(on);
	});

	it("import nothing else first but node's own switch and where the cache is kept", () => {
		const imported = [...shim.matchAll(/^import .* from "([^"]+)";$/gm)].map(
			(found) => found[1],
		);

		expect(imported).toEqual([
			"node:module",
			"../lib/internal/carry/compiled-kept.ts",
		]);
	});
});

describe("where a start of pi-carry keeps its compiled code", () => {
	it.each([
		["an arrival", ["arrive", "QEST-1", "--from", "kestrel"]],
		["a launcher's question", ["begins", "--session", "one"]],
		["a carry of the rest", ["QEST-1", "--to", "osprey"]],
		["a start asked nothing", []],
	])("is the folder it looked for, for %s", (_what, words) => {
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
	])("goes on where %s", (_what, through) => {
		expect(() =>
			keepCompiled(["arrive"], { env: {}, ...through }),
		).not.toThrow();
	});
});
