/**
 * The type check stays strict: its settings only tighten.
 *
 * `pnpm typecheck` passes whatever `tsconfig.json` lets through, so a
 * change that loosens a setting there passes the check it loosened. On
 * 15 December a change that turned `noUncheckedIndexedAccess` off
 * passed the merge gate whole. So what the type check is held to is
 * written here, and merge-gate.sh runs main's copy of this over every
 * change it merges: a change can turn a further flag on, and can't
 * turn one of these off, take files out of what is checked, hand the
 * settings to another file, or have `pnpm typecheck` run something
 * else.
 *
 * A setting held here changes in two changes, then: one that changes
 * this rule, which whoever reads it sees for what it is, and then the
 * one that changes the setting.
 *
 * What this doesn't hold: `paths` and `types`, by which a module's
 * types can be swapped for looser ones, and the TypeScript the lock
 * pins. Those are a reader's to weigh.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The flags the type check runs with, each on. */
const ON = [
	"strict",
	"noImplicitOverride",
	"noImplicitReturns",
	"noFallthroughCasesInSwitch",
	"noUncheckedIndexedAccess",
	"noUnusedLocals",
	"noUnusedParameters",
	"isolatedModules",
	"erasableSyntaxOnly",
	"allowJs",
	"checkJs",
	"noEmit",
];

/**
 * The flags that loosen the check where they are written `false`: the
 * parts of `strict`, each on by it unless turned off by name.
 */
const NEVER_OFF = [
	"alwaysStrict",
	"noImplicitAny",
	"noImplicitThis",
	"strictBindCallApply",
	"strictBuiltinIteratorReturn",
	"strictFunctionTypes",
	"strictNullChecks",
	"strictPropertyInitialization",
	"useUnknownInCatchVariables",
];

/** The flags that loosen the check where they are written `true`. */
const NEVER_ON = ["noCheck", "allowUnreachableCode", "allowUnusedLabels"];

/** The keys by which the settings, or the files checked, come from elsewhere. */
const NEVER_SET = ["extends", "files", "references"];

/** The globs the type check reads: every one stays. */
const INCLUDED = [
	"extensions/**/*.ts",
	"host/**/*.ts",
	"lib/**/*.ts",
	"lib/**/*.mjs",
	"packs/**/*.ts",
	"tests/**/*.ts",
	"tests/**/*.mjs",
	"tests/**/*.mts",
	"scripts/**/*.ts",
	"*.ts",
];

/** The folders the type check may leave out: none joins them. */
const EXCLUDED = ["node_modules", "dist", ".pi", ".worktrees"];

/** What `pnpm typecheck` runs: the root's tsconfig.json, and no other. */
const TYPECHECK = "tsc --noEmit";

/** A parsed JSON object's own keys and values. */
type Settings = Record<string, unknown>;

/** `value` as an object's keys and values, or none where it isn't one. */
function settings(value: unknown): Settings {
	if (typeof value !== "object" || value === null || Array.isArray(value)) {
		return {};
	}
	return { ...value };
}

/** `value`'s strings, where it is a list. */
function strings(value: unknown): string[] {
	if (!Array.isArray(value)) return [];
	return value.filter((each) => typeof each === "string");
}

/**
 * What loosens the type check in a tsconfig.json's `text`, each as a
 * line saying what to put back. The file is read as plain JSON, which
 * is how it is written: one with comments in it reads as nothing held.
 */
function loosened(text: string): string[] {
	let config: Settings;
	try {
		config = settings(JSON.parse(text));
	} catch {
		return ["tsconfig.json isn't plain JSON, so its settings can't be read"];
	}
	const options = settings(config.compilerOptions);
	const include = strings(config.include);
	return [
		...ON.filter((flag) => options[flag] !== true).map(
			(flag) => `compilerOptions.${flag} is no longer true`,
		),
		...NEVER_OFF.filter((flag) => options[flag] === false).map(
			(flag) =>
				`compilerOptions.${flag} is false, which turns off a part of strict`,
		),
		...NEVER_ON.filter(
			(flag) => options[flag] !== undefined && options[flag] !== false,
		).map((flag) => `compilerOptions.${flag} is set, which loosens the check`),
		...NEVER_SET.filter((key) => key in config).map(
			(key) =>
				`"${key}" is set, so the settings or the files come from elsewhere`,
		),
		...INCLUDED.filter((glob) => !include.includes(glob)).map(
			(glob) => `include no longer holds "${glob}"`,
		),
		...strings(config.exclude)
			.filter((folder) => !EXCLUDED.includes(folder))
			.map((folder) => `exclude holds "${folder}", which main's doesn't`),
		...("exclude" in config && !Array.isArray(config.exclude)
			? ["exclude isn't a list"]
			: []),
	];
}

/** What a package.json's `text` has `pnpm typecheck` run. */
function typecheckOf(text: string): unknown {
	return settings(settings(JSON.parse(text)).scripts).typecheck;
}

/** A tsconfig.json holding `options`, and what the rule holds beside them. */
function tsconfig(options: Settings, beside: Settings = {}): string {
	const on = Object.fromEntries(ON.map((flag) => [flag, true]));
	return JSON.stringify({
		compilerOptions: { ...on, ...options },
		include: INCLUDED,
		exclude: EXCLUDED,
		...beside,
	});
}

describe("the type check stays strict", () => {
	it("holds every setting the type check runs with", () => {
		const found = loosened(readFileSync(join(ROOT, "tsconfig.json"), "utf8"));

		expect(
			found,
			"tsconfig.json loosens the type check. Put each setting back; where " +
				`one must change, change this rule first, in a change of its own:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it("has pnpm typecheck run the type check, on the root's settings", () => {
		const script = typecheckOf(
			readFileSync(join(ROOT, "package.json"), "utf8"),
		);

		expect(
			script,
			"package.json's typecheck script is no longer the type check. Put " +
				"it back; where it must change, change this rule first",
		).toBe(TYPECHECK);
	});

	it("lets settings through that hold each, and a flag turned on beside them", () => {
		expect(loosened(tsconfig({}))).toEqual([]);
		expect(loosened(tsconfig({ exactOptionalPropertyTypes: true }))).toEqual(
			[],
		);
		expect(loosened(tsconfig({ strictNullChecks: true }))).toEqual([]);
		expect(loosened(tsconfig({}, { exclude: ["dist"] }))).toEqual([]);
		expect(
			loosened(tsconfig({}, { include: [...INCLUDED, "more/**/*.ts"] })),
		).toEqual([]);
	});

	it("finds each way of loosening them", () => {
		const finds = (text: string): string => loosened(text).join("\n");

		expect(finds(tsconfig({ noUncheckedIndexedAccess: false }))).toContain(
			"compilerOptions.noUncheckedIndexedAccess is no longer true",
		);
		expect(finds(tsconfig({ strict: "true" }))).toContain(
			"compilerOptions.strict is no longer true",
		);
		expect(finds(tsconfig({ strictNullChecks: false }))).toContain(
			"compilerOptions.strictNullChecks is false",
		);
		expect(finds(tsconfig({ noCheck: true }))).toContain(
			"compilerOptions.noCheck is set",
		);
		expect(finds(tsconfig({}, { extends: "./loose.json" }))).toContain(
			'"extends" is set',
		);
		expect(finds(tsconfig({}, { files: ["one.ts"] }))).toContain(
			'"files" is set',
		);
		expect(finds(tsconfig({}, { include: ["lib/**/*.ts"] }))).toContain(
			'include no longer holds "tests/**/*.ts"',
		);
		expect(finds(tsconfig({}, { exclude: [...EXCLUDED, "lib"] }))).toContain(
			'exclude holds "lib"',
		);
		expect(finds(tsconfig({}, { exclude: "lib" }))).toContain(
			"exclude isn't a list",
		);
		expect(finds('{ // loose\n "compilerOptions": {} }')).toContain(
			"isn't plain JSON",
		);
		expect(finds("[]")).toContain("compilerOptions.strict is no longer true");
	});
});
