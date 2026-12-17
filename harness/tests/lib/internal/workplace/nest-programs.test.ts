/**
 * The programs a machine's nest runs are told by its config, since the
 * package holds no program's name. A machine told none has none; one
 * whose config tried to name some and can't be read says how, in fixed
 * words, and its nest runs nothing.
 */

import { describe, expect, it } from "vitest";
import {
	nestProgramOf,
	nestProgramsNamed,
	nestProgramWord,
	settledNestPrograms,
	storeShape,
	whyNoNestPrograms,
} from "../../../../lib/internal/workplace/nest-programs.ts";

const PROGRAMS = [{ bin: "skiff" }, { bin: "run", numbered: "ternPart" }];

/** A store path's hash, as Nix spells one. */
const HASH = "0123456789abcdfghijklmnpqrsvwxyz";

/** What a config settles whose `workplace` section holds `keys`. */
const settledOf = (keys: Record<string, unknown>) =>
	settledNestPrograms({
		ok: true,
		path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
		config: { version: 1, sections: { workplace: keys } },
	});

describe("the nest's programs a machine's config names", () => {
	it("are the programs it names, each by its name in a store path's bin", () => {
		expect(settledOf({ nestPrograms: PROGRAMS })).toEqual({ value: PROGRAMS });
		expect(settledOf({ nestPrograms: [] })).toEqual({ value: [] });
	});

	it("are none where the config names none", () => {
		expect(settledOf({})).toEqual({});
		expect(settledOf({ changeHost: "tideline" })).toEqual({});
	});

	// Each is made into a pattern a store path is held to and said in a
	// refusal a model reads, so a word is a plain name alone.
	it("are unread where one isn't a plain name, names something else or is told twice", () => {
		for (const nestPrograms of [
			"skiff",
			[{}],
			["skiff"],
			[{ bin: "bin/skiff" }],
			[{ bin: "skiff*" }],
			[{ bin: "" }],
			[{ bin: "-skiff" }],
			[{ bin: "skiff", numbered: "tern part" }],
			[{ bin: "skiff", numbered: "" }],
			[{ bin: "skiff", path: "/opt/skiff" }],
			[{ Bin: "skiff" }],
			[{ bin: "skiff" }, { bin: "skiff" }],
			Array.from({ length: 9 }, (_, at) => ({ bin: `skiff${at}` })),
		]) {
			expect(settledOf({ nestPrograms }), JSON.stringify(nestPrograms)).toEqual(
				{
					unread: "shape",
				},
			);
		}
	});

	it("are unread where the key is spelt another way", () => {
		for (const key of [
			"nestprograms",
			"nest_programs",
			"nestProgram",
			"nest",
		]) {
			expect(settledOf({ [key]: PROGRAMS }), key).toEqual({ unread: "shape" });
		}
	});

	it("are unread where the config didn't load", () => {
		expect(
			settledNestPrograms({
				ok: false,
				path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
				how: "parse",
				error: "Unexpected token",
			}),
		).toEqual({ unread: "config" });
	});

	it("say why they went unread in fixed words, with the key and its shape", () => {
		const why = whyNoNestPrograms("shape");
		expect(why).toContain("nestPrograms, spelt so, is");
		expect(why).toContain("at most 8");
		expect(whyNoNestPrograms("config")).toBe(
			"this machine's package config couldn't be read",
		);
	});
});

describe("where a named program lies in the store", () => {
	it("is its name in the bin of any one store path", () => {
		const shape = storeShape({ bin: "skiff" });
		expect(`${HASH}-skiff-1.2/bin/skiff`).toMatch(shape);
		expect(`${HASH}-anything/bin/skiff`).toMatch(shape);
		for (const elsewhere of [
			`${HASH}-skiff-1.2/bin/skiffs`,
			`${HASH}-skiff-1.2/bin/other`,
			`${HASH}-skiff-1.2/libexec/bin/skiff`,
			`${HASH}-skiff-1.2/bin/skiff/more`,
			"skiff-1.2/bin/skiff",
			`x${HASH}-skiff-1.2/bin/skiff`,
		]) {
			expect(elsewhere).not.toMatch(shape);
		}
	});

	it("is held to a store path named by a word and a number, where one is told", () => {
		const shape = storeShape({ bin: "run", numbered: "ternPart" });
		expect(`${HASH}-shoal-ternPart3/bin/run`).toMatch(shape);
		expect(`${HASH}-shoal-ternPart12-debug/bin/run`).toMatch(shape);
		for (const elsewhere of [
			`${HASH}-shoal-checks/bin/run`,
			`${HASH}-shoal-ternPart/bin/run`,
			`${HASH}-shoal-ternPart3/bin/other`,
			`${HASH}-shoal/ternPart3/bin/run`,
		]) {
			expect(elsewhere).not.toMatch(shape);
		}
	});

	it("takes a dot in a name as a dot", () => {
		const shape = storeShape({ bin: "skiff.sh" });
		expect(`${HASH}-skiff/bin/skiff.sh`).toMatch(shape);
		expect(`${HASH}-skiff/bin/skiffxsh`).not.toMatch(shape);
	});
});

describe("the nest's programs as a refusal says them", () => {
	it("are each by name, a numbered one as the bin of a path named so", () => {
		expect(nestProgramsNamed(PROGRAMS)).toBe(
			"only skiff or the run of a store path named ternPart and a number",
		);
		expect(nestProgramsNamed([{ bin: "skiff" }])).toBe("only skiff");
	});

	it("are none where the machine names none it could read, saying the key", () => {
		expect(nestProgramsNamed([])).toBe(
			"no program, since this machine's config names it none that could be read (nestPrograms in its workplace section)",
		);
	});
});

describe("a program as one word of a command", () => {
	it("is read back as the program it was written from", () => {
		for (const program of PROGRAMS) {
			expect(nestProgramOf(nestProgramWord(program))).toEqual(program);
		}
		expect(PROGRAMS.map(nestProgramWord)).toEqual(["skiff", "run@ternPart"]);
	});

	it("names nothing where it isn't a name, or a name and one word", () => {
		for (const word of [
			"",
			"@",
			"skiff@",
			"@tern",
			"a@b@c",
			"bin/skiff",
			"sk*",
		]) {
			expect(nestProgramOf(word), word).toBeUndefined();
		}
	});
});
