/**
 * The type check stays strict: its settings only tighten.
 *
 * `pnpm typecheck` passes whatever `tsconfig.json` lets through, so a
 * change that loosens a setting there passes the check it loosened. On
 * 15 December a change that turned `noUncheckedIndexedAccess` off
 * passed the merge gate whole. So what the type check is held to is
 * written here, and merge-gate.sh runs main's copy of this over every
 * change it merges. Every setting in the file is one this rule names:
 * held at a value written here, a flag that tightens the check, or
 * one said below to be left free. A change can turn a tightening flag
 * on, and can't turn a held one off, set one this rule doesn't know,
 * take files out of what is checked, hand the settings to another
 * file, or have `pnpm typecheck` run something else.
 *
 * A setting held here changes in two changes, then: one that has this
 * rule allow the new value beside the old, which whoever reads it
 * sees for what it is, and then the one that changes the setting. A
 * setting this rule doesn't know comes the same way.
 *
 * What this doesn't hold, each a reader's to weigh: `paths`, by which
 * a module's types can be swapped for looser ones; the TypeScript the
 * lock pins; pnpm's own settings, by which a script can be run
 * otherwise; and scripts/lent-check-run.sh, which runs `pnpm
 * typecheck` and of which the gate runs the head's own copy.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** How a setting comes to be allowed, said in each refusal. */
const FIRST =
	"first land a change that has this rule allow it, then the change that sets it";

/**
 * The settings the type check runs with, each beside every value it
 * may hold, as tsconfig.json writes the value.
 */
const HELD: Record<string, string[]> = {
	target: ['"ES2022"'],
	module: ['"ESNext"'],
	moduleResolution: ['"Bundler"'],
	allowImportingTsExtensions: ["true"],
	noEmit: ["true"],
	strict: ["true"],
	noImplicitOverride: ["true"],
	noImplicitReturns: ["true"],
	noFallthroughCasesInSwitch: ["true"],
	noUncheckedIndexedAccess: ["true"],
	noUnusedLocals: ["true"],
	noUnusedParameters: ["true"],
	skipLibCheck: ["true"],
	esModuleInterop: ["true"],
	isolatedModules: ["true"],
	erasableSyntaxOnly: ["true"],
	resolveJsonModule: ["true"],
	allowJs: ["true"],
	checkJs: ["true"],
	types: ['["node"]'],
};

/**
 * The flags a change may add, each at the one value that tightens the
 * check: the parts of `strict`, on by it unless turned off by name,
 * and the checks `strict` leaves off.
 */
const TIGHTER: Record<string, string> = {
	alwaysStrict: "true",
	noImplicitAny: "true",
	noImplicitThis: "true",
	strictBindCallApply: "true",
	strictBuiltinIteratorReturn: "true",
	strictFunctionTypes: "true",
	strictNullChecks: "true",
	strictPropertyInitialization: "true",
	useUnknownInCatchVariables: "true",
	exactOptionalPropertyTypes: "true",
	noPropertyAccessFromIndexSignature: "true",
	noUncheckedSideEffectImports: "true",
	forceConsistentCasingInFileNames: "true",
	verbatimModuleSyntax: "true",
	allowUnreachableCode: "false",
	allowUnusedLabels: "false",
};

/** The settings left free: the header says what each lets through. */
const FREE = ["paths"];

/** The keys the file may hold beside its settings: the files checked. */
const BESIDE = ["compilerOptions", "include", "exclude"];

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

/** What `pnpm typecheck` may run: the root's tsconfig.json, and no other. */
const TYPECHECK = ["tsc --noEmit"];

/** The scripts pnpm can run around `typecheck`, which stay unset. */
const AROUND = ["pretypecheck", "posttypecheck"];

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

/** `value` as the file writes it, or `unset` where it holds none. */
const written = (value: unknown): string =>
	value === undefined ? "unset" : JSON.stringify(value);

/**
 * The `keys` that `text` writes other than once, each as a line. Which
 * of two tsc keeps is its own to say, so a key written twice is read
 * as neither. One of these names written as a key under `paths` counts
 * too: write that entry another way.
 */
function writtenTwice(text: string, keys: string[]): string[] {
	return keys.flatMap((key) => {
		const times = text
			.split(`"${key}"`)
			.slice(1)
			.filter((after) => /^\s*:/.test(after)).length;
		return times === 1
			? []
			: [`"${key}" is written ${times} times, so the file reads two ways`];
	});
}

/**
 * What loosens the type check in a tsconfig.json's `text`, each as a
 * line saying what is wrong. The file is read as plain JSON with no
 * escape in it, which is how it is written, so that what is read here
 * is what tsc reads.
 */
function loosened(text: string): string[] {
	if (text.includes("\\")) {
		return [
			"tsconfig.json holds a backslash, by which a key can be written " +
				"two ways: write each key and value plainly",
		];
	}
	let config: Settings;
	try {
		config = settings(JSON.parse(text));
	} catch {
		return [
			"tsconfig.json isn't plain JSON, so its settings can't be read: " +
				"take the comment or the trailing comma out",
		];
	}
	const options = settings(config.compilerOptions);
	const include = strings(config.include);
	const known = [...Object.keys(HELD), ...Object.keys(TIGHTER), ...FREE];
	return [
		...writtenTwice(text, [...Object.keys(config), ...Object.keys(options)]),
		...Object.entries(HELD)
			.filter(([name, may]) => !may.includes(written(options[name])))
			.map(
				([name, may]) =>
					`compilerOptions.${name} is no longer ${may.join(" or ")}`,
			),
		...Object.entries(TIGHTER)
			.filter(
				([flag, only]) => ![only, "unset"].includes(written(options[flag])),
			)
			.map(
				([flag, only]) =>
					`compilerOptions.${flag} is ${written(options[flag])}, where only ${only} tightens the check`,
			),
		...Object.keys(options)
			.filter((name) => !known.includes(name))
			.map(
				(name) =>
					`compilerOptions.${name} is set, which this rule doesn't know: ${FIRST}`,
			),
		...Object.keys(config)
			.filter((key) => !BESIDE.includes(key))
			.map((key) => `"${key}" is set, which this rule doesn't know: ${FIRST}`),
		...INCLUDED.filter((glob) => !include.includes(glob)).map(
			(glob) => `include no longer holds "${glob}"`,
		),
		...strings(config.exclude)
			.filter((folder) => !EXCLUDED.includes(folder))
			.map((folder) => `exclude holds "${folder}", which main's doesn't`),
		...(Array.isArray(config.exclude) ? [] : ["exclude is no longer a list"]),
	];
}

/**
 * What has `pnpm typecheck` run other than the type check in a
 * package.json's `text`, each as a line. pnpm reads the file as this
 * does, so a key written twice reads the same to both.
 */
function rerouted(text: string): string[] {
	const scripts = settings(settings(JSON.parse(text)).scripts);
	const runs = scripts.typecheck;
	return [
		...(typeof runs === "string" && TYPECHECK.includes(runs)
			? []
			: [`scripts.typecheck is no longer ${TYPECHECK.join(" or ")}`]),
		...AROUND.filter((name) => name in scripts).map(
			(name) => `scripts.${name} is set, which pnpm can run beside the check`,
		),
	];
}

/** A tsconfig.json holding `options`, and what the rule holds beside them. */
function tsconfig(options: Settings, beside: Settings = {}): string {
	const held = Object.entries(HELD).map(([name, may]) => [
		name,
		JSON.parse(may[0] ?? "null"),
	]);
	return JSON.stringify({
		compilerOptions: { ...Object.fromEntries(held), ...options },
		include: INCLUDED,
		exclude: EXCLUDED,
		...beside,
	});
}

/** A package.json whose scripts are `scripts`. */
const scripted = (scripts: Settings): string => JSON.stringify({ scripts });

/** What the rule finds in a tsconfig.json's `text`, as one text. */
const finds = (text: string): string => loosened(text).join("\n");

describe("the type check stays strict", () => {
	it("holds every setting the type check runs with", () => {
		const found = loosened(readFileSync(join(ROOT, "tsconfig.json"), "utf8"));

		expect(
			found,
			"tsconfig.json loosens the type check. Put each setting back; where " +
				`one must change, ${FIRST}:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it("has pnpm typecheck run the type check, on the root's settings", () => {
		const found = rerouted(readFileSync(join(ROOT, "package.json"), "utf8"));

		expect(
			found,
			"package.json no longer has pnpm typecheck run the type check alone. " +
				`Put it back; where it must change, ${FIRST}:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it("lets settings through that hold each, and a flag turned on beside them", () => {
		expect(loosened(tsconfig({}))).toEqual([]);
		expect(loosened(tsconfig({ exactOptionalPropertyTypes: true }))).toEqual(
			[],
		);
		expect(loosened(tsconfig({ strictNullChecks: true }))).toEqual([]);
		expect(loosened(tsconfig({ allowUnusedLabels: false }))).toEqual([]);
		expect(loosened(tsconfig({ paths: { one: ["./two"] } }))).toEqual([]);
		expect(loosened(tsconfig({}, { exclude: ["dist"] }))).toEqual([]);
		expect(
			loosened(tsconfig({}, { include: [...INCLUDED, "more/**/*.ts"] })),
		).toEqual([]);
		expect(
			rerouted(scripted({ typecheck: "tsc --noEmit", test: "x" })),
		).toEqual([]);
	});

	it("finds each way of loosening them", () => {
		expect(finds(tsconfig({ strict: "true" }))).toContain(
			"compilerOptions.strict is no longer true",
		);
		expect(finds(tsconfig({ target: "ES5" }))).toContain(
			'compilerOptions.target is no longer "ES2022"',
		);
		expect(finds(tsconfig({ types: [] }))).toContain(
			'compilerOptions.types is no longer ["node"]',
		);
		expect(finds(tsconfig({}, { extends: "./loose.json" }))).toContain(
			'"extends" is set',
		);
		expect(finds(tsconfig({}, { files: ["one.ts"] }))).toContain(
			'"files" is set',
		);
		expect(finds(tsconfig({}, { exclude: [...EXCLUDED, "lib"] }))).toContain(
			'exclude holds "lib"',
		);
		expect(finds(tsconfig({}, { exclude: "lib" }))).toContain(
			"exclude is no longer a list",
		);
		expect(finds("[]")).toContain("compilerOptions.strict is no longer true");
	});

	// A list tried by one of its names holds the others to nothing: a name
	// mistyped or dropped from it would fail no case.
	it("finds each flag and glob it holds, turned or taken out", () => {
		for (const [name, may] of Object.entries(HELD)) {
			expect(finds(tsconfig({ [name]: "held no more" })), name).toContain(
				`compilerOptions.${name} is no longer ${may.join(" or ")}`,
			);
			expect(finds(tsconfig({ [name]: undefined })), name).toContain(
				`compilerOptions.${name} is no longer ${may.join(" or ")}`,
			);
		}
		for (const [flag, only] of Object.entries(TIGHTER)) {
			const other = only === "true" ? "false" : "true";
			expect(finds(tsconfig({ [flag]: other === "true" })), flag).toContain(
				`compilerOptions.${flag} is ${other}, where only ${only} tightens`,
			);
		}
		for (const glob of INCLUDED) {
			const rest = INCLUDED.filter((each) => each !== glob);
			expect(finds(tsconfig({}, { include: rest })), glob).toContain(
				`include no longer holds "${glob}"`,
			);
		}
	});

	// What the rule names is all a setting may be: a flag it never thought
	// of loosens the check as well as one it did. With no `exclude`, tsc
	// leaves out whatever folder `outDir` names.
	it("refuses a setting it doesn't know, and a file with no exclude", () => {
		expect(finds(tsconfig({ outDir: "lib" }))).toContain(
			"compilerOptions.outDir is set, which this rule doesn't know",
		);
		expect(finds(tsconfig({ noCheck: true }))).toContain(
			"compilerOptions.noCheck is set, which this rule doesn't know",
		);
		expect(finds(tsconfig({}, { compileOnSave: false }))).toContain(
			'"compileOnSave" is set, which this rule doesn\'t know',
		);
		expect(finds(tsconfig({}, { exclude: undefined }))).toContain(
			"exclude is no longer a list",
		);
	});

	// JSON.parse keeps the last of a key written twice, and no case here
	// says tsc does: a file that could be read two ways is read neither.
	it("refuses a key written twice, or written with an escape", () => {
		const held = tsconfig({});
		const twice = `{"compilerOptions":{"noCheck":true},${held.slice(1)}`;
		const within = held.replace(
			'"strict":true',
			'"strict":false,"strict":true',
		);
		const escaped = held.replace(
			'"strict":true',
			'"str\\u0069ct":false,"strict":true',
		);

		expect(within, "the fixture should hold strict twice").not.toBe(held);
		expect(finds(twice)).toContain('"compilerOptions" is written 2 times');
		expect(finds(within)).toContain('"strict" is written 2 times');
		expect(finds(escaped)).toContain("holds a backslash");
	});

	// A comment loosens nothing, so its refusal says what clears it.
	it("says of a file that isn't plain JSON what to take out", () => {
		expect(finds('{ // why\n "compilerOptions": {} }')).toContain(
			"take the comment or the trailing comma out",
		);
	});

	it("finds a typecheck script that runs something else, or beside something", () => {
		expect(rerouted(scripted({ typecheck: "true" })).join("\n")).toContain(
			"scripts.typecheck is no longer tsc --noEmit",
		);
		expect(rerouted(scripted({})).join("\n")).toContain(
			"scripts.typecheck is no longer tsc --noEmit",
		);
		expect(rerouted("{}").join("\n")).toContain("scripts.typecheck");
		for (const name of AROUND) {
			const found = rerouted(
				scripted({ typecheck: "tsc --noEmit", [name]: "x" }),
			);
			expect(found.join("\n"), name).toContain(`scripts.${name} is set`);
		}
	});
});
