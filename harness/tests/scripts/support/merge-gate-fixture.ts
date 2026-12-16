/**
 * What merge-gate.sh judges a change against, as its tests land it on a
 * main: a Biome config, the package.json pinning Biome, vitest's two
 * configs and the plugin they load, and the
 * package's count rules with one script waiting on its suppression, so
 * only a change's own files are judged; this checkout's Biome and
 * vitest, linked where the gate looks for a package's installed tools;
 * and a state folder the gate's Biome reads nested configs under.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	symlinkSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { isRecord } from "../../../lib/internal/record.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");
/** Biome's own launcher, as this checkout installed it. */
export const BIOME = realpathSync(
	join(ROOT, "node_modules", "@biomejs", "biome", "bin", "biome"),
);
/** vitest's own launcher, as this checkout installed it. */
const VITEST = realpathSync(join(ROOT, "node_modules", "vitest", "vitest.mjs"));
/** Where the package rules on code live, here and in the fixture. */
export const CODE_RULES = "tests/package/code";
/** The rules of them that hold settings, and so have no list. */
export const LISTLESS_RULES = [
	"the-type-check-stays-strict.test.ts",
	"the-checks-stay-whole.test.ts",
];
/** The package rules the gate runs, and what they import. */
export const COUNT_RULES = [
	"every-long-file-says-why.test.ts",
	"linters-stay-on.test.ts",
	"tests-stay-on.test.ts",
	"lint-rules-stay-on.test.ts",
	"the-type-check-stays-strict.test.ts",
	"the-checks-stay-whole.test.ts",
	"package-files.ts",
];
/** The long-file rule's list on main: nothing waits. */
export const LONG_LIST = `${CODE_RULES}/long-files-waiting.txt`;
/** The suppression rule's list, whose one line on main is OLD's. */
export const SUPPRESSION_LIST = `${CODE_RULES}/suppressions-waiting.txt`;
/** A script on main that turns shellcheck off once, and waits. */
export const OLD = "scripts/old.sh";
/** A script that turns shellcheck off once. */
export const LOOSE =
	"#!/usr/bin/env bash\n# shellcheck disable=SC2086\necho $1\n";
/** A test file a main holds, with one case that passes. */
export const KEPT_TEST = "tests/kept.test.ts";
/** KEPT_TEST's text, its one case written by `call`, as `it` runs one. */
export const keptTest = (call = "it"): string =>
	`import { expect, it } from "vitest";\n\n${call}("holds", () => {\n\texpect(1).toBe(1);\n});\n`;
/** The skip rule's list on main: nothing waits. */
export const SKIP_LIST = `${CODE_RULES}/skips-waiting.txt`;
/** The suppression list holding `lines`, under its comment. */
export const suppressionList = (...lines: string[]): string =>
	["# Waiting.", ...lines, ""].join("\n");

/** The Biome version this harness pins. */
export const PINNED = biomePin(
	readFileSync(join(ROOT, "package.json"), "utf8"),
);
/** Biome's config as this harness holds it, whole. */
export const CONFIG = readFileSync(join(ROOT, "biome.jsonc"), "utf8");
/** The plugin that config loads, from the package's top. */
export const PLUGIN = "lib/internal/files/recursive-delete.grit";
/** The line of that config whose preset runs every rule. */
export const PRESET = '\t\t\t"preset": "all",\n';
/** The lint rule's list, and what it holds on main: this harness's own. */
export const LINT_LIST = `${CODE_RULES}/lint-rules-off.txt`;
export const LINT_LISTED = readFileSync(join(ROOT, LINT_LIST), "utf8");

/** The line of the config that opens its overrides. */
const OVERRIDES = '\t"overrides": [\n';
/** The files the looser config's override rules: nothing holds them. */
const LOOSE_FILES = '["lib/loose/**"]';

/** An override turning `rule` of `group` off for those files, as Biome formats it. */
const loose = (group: string, rule: string): string =>
	[
		"\t\t{",
		`\t\t\t"includes": ${LOOSE_FILES},`,
		'\t\t\t"linter": {',
		'\t\t\t\t"rules": {',
		`\t\t\t\t\t"${group}": {`,
		`\t\t\t\t\t\t"${rule}": "off"`,
		"\t\t\t\t\t}",
		"\t\t\t\t}",
		"\t\t\t}",
		"\t\t},",
		"",
	].join("\n");

/**
 * A rule the config turns off for every file, found by the list and not
 * named here, so the cases stand whichever rule is turned back on next:
 * its line of the list, the config with that rule on again, and the
 * config with it off once more, in an override of its own.
 */
function turnedOff(): { line: string; on: string; looser: string } {
	for (const line of LINT_LISTED.split("\n")) {
		const [, group, rule] = /^all (\w+)\/(\w+) off$/.exec(line) ?? [];
		const set = `\n\t\t\t\t"${rule}": "off",\n`;
		if (group && rule && CONFIG.includes(set) && CONFIG.includes(OVERRIDES)) {
			return {
				line,
				on: CONFIG.replace(set, "\n"),
				looser: CONFIG.replace(OVERRIDES, OVERRIDES + loose(group, rule)),
			};
		}
	}
	throw new Error(
		"biome.jsonc turns no rule off for every file on a line another follows, or opens no overrides, so the gate's cases have no rule to turn",
	);
}

/**
 * The config with a rule it turns off turned back on, that rule's line
 * of the list, and the config with one more override turning it off.
 */
export const {
	on: TIGHTER_CONFIG,
	line: RULE_OFF_LINE,
	looser: LOOSER_CONFIG,
} = turnedOff();
/** The line of the list the looser config wants, and may not have. */
export const LOOSER_LINE = `${LOOSE_FILES} ${RULE_OFF_LINE.slice("all ".length)}`;

/** The type check's settings as this harness holds them, whole. */
export const TSCONFIG = readFileSync(join(ROOT, "tsconfig.json"), "utf8");
/** The flag of them a case turns, as the settings write it. */
export const STRICT = '"strict": true';
/** The names of a package.json's scripts that the rules hold. */
const HELD_CHECKS = ["typecheck", "lint", "knip", "load-check", "test:host"];
/** The checks the rules hold by name, as this harness's scripts run them. */
const CHECKS = checksOf(readFileSync(join(ROOT, "package.json"), "utf8"));
/** The name this harness's package goes by, which the checks' rule holds. */
const NAME = nameOf(readFileSync(join(ROOT, "package.json"), "utf8"));
/** vitest's config as this harness holds it, whole. */
const VITEST_CONFIG = readFileSync(join(ROOT, "vitest.config.ts"), "utf8");
/** The other files the checks' rule holds whole, as this harness has them. */
const HELD_WHOLE = [
	"vitest.browser.config.ts",
	"tests/setup/scripts-as-text.ts",
];
/** The tests the config names, each of which the checks' rule asks to be a file. */
const NAMED_TESTS = [
	...VITEST_CONFIG.matchAll(/^\t"(tests\/[\w./-]+\.test\.ts)",$/gm),
].map((found) => found[1] ?? "");
/** Why a folder of them holds as many as it does, as the long-file rule asks. */
const CROWDED = "Many entries because the process lane names each one.\n";
/** The line of the config that says how often a failed case is asked again. */
export const RETRY = "retry: HOST_CASE_RETRIES,";
/** A line of it that names a test the process lane's digest takes in. */
export const PROCESS_TEST = '\t"tests/host/fenced/fence-stage.test.ts",\n';
/** The line that opens the process lane's list, and the one that closes it. */
const PROCESS_LIST = ["const PROCESS_TESTS = [\n", "\n];\n"] as const;

/**
 * vitest's config with its `old` written as `now`. Throws where the
 * config holds no `old`, so a case never passes on a config it left
 * as it was.
 */
export function vitestConfig(old: string, now: string): string {
	if (!VITEST_CONFIG.includes(old))
		throw new Error(`vitest.config.ts no longer holds ${old}`);
	return VITEST_CONFIG.replace(old, now);
}

/**
 * vitest's config with the test `path` named at the end of the
 * process lane's list, whatever the list ends on. Throws where the
 * config holds no such list.
 */
export function processTestNamed(path: string): string {
	const opens = VITEST_CONFIG.indexOf(PROCESS_LIST[0]);
	const closes = VITEST_CONFIG.indexOf(PROCESS_LIST[1], opens);
	if (opens < 0 || closes < 0)
		throw new Error("vitest.config.ts no longer holds PROCESS_TESTS as a list");
	return [
		VITEST_CONFIG.slice(0, closes),
		`\n\t"${path}",`,
		VITEST_CONFIG.slice(closes),
	].join("");
}

/** The Biome version a package.json pins. */
function biomePin(text: string): string {
	const parsed: unknown = JSON.parse(text);
	if (!isRecord(parsed) || !isRecord(parsed.devDependencies)) return "";
	const pin = parsed.devDependencies["@biomejs/biome"];
	return typeof pin === "string" ? pin : "";
}

/** The name a package.json gives its package. */
function nameOf(text: string): string {
	const parsed: unknown = JSON.parse(text);
	return isRecord(parsed) && typeof parsed.name === "string" ? parsed.name : "";
}

/** What a package.json has each held check run, by its name. */
function checksOf(text: string): Record<string, string> {
	const parsed: unknown = JSON.parse(text);
	if (!isRecord(parsed) || !isRecord(parsed.scripts)) return {};
	const { scripts } = parsed;
	return Object.fromEntries(
		HELD_CHECKS.flatMap((name) => {
			const script = scripts[name];
			return typeof script === "string" ? [[name, script]] : [];
		}),
	);
}

/**
 * A package.json pinning Biome at `version`, whose held checks run
 * this harness's own but for those `runs` names.
 */
export function packageJson(
	version: string,
	runs: Record<string, string> = {},
): string {
	return `${JSON.stringify(
		{
			name: NAME,
			scripts: { ...CHECKS, ...runs },
			devDependencies: { "@biomejs/biome": version },
		},
		null,
		"\t",
	)}\n`;
}

/**
 * The files of a package's top on main, each with its text: a Biome
 * config and pin, the type check's settings, the scripts the gates
 * run by name, vitest's two configs, an empty file for each test they
 * name, and the count rules with nothing waiting but OLD's
 * suppression.
 */
export function judgedOnMain(): Record<string, string> {
	const files: Record<string, string> = {
		"biome.jsonc": CONFIG,
		[PLUGIN]: readFileSync(join(ROOT, PLUGIN), "utf8"),
		"package.json": packageJson(PINNED),
		"tsconfig.json": TSCONFIG,
		"vitest.config.ts": VITEST_CONFIG,
		...Object.fromEntries(
			HELD_WHOLE.map((file) => [file, readFileSync(join(ROOT, file), "utf8")]),
		),
		...Object.fromEntries(
			NAMED_TESTS.flatMap((file) => [
				[file, ""],
				[`${dirname(file)}/README.md`, CROWDED],
			]),
		),
		".gitignore": "node_modules\n",
		[LONG_LIST]: "# Nothing waits.\n",
		[SKIP_LIST]: "# Nothing waits.\n",
		[LINT_LIST]: LINT_LISTED,
		[SUPPRESSION_LIST]: suppressionList(`${OLD} 1`),
		[OLD]: LOOSE,
	};
	for (const rule of COUNT_RULES) {
		files[`${CODE_RULES}/${rule}`] = readFileSync(
			join(ROOT, CODE_RULES, rule),
			"utf8",
		);
	}
	return files;
}

/**
 * The folders Biome reads no nested config under, wherever on a path they
 * sit, as merge-gate.sh's probe names them.
 */
const UNREAD_UNDER = [".git", ".cache", ".turbo"];

/** Whether Biome reads nested configs in a copy under `path`. */
function readsNestedUnder(path: string): boolean {
	return !path.split(sep).some((part) => UNREAD_UNDER.includes(part));
}

/** Whether `at` is `home` or a folder holding it. */
function homeOrAbove(at: string, home: string): boolean {
	return home === at || home.startsWith(at.endsWith(sep) ? at : at + sep);
}

/**
 * Where a state folder may go, nearest first: the temp folder, then each
 * folder holding it below the home folder, so none litters the home, then
 * the runtime folder and /tmp, as a pi session's temp folder is under
 * ~/.cache, where Biome reads no nested config.
 */
function statePlaces(): string[] {
	const home = realpathSync(homedir());
	const temp = realpathSync(tmpdir());
	const places = [temp];
	for (let at = dirname(temp); !homeOrAbove(at, home); at = dirname(at)) {
		places.push(at);
	}
	const runtime = process.env.XDG_RUNTIME_DIR;
	if (runtime) places.push(runtime);
	places.push("/tmp");
	return places;
}

/**
 * A state folder for the gate, which makes its copies there, in the first
 * place whose real path passes through no folder Biome reads no nested
 * config under, as ~/.local/state passes on a machine. It goes with what
 * `made` holds. Where none passes or none can be written, it throws,
 * naming every place it tried, rather than have the gate refuse every
 * case for its folder.
 */
export function gateState(made: string[]): string {
	const tried: string[] = [];
	for (const place of statePlaces()) {
		tried.push(place);
		try {
			if (!readsNestedUnder(realpathSync(place))) continue;
			const dir = realpathSync(mkdtempSync(join(place, "merge-gate-state-")));
			made.push(dir);
			return dir;
		} catch {
			// A place that isn't there or can't be written gives way to the next.
		}
	}
	const places = tried.join(", ");
	throw new Error(
		`No state folder Biome reads nested configs under goes in ${places}.`,
	);
}

/** Links this checkout's Biome and vitest as installed in the package at `top`. */
export function tooled(top: string): void {
	const bin = join(top, "node_modules", ".bin");
	mkdirSync(bin, { recursive: true });
	symlinkSync(BIOME, join(bin, "biome"));
	symlinkSync(VITEST, join(bin, "vitest"));
	symlinkSync(
		join(ROOT, "node_modules", "vitest"),
		join(top, "node_modules", "vitest"),
	);
}
