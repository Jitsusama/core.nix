/**
 * The lint rules stay on: the rules Biome's config turns off only fall.
 *
 * `pnpm lint` faults what `biome.jsonc` has it fault, so a change that
 * turns a rule off there passes the lint it turned down, and so does
 * the code it then lets in. On 15 December a change that turned a rule
 * off, and one that dropped the preset that runs every rule, each
 * passed the merge gate whole. So each rule the config turns off, or
 * lowers beneath the level the preset gives it, for every file or
 * for some, is a line of `lint-rules-off.txt`, and the list only
 * shrinks: merge-gate.sh runs main's copy of this over every change
 * it merges, and refuses a change whose list holds a line main's
 * doesn't.
 *
 * A line never comes, then, and three changes that mean no harm are
 * new lines all the same: a rule raised part of the way (`off` to
 * `warn`), an override's files narrowed, and a rule a newer Biome
 * renames. The first two go the whole way instead, to `on` or to no
 * override. What must come comes in two changes: one that has
 * merge-gate.sh let that line through, which whoever reads it sees
 * for what it is, then the one that brings it.
 *
 * Beside the list it holds what no line can. Every setting in the
 * config is one this rule names: held whole at a value written here,
 * the linter's rules and domains, which the list holds, or an
 * override that sets rules for some files and nothing else. So a
 * change can't turn the linter or the formatter off, drop the preset
 * that runs every rule or the plugin, narrow the files Biome reads,
 * take settings from elsewhere, or set a key this rule doesn't know.
 * And the package has this one config and no other.
 *
 * A setting held here changes in two changes, then: one that has this
 * rule allow the new value beside the old, which whoever reads it
 * sees for what it is, and then the one that changes the setting.
 *
 * What it doesn't hold, each a reader's to weigh: the level the
 * preset gives a rule, which for many is a warning or a note that
 * fails no lint; a rule raised above that level, to `error`, which a
 * change can take back down to it; a rule's options, which can ask
 * less of the code with the rule still on; what the plugin's own
 * file says; the Biome the lock pins, an older one having fewer
 * rules; and the ignore file, by which Biome passes over what git
 * still keeps.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The one config Biome reads here. */
const CONFIG = "biome.jsonc";

/** The shrink-only list of rules the config turns off or lowers. */
const LIST = join(import.meta.dirname, "lint-rules-off.txt");

/** The names Biome reads a config by, at a package's top or in a folder. */
const CONFIG_NAME = /(?:^|\/)\.?biome\.jsonc?$/;

/** The walk of the package's files gets the time the gate's rules do. */
const WALK = { timeout: 300_000 };

/** How a setting comes to be allowed, said in each refusal. */
const FIRST =
	"first land a change that has this rule allow it, then the change that sets it";

/**
 * The settings held whole, each by its path beside every value it may
 * hold, as JSON writes the value.
 */
const HELD: Record<string, string[]> = {
	vcs: ['{"enabled":true,"clientKind":"git","useIgnoreFile":true}'],
	files: ['{"ignoreUnknown":false}'],
	plugins: ['["./lib/internal/files/recursive-delete.grit"]'],
	formatter: ['{"enabled":true,"indentStyle":"tab"}'],
	"linter.enabled": ["true"],
	"linter.rules.preset": ['"all"'],
	javascript: ['{"formatter":{"quoteStyle":"double"}}'],
	assist: ['{"enabled":true,"actions":{"source":{"organizeImports":"on"}}}'],
};

/** The keys the config may hold beside those: the rest is refused. */
const BESIDE = ["$schema", "linter", "overrides"];

/** The keys the linter may hold: what is on, and what the list holds. */
const LINTER = ["enabled", "domains", "rules"];

/**
 * The levels that keep a rule where the preset has it or above: `on`
 * is the preset's own, and `error` is above it. Any other is a line.
 */
const KEPT = ["error", "on"];

/** The one setting of a domain that runs its rules: any other is a line. */
const RUNS = "all";

/** Where a rule set for every file is listed. */
const EVERYWHERE = "all";

/** What a config's text may hold: a tab, a line's end and plain ASCII. */
const PLAIN = /^[\t\n\x20-\x7e]*$/;

/** A string of a JSONC text, or a comment of it, or a comma that trails. */
const PIECE = /"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\/|,(?=\s*[}\]])/g;

/** A JSONC `text` as the JSON it holds, past comments and trailing commas. */
function plain(text: string): string {
	const commentless = text.replace(PIECE, (piece) =>
		piece.startsWith("/") ? "" : piece,
	);
	return commentless.replace(PIECE, (piece) =>
		piece.startsWith(",") ? "" : piece,
	);
}

/**
 * What stops a config's `text` being read one way, each as a line. A
 * key written twice reads as its last to JSON.parse, and which Biome
 * keeps is its own to say; so the text must read back as it is
 * written, key for key, which a second key, an escape or a number
 * JSON writes otherwise doesn't. And it holds plain characters alone:
 * Biome 2.5.15 ends a `//` comment at a bare carriage return, where
 * this reads on to the line's end, so a setting written after one
 * would be Biome's to read and hidden here.
 */
function readTwoWays(text: string): string[] {
	if (!PLAIN.test(text)) {
		return [
			`${CONFIG} holds a character that is no tab, line's end or plain ASCII, a comment's included, which Biome may read as ending a comment or a line where this rule doesn't: take it out`,
		];
	}
	if (text.includes("\\")) {
		return [
			`${CONFIG} holds a backslash, a comment's included, by which a key can be written two ways: write the file without one`,
		];
	}
	const json = plain(text);
	const squeezed = json.replace(/"[^"]*"|\s+/g, (piece) =>
		piece.startsWith('"') ? piece : "",
	);
	let back: string;
	try {
		back = JSON.stringify(JSON.parse(json));
	} catch {
		return [`${CONFIG} isn't JSON past its comments and trailing commas`];
	}
	return back === squeezed
		? []
		: [
				`${CONFIG} doesn't read back as it is written: a key is written twice, or a value in a way JSON writes otherwise`,
			];
}

/** Whether `value` is an object with keys, and not a list. */
function keyed(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** What `config` holds along `path`, a key at a time. */
function at(config: unknown, path: readonly string[]): unknown {
	let found = config;
	for (const key of path) {
		if (!keyed(found)) return undefined;
		found = found[key];
	}
	return found;
}

/** `value` as JSON writes it, or `unset` where there is none. */
const written = (value: unknown): string =>
	value === undefined ? "unset" : JSON.stringify(value);

/** The level a rule, or a group of them, is set to. */
function levelOf(setting: unknown): unknown {
	return keyed(setting) ? setting.level : setting;
}

/** A level as a line of the list writes it: a word bare, any other as JSON. */
const shown = (level: unknown): string =>
	typeof level === "string" ? level : written(level);

/** The line for `name` where its `setting` is beneath the preset's, or none. */
function line(where: string, name: string, setting: unknown): string[] {
	const level = levelOf(setting);
	return typeof level === "string" && KEPT.includes(level)
		? []
		: [`${where} ${name} ${shown(level)}`];
}

/**
 * The `rules` set beneath the preset's level, each as its line of the
 * list: where it holds, its group and name, and its level. A group set
 * whole is a line of its own, and so is a preset an override sets.
 */
function lowered(rules: unknown, where: string): string[] {
	if (!keyed(rules)) return [];
	return Object.entries(rules).flatMap(([group, held]) => {
		if (group === "preset") {
			return where === EVERYWHERE ? [] : [`${where} preset ${shown(held)}`];
		}
		if (!keyed(held)) return line(where, group, held);
		return Object.entries(held).flatMap(([rule, setting]) =>
			line(where, `${group}/${rule}`, setting),
		);
	});
}

/**
 * The overrides of `config`, each with where it holds: its `includes`
 * as JSON writes them, which no two lists share and which is never
 * the bare word a rule set for every file is listed under.
 */
function overrides(config: unknown): [string, Record<string, unknown>][] {
	const listed = at(config, ["overrides"]);
	if (!Array.isArray(listed)) return [];
	return listed.map((override) => {
		const includes = at(override, ["includes"]);
		const where = Array.isArray(includes) ? written(includes) : "nowhere";
		return [where, keyed(override) ? override : { [written(override)]: 0 }];
	});
}

/** Every rule and domain `config` turns off or lowers, as the list's lines. */
function off(config: unknown): string[] {
	const domains = at(config, ["linter", "domains"]);
	const lines = keyed(domains)
		? Object.entries(domains)
				.filter(([, level]) => level !== RUNS)
				.map(
					([domain, level]) =>
						`${EVERYWHERE} domains/${domain} ${shown(level)}`,
				)
		: [];
	lines.push(...lowered(at(config, ["linter", "rules"]), EVERYWHERE));
	for (const [where, override] of overrides(config)) {
		lines.push(...lowered(at(override, ["linter", "rules"]), where));
	}
	return lines.sort();
}

/** What an override sets beside its files and its rules. */
function strays(override: Record<string, unknown>): string[] {
	const beside = Object.keys(override).filter(
		(key) => key !== "includes" && key !== "linter",
	);
	const linter = override.linter;
	const within = keyed(linter)
		? Object.keys(linter).filter((key) => key !== "rules")
		: [];
	return [...beside, ...within.map((key) => `linter.${key}`)];
}

/**
 * What `config` loosens that no line of the list can hold, each as a
 * line saying what is wrong.
 */
function loosened(config: unknown): string[] {
	const tops = Object.keys(HELD).map((path) => path.split(".")[0]);
	const known = [...tops, ...BESIDE];
	const linter = at(config, ["linter"]);
	return [
		...Object.entries(HELD)
			.filter(
				([path, may]) => !may.includes(written(at(config, path.split(".")))),
			)
			.map(([path, may]) => `${path} is no longer ${may.join(" or ")}`),
		...Object.keys(keyed(config) ? config : {})
			.filter((key) => !known.includes(key))
			.map((key) => `${key} is set, which this rule doesn't know: ${FIRST}`),
		...Object.keys(keyed(linter) ? linter : {})
			.filter((key) => !LINTER.includes(key))
			.map(
				(key) => `linter.${key} is set, which this rule doesn't know: ${FIRST}`,
			),
		...overrides(config).flatMap(([where, override]) =>
			strays(override).map(
				(key) => `the override for ${where} sets ${key}, which no line holds`,
			),
		),
	];
}

/** The package's config as it is written. */
const text = (): string => readFileSync(join(ROOT, CONFIG), "utf8");

/**
 * The package's config, read as the JSON it holds; one that isn't JSON
 * reads as nothing, and `readTwoWays` says so.
 */
function config(): unknown {
	try {
		return JSON.parse(plain(text()));
	} catch {
		return undefined;
	}
}

/** The Biome configs among `files`, at the package's top or in a folder. */
const configs = (files: string[]): string[] =>
	files.filter((file) => CONFIG_NAME.test(file));

/**
 * The list's lines that aren't comments or blank. A tree with no list
 * has nothing listed, so what its config turns off is named rather
 * than a file that couldn't be read.
 */
function listed(): string[] {
	const lines = existsSync(LIST) ? readFileSync(LIST, "utf8") : "";
	return lines
		.split("\n")
		.map((each) => each.trim())
		.filter((each) => each !== "" && !each.startsWith("#"));
}

/** A config holding every held setting, and `rules` beside the preset. */
function whole(rules: Record<string, unknown> = {}): Record<string, unknown> {
	const made: Record<string, unknown> = { linter: { rules: { ...rules } } };
	for (const [path, may] of Object.entries(HELD)) {
		set(made, path.split("."), JSON.parse(may[0] ?? "null"));
	}
	return made;
}

/** Puts `value` in `config` along `path`; `undefined` takes the key out. */
function set(config: unknown, path: readonly string[], value: unknown): void {
	const holder = at(config, path.slice(0, -1));
	const key = path.at(-1);
	if (!keyed(holder) || key === undefined) return;
	if (value === undefined) delete holder[key];
	else holder[key] = value;
}

/** `whole()` with `value` along `path`, and what the rule finds in it. */
function finds(path: string, value: unknown): string {
	const made = whole();
	set(made, path.split("."), value);
	return loosened(made).join("\n");
}

describe("the lint rules", () => {
	it("stay on but for those the list names, which only fall", () => {
		const now = off(config());
		const waiting = listed();
		const unlisted = now.filter((each) => !waiting.includes(each));
		const gone = waiting.filter((each) => !now.includes(each));

		expect(
			unlisted,
			`${CONFIG} turns off or lowers a rule tests/package/code/lint-rules-off.txt doesn't name. Turn it back on and fix what it faults; the list takes no new line, so one that must come (a rule a newer Biome renames, say) takes a change to scripts/merge-gate.sh first, as this rule's header says:\n${unlisted.join("\n")}`,
		).toEqual([]);
		expect(
			gone,
			`tests/package/code/lint-rules-off.txt names a rule ${CONFIG} no longer turns off or lowers. Take its line off, so it stays on:\n${gone.join("\n")}`,
		).toEqual([]);
	});

	it("run whole: every setting one this rule holds, read one way", () => {
		const unread = readTwoWays(text());
		const found = unread.length > 0 ? unread : loosened(config());

		expect(
			found,
			`${CONFIG} loosens the lint. Put each setting back; where one must change, ${FIRST}:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it("run by this one config, and no other in the package", WALK, () => {
		const found = configs(packageFiles(ROOT));

		expect(
			found,
			`the package holds a Biome config beside ${CONFIG}, which rules its folder's files in its own way. Take it out, and set what it sets as an override in ${CONFIG}`,
		).toEqual([CONFIG]);
	});

	it("find a second config by each name Biome reads one by, at any depth", () => {
		const others = ["biome.json", ".biome.jsonc", "lib/a/biome.jsonc"];
		const none = ["lib/biome.ts", "docs/biome.jsonc.md", "lib/xbiome.json"];

		expect(configs([CONFIG, ...others, ...none])).toEqual([CONFIG, ...others]);
	});

	it("read a config past its comments and trailing commas", () => {
		const jsonc = '{\n\t// why\n\t"a": "x // y", /* b */ "c": [1, 2,],\n}\n';

		expect(JSON.parse(plain(jsonc))).toEqual({ a: "x // y", c: [1, 2] });
		expect(readTwoWays(jsonc)).toEqual([]);
	});

	// JSON.parse keeps the last of a key written twice, and no case here
	// says Biome does: a config that could be read two ways is read neither.
	it("refuse a config that reads two ways", () => {
		const twice = '{ "linter": { "enabled": false }, "linter": {} }';

		expect(readTwoWays(twice).join("\n")).toContain("doesn't read back");
		expect(readTwoWays('{ "a": 1.0 }').join("\n")).toContain(
			"doesn't read back",
		);
		expect(readTwoWays('{ "lint\\u0065r": {} }').join("\n")).toContain(
			"holds a backslash",
		);
		expect(readTwoWays("{ nope }").join("\n")).toContain("isn't JSON");
	});

	// Biome ends a comment at a bare carriage return, so the setting after
	// it is one Biome reads and a reader of lines doesn't.
	it("refuse a config holding more than plain characters", () => {
		const hidden = '{\n\t// why\r"linter": { "enabled": false }\n}\n';

		expect(readTwoWays(hidden).join("\n")).toContain("no tab, line's end");
		expect(readTwoWays('{ "a": "\u2028" }').join("\n")).toContain(
			"no tab, line's end",
		);
		expect(readTwoWays('{\n\t"a": "~ "\n}\n')).toEqual([]);
	});

	it("name each rule turned off or lowered, and where", () => {
		const read = {
			linter: {
				domains: { react: "none", test: "all", vue: "recommended" },
				rules: {
					preset: "all",
					style: {
						noTernary: "off",
						useConst: "error",
						useAwait: { options: {} },
						recommended: false,
					},
					nursery: "off",
					security: "on",
					suspicious: { noConsole: { level: "warn", options: {} } },
				},
			},
			overrides: [
				{
					includes: ["scripts/**", "!scripts/x.ts"],
					linter: {
						rules: { preset: "none", suspicious: { noAlert: "info" } },
					},
				},
			],
		};

		expect(off(read)).toEqual([
			'["scripts/**","!scripts/x.ts"] preset none',
			'["scripts/**","!scripts/x.ts"] suspicious/noAlert info',
			"all domains/react none",
			"all domains/vue recommended",
			"all nursery off",
			"all style/noTernary off",
			"all style/recommended false",
			"all style/useAwait unset",
			"all suspicious/noConsole warn",
		]);
	});

	// An override may name its files `all`, the word a rule set for every
	// file is listed under, and its lines are its own all the same.
	it("list an override's rules apart from those set for every file", () => {
		const rules = { preset: "none", style: { noTernary: "off" } };
		const read = { overrides: [{ includes: ["all"], linter: { rules } }] };

		expect(off(read)).toEqual([
			'["all"] preset none',
			'["all"] style/noTernary off',
		]);
	});

	it("let a config through that holds each setting, and rules beside them", () => {
		expect(loosened(whole())).toEqual([]);
		expect(loosened(whole({ style: { noTernary: "off" } }))).toEqual([]);
		expect(finds("$schema", "https://example.test/schema.json")).toBe("");
		expect(finds("linter.domains", { react: "none" })).toBe("");
		expect(
			finds("overrides", [{ includes: ["lib/**"], linter: { rules: {} } }]),
		).toBe("");
	});

	// A list tried by one of its names holds the others to nothing: a name
	// mistyped or dropped from it would fail no case.
	it("find each setting it holds, changed or taken out", () => {
		for (const [path, may] of Object.entries(HELD)) {
			const said = `${path} is no longer ${may.join(" or ")}`;

			expect(finds(path, "held no more"), path).toContain(said);
			expect(finds(path, undefined), path).toContain(said);
		}
	});

	it("refuse a setting it doesn't know, at the top or in the linter", () => {
		expect(finds("extends", ["./loose.jsonc"])).toContain(
			"extends is set, which this rule doesn't know",
		);
		expect(finds("root", false)).toContain("root is set");
		expect(finds("linter.includes", ["lib/**"])).toContain(
			"linter.includes is set, which this rule doesn't know",
		);
	});

	it("refuse an override that sets more than rules for its files", () => {
		const overridden = (override: unknown): string =>
			finds("overrides", [override]);

		expect(
			overridden({ includes: ["lib/**"], linter: { enabled: false } }),
		).toContain('the override for ["lib/**"] sets linter.enabled');
		expect(
			overridden({ includes: ["lib/**"], formatter: { enabled: false } }),
		).toContain('the override for ["lib/**"] sets formatter');
		expect(overridden({ linter: { rules: {} }, plugins: [] })).toContain(
			"the override for nowhere sets plugins",
		);
	});
});
