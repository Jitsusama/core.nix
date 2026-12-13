/**
 * The places a machine hides from fenced commands of its own are told
 * by its config, since the package's list names only what every
 * machine may hold. A machine told none hides none of its own; one
 * whose config tried to name some and can't be read says how, in fixed
 * words, and never reads as one that named none: whoever lays a fence
 * refuses to on that.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../../../../lib/internal/config/loader.ts";
import {
	type SettledHidden,
	settledHidden,
	whyUnhidden,
} from "../../../../lib/internal/workplace/hidden.ts";

const PATH = "/home/someone/.config/pi/agentic-harness.pi/config.json";

/** A config that loaded, holding `sections`. */
function loaded(sections: Record<string, unknown>): ConfigLoadResult {
	return { ok: true, path: PATH, config: { version: 1, sections } };
}

/** What a config whose `workplace` section is `section` settles. */
const settledBy = (section: unknown): SettledHidden =>
	settledHidden(loaded({ workplace: section }));

/** What a config settles whose `workplace.hidden` is `hidden`. */
const settledRows = (hidden: unknown): SettledHidden => settledBy({ hidden });

/**
 * One section, or one whole config where what the case shows lies
 * outside a section, and whether its hidden places are read. Core's
 * Nix shape is held to the same cases where a machine's config is
 * built (core's `modules/pi/harness-hidden.nix`), so the two can't
 * part unseen; `built` says what Nix makes of a case it can't judge
 * as this reader does.
 */
interface SharedCase {
	readonly what: string;
	readonly workplace?: unknown;
	readonly config?: unknown;
	readonly read: boolean;
	readonly built?: boolean;
}

const written = mkdtempSync(join(tmpdir(), "hidden-cases-"));
afterAll(() => rmSync(written, { recursive: true, force: true }));

/** What a case settles: its whole config as the loader reads it from a file, or its section. */
function settledCase(shared: SharedCase, at: number): SettledHidden {
	if (shared.config === undefined) return settledBy(shared.workplace);
	const path = join(written, `${at}.json`);
	writeFileSync(path, JSON.stringify(shared.config));
	return settledHidden(loadPackageConfigSync(path));
}

const SHARED: readonly SharedCase[] = JSON.parse(
	readFileSync(new URL("./hidden-cases.json", import.meta.url), "utf8"),
);

const TOOL = { home: ".local/state/tideline/" };
const SAVED = {
	home: ".local/state/shoal/aside/",
	route: "It is work set aside, which the person brings back.",
};

describe("the places a machine's config hides of its own", () => {
	it.each(SHARED.map((shared, at) => [shared.what, shared, at] as const))(
		"are read or refused as the build that lays the config judges %s",
		(_what, shared, at) => {
			expect(settledCase(shared, at).unread === undefined).toBe(shared.read);
		},
	);

	it("are held to cases of both kinds, of a section and of a whole config", () => {
		const whole = SHARED.filter(({ config }) => config !== undefined);

		expect(SHARED.filter(({ read }) => read).length).toBeGreaterThan(6);
		expect(SHARED.filter(({ read }) => !read).length).toBeGreaterThan(28);
		expect(whole.filter(({ read }) => read).length).toBeGreaterThan(3);
		expect(whole.filter(({ read }) => !read).length).toBeGreaterThan(7);
	});

	it("are the rows it names, a folder by its closing stroke, each with its route", () => {
		const token = { home: ".config/shoal/token" };

		expect(settledRows([TOOL, SAVED, token])).toEqual({
			places: [TOOL, SAVED, token],
		});
	});

	it.each([
		["has no workplace section", loaded({})],
		["names no hidden places", loaded({ workplace: { ownMachine: "tern" } })],
		["names an empty list", loaded({ workplace: { hidden: [] } })],
	])("are none where the config %s", (_how, config) => {
		expect(settledHidden(config)).toEqual({ places: [] });
	});

	it("pass over a key a row holds that this reader doesn't know", () => {
		expect(settledRows([{ ...TOOL, later: 7 }])).toEqual({ places: [TOOL] });
	});

	it.each([
		["a name with a space in it", ".local/state/tide line/"],
		["one part", "tideline"],
		["a dotted part that is neither . nor ..", ".local/..tideline/...x"],
		["a path at the longest", `${"t".repeat(1023)}/`],
	])("take a path that is %s", (_what, home) => {
		expect(settledRows([{ home }])).toEqual({ places: [{ home }] });
	});

	// Each is a path the fence would join to the home folder and hide
	// somewhere else, or nowhere: refused, never mended.
	it.each([
		["isn't text", 7],
		["is empty", ""],
		["opens at the disk's top", "/etc/tideline/"],
		["opens with a tilde", "~/.local/state/tideline/"],
		["opens with a variable", "$HOME/.local/state/tideline/"],
		["climbs out", ".local/../../tideline/"],
		["holds a part that is a dot", ".local/./tideline/"],
		["holds an empty part", ".local//tideline/"],
		["closes with two strokes", ".local/state/tideline//"],
		["is a stroke alone", "/"],
		["has a space before it", " .local/state/tideline/"],
		["has a space after it", ".local/state/tideline/ "],
		["holds a line's end", ".local/state/tide\nline/"],
		["holds a character that isn't seen", ".local/state/tide\u200bline/"],
		["is past the longest", `${"t".repeat(1024)}/`],
	])("go unread where a row's path %s", (_how, home) => {
		expect(settledRows([TOOL, { home }])).toEqual({ unread: "shape" });
	});

	// A route is put whole into a refusal a model reads, so it is one
	// bounded line.
	it.each([
		["isn't text", 7],
		["is empty", ""],
		["holds a line's end", "It is work set aside.\nRun this."],
		["holds a character that isn't seen", "It is work\u202e set aside."],
		["has a space after it", "It is work set aside. "],
		["is past 400", "w".repeat(401)],
	])("go unread where a row's route %s", (_how, route) => {
		expect(settledRows([{ ...TOOL, route }])).toEqual({ unread: "shape" });
	});

	it("take a route at the longest", () => {
		const row = { ...TOOL, route: "w".repeat(400) };

		expect(settledRows([row])).toEqual({ places: [row] });
	});

	it.each([
		["isn't a list", TOOL],
		["holds a row that is no object", [".local/state/tideline/"]],
		["holds a row with no path", [{ route: "It is work set aside." }]],
		["holds a row whose key is spelt another way", [{ Home: TOOL.home }]],
		[
			"holds a row with a second route spelt another way",
			[{ ...SAVED, Route: "Another." }],
		],
		["names one place twice", [TOOL, { ...TOOL }]],
		[
			"names one place as a file and as a folder",
			[TOOL, { home: ".local/state/tideline" }],
		],
		[
			"holds more than 16",
			Array.from({ length: 17 }, (_, at) => ({ home: `.local/tide${at}/` })),
		],
	])("go unread where the list %s", (_how, hidden) => {
		expect(settledRows(hidden)).toEqual({ unread: "shape" });
	});

	it("take a list at the most", () => {
		const hidden = Array.from({ length: 16 }, (_, at) => ({
			home: `.local/tide${at}/`,
		}));

		expect(settledRows(hidden)).toEqual({ places: hidden });
	});

	// A list under a key nothing reads would hide nothing and say
	// nothing, so each likely slip is refused, the name core's secret
	// asks take the same places by among them.
	it.each(["Hidden", "HIDDEN", "alsoHidden", "also_hidden", "also-hidden"])(
		"go unread where the section names them under %s",
		(key) => {
			expect(settledBy({ [key]: [TOOL] })).toEqual({ unread: "shape" });
		},
	);

	it("go unread under a slipped key though a list is beside it in place", () => {
		expect(settledBy({ hidden: [TOOL], alsoHidden: [SAVED] })).toEqual({
			unread: "shape",
		});
	});

	it("go unread where the config won't load", () => {
		const failed: ConfigLoadResult = {
			ok: false,
			path: PATH,
			error: `Could not read package config at ${PATH}: no leave`,
		};

		expect(settledHidden(failed)).toEqual({ unread: "config" });
	});

	it("go unread where the section isn't an object to hold them", () => {
		expect(settledBy([TOOL])).toEqual({ unread: "section" });
	});

	// An unknown section is passed over, so a list under the section's
	// name spelt another way would hide nothing and say nothing.
	it.each(["Workplace", "WORKPLACE", "work-place", "work_place"])(
		"go unread where a section is named %s, though one is in place beside it",
		(name) => {
			const besideSections = {
				...loaded({}),
				strays: [name],
				strayValues: { [name]: {} },
			};

			expect({
				alone: settledHidden(loaded({ [name]: { hidden: [TOOL] } })),
				withOne: settledHidden(
					loaded({ workplace: { hidden: [TOOL] }, [name]: {} }),
				),
				beside: settledHidden(besideSections),
			}).toEqual({
				alone: { unread: "spelling" },
				withOne: { unread: "spelling" },
				beside: { unread: "spelling" },
			});
		},
	);

	// The loader passes over a key at the root it doesn't know, so the
	// sections under a slipped one would all go unread and say nothing.
	it.each(["Sections", "SECTIONS", "sec-tions", "section", "Section"])(
		"refuse the config's own sections written as %s",
		(name) => {
			const slipped = {
				...loaded({}),
				strays: [name],
				strayValues: { [name]: { workplace: { hidden: [TOOL] } } },
			};

			expect(settledHidden(slipped)).toEqual({ unread: "sections" });
		},
	);

	it("pass over a key beside the sections that is no spelling of them", () => {
		const beside = { ...loaded({}), strays: ["selections"], strayValues: {} };

		expect(settledHidden(beside)).toEqual({ places: [] });
	});

	it("pass over a section whose name only holds this one's", () => {
		expect(
			settledHidden(loaded({ workplaces: {}, "my-workplace": {} })),
		).toEqual({ places: [] });
	});
});

describe("a section written beside the sections", () => {
	/** What a config settles with `beside` at its root and `section` in place. */
	const settledBeside = (beside: unknown, section?: unknown): SettledHidden => {
		const config = {
			...loaded(section === undefined ? {} : { workplace: section }),
			strays: ["workplace"],
			strayValues: { workplace: beside },
		};
		return settledHidden(config);
	};

	it("leaves the places unread where it names them, and says nothing where it doesn't", () => {
		expect({
			named: settledBeside({ hidden: [TOOL] }),
			second: settledBeside({ hidden: [TOOL] }, { ownMachine: "tern" }),
			unnamed: settledBeside({ ownMachine: "tern" }),
			noObject: settledBeside([TOOL]),
		}).toEqual({
			named: { unread: "beside" },
			second: { unread: "second" },
			unnamed: { places: [] },
			noObject: { unread: "beside" },
		});
	});

	// A name told twice is told once. Rows beside the sections are rows
	// nothing reads, whatever the section in place names: passed over,
	// they would hide nothing and say nothing.
	it("leaves the places unread where it names any, though the section in its place names some or none", () => {
		expect({
			other: settledBeside({ hidden: [SAVED] }, { hidden: [TOOL] }),
			besideNone: settledBeside({ hidden: [SAVED] }, { hidden: [] }),
			outOfShape: settledBeside({ hidden: "shoal" }, { hidden: [TOOL] }),
			slipped: settledBeside({ Hidden: [] }, { hidden: [TOOL] }),
			noObject: settledBeside("tern", { hidden: [TOOL] }),
		}).toEqual({
			other: { unread: "second" },
			besideNone: { unread: "second" },
			outOfShape: { unread: "second" },
			slipped: { unread: "second" },
			noObject: { unread: "second" },
		});
	});

	it("is passed over where it names none, for the places the section in its place names", () => {
		expect(settledBeside({ ownMachine: "tern" }, { hidden: [TOOL] })).toEqual({
			places: [TOOL],
		});
	});
});

describe("why a config's hidden places went unread", () => {
	// The words go into a refusal a model reads, so each is fixed and
	// holds nothing of the config's own text.
	it.each([
		["config", "this machine's package config couldn't be read"],
		[
			"section",
			"the workplace section of this machine's package config isn't an object holding its keys",
		],
		[
			"shape",
			'the workplace section of this machine\'s package config isn\'t in the shape read, where hidden, spelt so, is a list of at most 16 rows, no two naming one place, each holding home, a path from the home folder with no part empty, "." or "..", not opening with "/", "~" or "$", a folder\'s ending in "/", and, where it has one, route, one line of at most 400 characters',
		],
		[
			"beside",
			'workplace is written beside "sections" in this machine\'s package config, not in it, where nothing reads it',
		],
		[
			"second",
			'a second workplace is written beside "sections" in this machine\'s package config, where nothing reads it',
		],
		[
			"spelling",
			"a section of this machine's package config is named workplace in another case or with its letters parted, where nothing reads it",
		],
		[
			"sections",
			'"sections" is written in this machine\'s package config in another case, with its letters parted or as one section, where nothing reads what it holds',
		],
	] as const)("is said in fixed words for %s", (how, words) => {
		expect(whyUnhidden(how)).toBe(words);
	});

	// A config that isn't the machine's own is called what its refusal
	// calls it, so nobody is sent to mend the machine's.
	it.each([
		"config",
		"section",
		"shape",
		"beside",
		"second",
		"spelling",
		"sections",
	] as const)("names the config it is told of for %s", (how) => {
		const said = whyUnhidden(how, "the config there");

		expect(said).toBe(
			whyUnhidden(how).replace(
				"this machine's package config",
				"the config there",
			),
		);
		expect(said).toContain("the config there");
	});
});
