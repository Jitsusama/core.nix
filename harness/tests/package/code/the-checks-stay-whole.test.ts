/**
 * The checks stay whole: each runs what it ran, over every test.
 *
 * The gates run the package's checks by name: `pnpm knip`, `pnpm
 * load-check` and `pnpm test:host`, `pnpm lint` over what a merge
 * would make, and vitest by the lanes `vitest.config.ts` gives it. A
 * change that has one of those names run something else, leaves a
 * test file out of every lane, or has a failed case asked again
 * passes the check it emptied. So what each runs is held here, and
 * merge-gate.sh runs main's copy of this over every change it merges,
 * beside the-type-check-stays-strict.test.ts, which holds `pnpm
 * typecheck` the same way.
 *
 * Of package.json it holds the script each of those names runs, and
 * that pnpm runs none before or after it. The files that decide which
 * tests a lane runs and whether a failure counts it holds whole, each
 * by a digest of its text (HELD): vitest's two configs and the one
 * file of the package they load, whose plugin could set anything the
 * config can. Reading a config for the lines that matter would miss a
 * line that undoes one from elsewhere in the file, so every line
 * counts, a comment too. Two lists of vitest.config.ts may grow all
 * the same (GROWS): an entry added to either, of the one shape said
 * there, changes no digest. Every whole-host suite stays named in the
 * process lane, which is the only one `pnpm test:host` runs. And the
 * package's top holds no further config for vitest to find.
 *
 * A held file changes in two changes, then: one that adds its new
 * digest to HELD, which the refusal names and whoever reads that
 * change sees for what it is, and then the one that changes the file.
 *
 * What this doesn't hold, each a reader's to weigh:
 * - a test named in PROCESS_TESTS anew, which leaves the unit lane for
 *   the process lane, and a name taken out of it that is no whole-host
 *   suite, which runs in the unit lane instead;
 * - a retry or a skip a test or a setup file asks for itself, and the
 *   setup files and reporters whole;
 * - a test file moved under tests/core/browser, whose lane no gate
 *   runs, or deleted;
 * - the files the held scripts start (scripts/lint.ts,
 *   scripts/load-check.ts, the reporter `pnpm test:host` names) and
 *   the tools the lock file resolves `knip` and `vitest` to;
 * - knip's own config, pnpm's settings and the scripts it runs at an
 *   install;
 * - scripts/lent-check-run.sh, which runs vitest and sets what it
 *   reads of the environment, and of which the gate runs the head's
 *   own copy.
 */

import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const TOP = join(import.meta.dirname, "..", "..", "..");

/** How a held thing comes to change, said in each refusal. */
const TWICE =
	"first land a change that has this rule allow it, then the change that makes it";

/** Node, as the package's own scripts start it. */
const NODE = "node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/** Where `pnpm test:host` finds the hosts' runtime, as a shell reads it. */
const RUNTIME = [
	'PI_HOST_RUNTIME="$',
	"{PI_HOST_RUNTIME:-$",
	"{XDG_STATE_HOME:-$HOME/.local/state}/pi-host/runtime}",
	'"',
].join("");

/** The scripts the gates run by name, each beside all it may run. */
const RUNS: Record<string, string[]> = {
	lint: [`${NODE} scripts/lint.ts check .`],
	knip: ["knip --no-progress"],
	"load-check": [`${NODE} scripts/load-check.ts --production`],
	"test:host": [
		`PI_HOST_REQUIRED=1 ${RUNTIME} vitest run --project process ` +
			"--reporter=default " +
			"--reporter=./tests/host/end-to-end/support/every-case-ran.mts " +
			"tests/host/end-to-end tests/host/engine tests/host/parity tests/host/soak",
	],
};

/** The config whose lanes the gates run. */
const CONFIG = "vitest.config.ts";

/**
 * Each file that decides what a lane runs, beside every digest of it
 * this rule allows: one, but between the two changes that change it.
 */
const HELD: Record<string, string[]> = {
	[CONFIG]: ["6615658b2317911a0be53e200d7d9d8a"],
	"vitest.browser.config.ts": ["171255166b2a8c43bcbb02f8fadac2b0"],
	"tests/setup/scripts-as-text.ts": ["2d2139f2430a04d4a3ea5c1654558031"],
};

/** A list of a held file that may grow. */
interface Grows {
	/** The line that opens it, whole. */
	opens: string;
	/** The line that closes it, whole. */
	closes: string;
	/** A line that may join it: one entry, of one shape. */
	entry: RegExp;
}

/**
 * The lists of vitest.config.ts that may grow: the files whose change
 * reruns every test, where one more only reruns more, and the tests
 * of the process lane, each named whole, with no pattern that would
 * take a folder out of the unit lane.
 */
const GROWS: Grows[] = [
	{
		opens: "export const RERUN_EVERYTHING = [",
		closes: "].map((file) => join(import.meta.dirname, file));",
		entry: /^\t"[^"\\]+",$/,
	},
	{
		opens: "const PROCESS_TESTS = [",
		closes: "];",
		entry: /^\t"tests\/[\w./-]+\.test\.ts",$/,
	},
];

/** The folder whose every suite starts a whole host. */
const SUITES = "tests/host/end-to-end";

/** The files at the package's top that vitest can read unasked. */
const FOUND_UNASKED =
	/^vite(?:st)?\.(?:config|workspace)\.(?:[cm]?[jt]s|json)$/;

/** `value` as an object's keys and values, or none where it isn't one. */
function entries(value: unknown): Record<string, unknown> {
	const plain =
		typeof value === "object" && value !== null && !Array.isArray(value);
	return plain ? { ...value } : {};
}

/**
 * What has a gate's name run other than its check in a package.json's
 * `text`, each as a line. pnpm reads the file as this does, so a key
 * written twice reads the same to both.
 */
function emptied(text: string): string[] {
	const scripts = entries(entries(JSON.parse(text)).scripts);
	return Object.entries(RUNS).flatMap(([name, may]) => {
		const runs = scripts[name];
		return [
			...(typeof runs === "string" && may.includes(runs)
				? []
				: [`scripts.${name} is no longer ${may.join(" or ")}`]),
			...[`pre${name}`, `post${name}`]
				.filter((around) => around in scripts)
				.map(
					(around) =>
						`scripts.${around} is set, which pnpm can run beside ${name}`,
				),
		];
	});
}

/**
 * A held file's `text` without the entries its growing lists hold: a
 * line between a list's opening and the first line that closes it,
 * where it is one entry of that list's shape. Every other line stays,
 * so a list closed another way, or a line among the entries that is
 * no entry, is still read.
 */
function outside(text: string, grows: Grows[]): string {
	const kept: string[] = [];
	let list: Grows | undefined;
	for (const line of text.split("\n")) {
		if (list?.entry.test(line) === true) continue;
		kept.push(line);
		if (list === undefined) list = grows.find((each) => each.opens === line);
		else if (line === list.closes) list = undefined;
	}
	return kept.join("\n");
}

/** The digest this rule holds a file by, of its `text`. */
const digest = (text: string): string =>
	createHash("sha256").update(text).digest("hex").slice(0, 32);

/**
 * What is wrong with the held file `file`, whose text is `text` or
 * which is gone, against the digests `allowed`: nothing, or one line.
 */
function moved(
	file: string,
	text: string | undefined,
	allowed: string[],
): string[] {
	if (text === undefined)
		return [`${file} is gone, and this rule holds it: ${TWICE}`];
	const now = digest(outside(text, file === CONFIG ? GROWS : []));
	if (allowed.includes(now)) return [];
	const grows =
		file === CONFIG ? " but for an entry added to a list that may grow" : "";
	return [
		`${file} is not as this rule holds it: every line of it counts${grows}. ` +
			`Put it back as main has it; where it must change, ${TWICE}, ` +
			`by adding "${now}" to HELD beside the digest there`,
	];
}

/** The whole-host suites among `files` that a config's `text` doesn't name. */
const unnamed = (text: string, files: string[]): string[] =>
	files
		.filter((file) => file.endsWith(".test.ts"))
		.map((file) => `${SUITES}/${file}`)
		.filter((path) => !text.includes(`\t"${path}",\n`))
		.map(
			(path) =>
				`${path} is not named in PROCESS_TESTS, so \`pnpm test:host\` runs it no longer`,
		);

/**
 * The `names` at the package's top that vitest can read unasked.
 * Nothing here shows vitest reads one while vitest.config.ts stands:
 * a second lock, which costs a change nothing it has cause to do.
 */
const strays = (names: string[]): string[] =>
	names
		.filter((name) => FOUND_UNASKED.test(name) && !(name in HELD))
		.map(
			(name) =>
				`${name} is a config vitest can find by itself, which this rule doesn't hold: ${TWICE}`,
		);

/** The text of `file` under the package's top, or nothing where it is gone. */
function textOf(file: string): string | undefined {
	try {
		return readFileSync(join(TOP, file), "utf8");
	} catch {
		return undefined;
	}
}

/** The names in `folder` under the package's top, or none where it is gone. */
function namesIn(folder: string): string[] {
	try {
		return readdirSync(join(TOP, folder));
	} catch {
		return [];
	}
}

/** A package.json whose scripts are the held ones and `scripts`. */
function scripted(scripts: Record<string, string>): string {
	const held = Object.entries(RUNS).map(([name, may]) => [name, may[0]]);
	return JSON.stringify({
		scripts: { ...Object.fromEntries(held), ...scripts },
	});
}

/** A config of the two growing lists and a lane, for the cases to change. */
const SMALL = [
	'import { join } from "node:path";',
	"export const RERUN_EVERYTHING = [",
	'\t"package.json",',
	"].map((file) => join(import.meta.dirname, file));",
	"// The tests that start a process.",
	"const PROCESS_TESTS = [",
	'\t"tests/one.test.ts",',
	`\t"${SUITES}/two.test.ts",`,
	"];",
	"export default { test: { include: PROCESS_TESTS, retry: 0 } };",
	"",
].join("\n");

/** The one digest SMALL is held by. */
const SMALL_HELD = [digest(outside(SMALL, GROWS))];

/** SMALL with `old` written as `now`: `old` must be in it. */
function changed(old: string, now: string): string {
	expect(SMALL, `the small config has no ${old}`).toContain(old);
	return SMALL.replace(old, now);
}

/** What the rule finds in a vitest.config.ts of `text` held as SMALL is. */
const finds = (text: string): string =>
	moved(CONFIG, text, SMALL_HELD).join("\n");

describe("the checks stay whole", () => {
	it("has each name a gate runs run its own check", () => {
		const found = emptied(textOf("package.json") ?? "{}");

		expect(
			found,
			"package.json has a check the gates run by name run something else. " +
				`Put it back; where it must change, ${TWICE}:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it.each(Object.entries(HELD))(
		"holds %s whole, which decides what a lane runs",
		(file, allowed) => {
			const found = moved(file, textOf(file), allowed);

			expect(found, found.join("\n")).toEqual([]);
		},
	);

	it("names every whole-host suite in the process lane", () => {
		const found = unnamed(textOf(CONFIG) ?? "", namesIn(SUITES));

		expect(found, found.join("\n")).toEqual([]);
	});

	it("finds no further config at the package's top for vitest to read", () => {
		const found = strays(namesIn("."));

		expect(found, found.join("\n")).toEqual([]);
	});

	it("lets through a script it doesn't hold and an entry added to a list that may grow", () => {
		expect(emptied(scripted({ "test:more": "vitest run more" }))).toEqual([]);
		expect(finds(SMALL)).toBe("");
		expect(
			finds(changed('\t"package.json",', '\t"package.json",\n\t"more/**",')),
		).toBe("");
		expect(
			finds(
				changed(
					'\t"tests/one.test.ts",',
					'\t"tests/more.test.ts",\n\t"tests/one.test.ts",',
				),
			),
		).toBe("");
		expect(strays([CONFIG, "vitest.browser.config.ts"])).toEqual([]);
	});

	it("finds a name that runs something else, or beside something", () => {
		expect(emptied(scripted({ knip: "true" })).join("\n")).toBe(
			"scripts.knip is no longer knip --no-progress",
		);
		expect(
			emptied(scripted({ "test:host": "vitest run --project unit" })).join(),
		).toContain("scripts.test:host is no longer PI_HOST_REQUIRED=1 ");
		expect(emptied("{}")).toHaveLength(Object.keys(RUNS).length);
		for (const name of ["prelint", "postload-check", "pretest:host"]) {
			expect(emptied(scripted({ [name]: "x" })).join("\n")).toContain(
				`scripts.${name} is set, which pnpm can run beside`,
			);
		}
	});

	// Each is a way a lane came to run fewer tests, or to count a
	// failure for less, that left the lines a reader would look at as
	// they were.
	it.each([
		["a failed case asked again", changed("retry: 0", "retry: 3")],
		[
			"a list cut short where it closes",
			changed('two.test.ts",\n];', 'two.test.ts",\n].slice(0, 1);'),
		],
		[
			"a list emptied after it is given",
			changed("export default", "PROCESS_TESTS.length = 0;\nexport default"),
		],
		[
			"a pattern among the process lane's tests",
			changed(
				'\t"tests/one.test.ts",',
				'\t"tests/**",\n\t"tests/one.test.ts",',
			),
		],
		[
			"a line among a list's entries that is no entry",
			changed('\t"package.json",', '\t"package.json",\n\t...[],'),
		],
		[
			"the environment written before the lanes read it",
			`process.env.PI_HOST_ASKS_TWICE = "1";\n${SMALL}`,
		],
		[
			"what the config is given wrapped in something else",
			changed("export default {", "export default only({").replace(
				"} };",
				"} });",
			),
		],
		["a comment, which this reads as any line", changed("// The", "// Some")],
	])("finds %s", (_, text) => {
		expect(finds(text)).toContain(
			`${CONFIG} is not as this rule holds it: every line of it counts ` +
				"but for an entry added to a list that may grow.",
		);
	});

	it("says the digest that allows a held file's change, and takes it", () => {
		const text = changed("retry: 0", "retry: 1");
		const now = digest(outside(text, GROWS));

		expect(finds(text)).toContain(`by adding "${now}" to HELD`);
		expect(moved(CONFIG, text, [...SMALL_HELD, now])).toEqual([]);
		expect(moved(CONFIG, SMALL, [...SMALL_HELD, now])).toEqual([]);
	});

	it("finds a held file gone, or changed where no list may grow", () => {
		expect(moved(CONFIG, undefined, SMALL_HELD).join()).toContain(
			`${CONFIG} is gone, and this rule holds it`,
		);
		const plugin = "tests/setup/scripts-as-text.ts";
		const held = [digest(SMALL)];
		expect(moved(plugin, SMALL, held)).toEqual([]);
		expect(
			moved(
				plugin,
				changed('\t"tests/one.test.ts",', '\t"tests/more.test.ts",'),
				held,
			).join(),
		).toContain(
			`${plugin} is not as this rule holds it: every line of it counts.`,
		);
	});

	it("finds a whole-host suite the process lane names no longer", () => {
		expect(unnamed(SMALL, ["two.test.ts", "README.md", "support"])).toEqual([]);
		expect(unnamed(SMALL, ["two.test.ts", "three.test.ts"])).toEqual([
			`${SUITES}/three.test.ts is not named in PROCESS_TESTS, ` +
				"so `pnpm test:host` runs it no longer",
		]);
		expect(
			unnamed(changed(`\t"${SUITES}/two`, `\t// "${SUITES}/two`), [
				"two.test.ts",
			]),
		).toHaveLength(1);
	});

	it("finds a config vitest can find by itself beside the held ones", () => {
		expect(
			strays(["vitest.config.mts", "vite.config.js", "vitest.workspace.ts"]),
		).toHaveLength(3);
		expect(strays(["vitest.config.mjs"])).toEqual([
			"vitest.config.mjs is a config vitest can find by itself, " +
				`which this rule doesn't hold: ${TWICE}`,
		]);
		expect(strays(["vitest.config.ts.orig", "vitest-notes.md"])).toEqual([]);
	});
});
