import { writeFileSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	loadPackageConfig,
	loadPackageConfigSync,
} from "../../../../lib/internal/config/loader.ts";
import {
	LATE_MS,
	type LateWriter,
	lateWriter,
} from "../../../support/late-writer.ts";

describe("loadPackageConfig", () => {
	let dir: string;
	const writers: LateWriter[] = [];

	beforeEach(async () => {
		dir = await mkdtemp(join(tmpdir(), "pkg-config-"));
	});

	afterEach(async () => {
		for (const writer of writers.splice(0)) writer.stop();
		await rm(dir, { recursive: true, force: true });
	});

	it("treats a missing file as an empty config", async () => {
		const path = join(dir, "config.json");
		const result = await loadPackageConfig(path);
		expect(result).toEqual({
			ok: true,
			path,
			config: { version: 1, sections: {} },
		});
	});

	it("reads a well-formed envelope", async () => {
		const path = join(dir, "config.json");
		const sections = { "quest-workflow": { questsRoot: "/tmp/q" } };
		await writeFile(path, JSON.stringify({ version: 1, sections }), "utf8");
		const result = await loadPackageConfig(path);
		expect(result).toEqual({
			ok: true,
			path,
			config: { version: 1, sections },
		});
	});

	it("names the root's keys that nothing reads and what each holds, beside what it read", async () => {
		const path = join(dir, "config.json");
		const sections = { "quest-workflow": { questsRoot: "/tmp/q" } };
		await writeFile(
			path,
			JSON.stringify({
				review: { merge: {} },
				version: 1,
				sections,
				Sections: {},
			}),
			"utf8",
		);

		expect(await loadPackageConfig(path)).toEqual({
			ok: true,
			path,
			config: { version: 1, sections },
			strays: ["review", "Sections"],
			strayValues: { review: { merge: {} }, Sections: {} },
		});
	});

	it("fails on malformed JSON", async () => {
		const path = join(dir, "config.json");
		await writeFile(path, "{ not json", "utf8");
		const result = await loadPackageConfig(path);
		expect(result).toMatchObject({ ok: false });
		if (result.ok) throw new Error("expected failure");
		expect(result.path).toBe(path);
		expect(result.error).toMatch(/pars/i);
	});

	it("fails when the root is not an object", async () => {
		const path = join(dir, "config.json");
		await writeFile(path, JSON.stringify([1, 2, 3]), "utf8");
		const result = await loadPackageConfig(path);
		expect(result).toMatchObject({ ok: false });
		if (result.ok) throw new Error("expected failure");
		expect(result.error).toMatch(/object/i);
	});

	it("fails when sections is not an object", async () => {
		const path = join(dir, "config.json");
		await writeFile(path, JSON.stringify({ version: 1, sections: 7 }), "utf8");
		const result = await loadPackageConfig(path);
		expect(result).toMatchObject({ ok: false });
		if (result.ok) throw new Error("expected failure");
		expect(result.error).toMatch(/sections/i);
	});

	// The fence reads the file in one step, and a second reader that
	// parted from the first would settle a file two ways.
	it.each([
		["no file", undefined],
		["an envelope", JSON.stringify({ sections: { some: { key: 1 } } })],
		["a key beside the sections", JSON.stringify({ some: 1, sections: {} })],
		["malformed JSON", "{ not json"],
		["a root that is no object", "[1]"],
		["sections that are no object", JSON.stringify({ sections: 7 })],
	])("is read the same at once, for %s", async (_what, text) => {
		const path = join(dir, "config.json");
		if (text !== undefined) await writeFile(path, text, "utf8");

		expect(loadPackageConfigSync(path)).toEqual(await loadPackageConfig(path));
	});

	// What refuses to run on a config it can't read says how it failed,
	// so whoever mends it knows whether to open, to rewrite or to
	// reshape the file.
	it.each([
		["a file of no bytes", "", "empty"],
		["a file of blanks alone", " \n", "empty"],
		["malformed JSON", "{ not json", "parse"],
		["a root that is no object", "[1]", "envelope"],
		["a version that is text", JSON.stringify({ version: "1" }), "envelope"],
		["sections that are no object", '{"sections":7}', "envelope"],
	] as const)("says how it failed on %s", (_what, text, how) => {
		const path = join(dir, "config.json");
		writeFileSync(path, text);

		expect(loadPackageConfigSync(path)).toMatchObject({ ok: false, how });
	});

	// Its words are said where a model reads them, and a config may
	// hold a command's words: JSON's own parser quotes the file where
	// it gave up. Where it names no place of its own, the words say
	// who finds one and how, and a place a short file spells, which
	// the parser quotes whole, is never taken for the parser's. A
	// file cut short, as a write that died leaves it, is given its
	// end as the place, or said to end early where the parser names
	// none: Node 24 names none where it ends at a value's place.
	const NO_PLACE =
		", at a place its parser doesn't name; a JSON reader's words would quote the file, so finding it is for the person to do";
	it.each([
		["a word where a value goes", '{"sections": kestrel print-key', NO_PLACE],
		["a bare word alone", "sk-osprey", NO_PLACE],
		["a comma before the end", '{"skiff": 1,}', ", by line 1 column 13"],
		["a place the file's own text spells", "(line 7 column 3)", NO_PLACE],
		[
			"a file cut short inside an object",
			'{"skiff": {',
			", by line 1 column 12",
		],
		[
			"a file cut short where a value goes",
			'{"skiff":',
			", since the file ends before its JSON does",
		],
	] as const)(
		"says a file that isn't JSON without quoting it, on %s",
		(_what, text, where) => {
			const path = join(dir, "config.json");
			writeFileSync(path, text);

			expect(loadPackageConfigSync(path)).toMatchObject({
				ok: false,
				error: `Could not parse package config at ${path}: it isn't JSON${where}`,
			});
		},
	);

	it("says a file it can't open failed at the read, with the system's code", () => {
		const path = join(dir, "osprey", "config.json");
		writeFileSync(join(dir, "osprey"), "a file where a folder goes");

		expect(loadPackageConfigSync(path)).toMatchObject({
			ok: false,
			how: "read",
			code: "ENOTDIR",
		});
	});

	// A folder opens, and reads as nothing a config is: it is said as
	// what it is, not as a file the system wouldn't open.
	it("says a folder where the file goes isn't a plain file, at once as well", async () => {
		const atOnce = loadPackageConfigSync(dir);

		expect(atOnce).toEqual({
			ok: false,
			path: dir,
			error: `Could not read package config at ${dir}: it isn't a plain file`,
			how: "kind",
		});
		expect(await loadPackageConfig(dir)).toEqual(atOnce);
	});

	// A pipe has no end until its writer closes it, and a command that
	// may write where a config is read can lay one: a reader that waited
	// on it would hang every session that reads the config.
	it("says a pipe where the file goes isn't a plain file, waiting on no writer", async () => {
		const path = join(dir, "config.json");
		writers.push(lateWriter(path, JSON.stringify({ sections: {} })));
		const started = performance.now();

		const atOnce = loadPackageConfigSync(path);
		const inTime = await loadPackageConfig(path);
		const tookMs = performance.now() - started;

		expect(atOnce).toEqual({
			ok: false,
			path,
			error: `Could not read package config at ${path}: it isn't a plain file`,
			how: "kind",
		});
		expect(inTime).toEqual(atOnce);
		expect(tookMs, "neither read may wait for the pipe's writer").toBeLessThan(
			LATE_MS / 2,
		);
	});
});
