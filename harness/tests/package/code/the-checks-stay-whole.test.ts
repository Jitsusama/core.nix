/**
 * The checks stay whole: each runs what it ran, over every test.
 *
 * The gates run the package's checks by name: `pnpm knip`, `pnpm
 * load-check` and `pnpm test:host`, `pnpm lint` over what a merge
 * would make, and vitest by the lanes `vitest.config.ts` gives it. A
 * change that has one of those names run something else, leaves a
 * test file out of every lane, or has a failed case asked again
 * passes the check it emptied. So what each runs is written here, and
 * merge-gate.sh runs main's copy of this over every change it merges,
 * beside the-type-check-stays-strict.test.ts, which holds `pnpm
 * typecheck` the same way.
 *
 * Of package.json it holds the script each of those names runs, and
 * that pnpm runs none before or after it. Of the two vitest configs it
 * holds every line that sets one of the names in WATCHED, which decide
 * the files a lane runs and whether a failure counts: they are the
 * lines written in LANES, in that order, and no other. The lists and
 * the count those lines read are held too (READ): each is given once,
 * opens and closes as written here, and keeps the entries named. And
 * the package's top holds no further config for vitest to find.
 *
 * A line held here changes in two changes, then: one that has this
 * rule allow the new line beside the old, which whoever reads it sees
 * for what it is, and then the one that changes the config.
 *
 * What this doesn't hold, each a reader's to weigh: a setting given
 * under a name written another way than `name:`, as a computed key or
 * a spread is; what PROCESS_TESTS names, since a file named there
 * still runs, in the process lane; a test file moved under
 * tests/core/browser, whose lane no gate runs; the setup files and
 * reporters; knip's own config; pnpm's own settings and the scripts
 * it runs at an install; and scripts/lent-check-run.sh, which runs
 * vitest and of which the gate runs the head's own copy.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const TOP = join(import.meta.dirname, "..", "..", "..");

/** How a held line comes to change, said in each refusal. */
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

/**
 * The settings of vitest that decide which files a lane runs, which
 * lanes there are and whether a failure counts.
 */
const WATCHED = [
	"include",
	"exclude",
	"includeSource",
	"dir",
	"root",
	"name",
	"projects",
	"workspace",
	"extends",
	"retry",
	"bail",
	"allowOnly",
	"passWithNoTests",
	"testNamePattern",
	"dangerouslyIgnoreUnhandledErrors",
	"forceRerunTriggers",
	"shard",
	"runner",
	"pool",
	"typecheck",
];

/** A line that sets a watched name, quoted or bare. */
const SETS = new RegExp(
	`(?<![\\w.$])["'\`]?(?:${WATCHED.join("|")})["'\`]?\\s*:`,
);

/** Each vitest config beside the lines of it that set a watched name. */
const LANES: Record<string, string[]> = {
	"vitest.config.ts": [
		"forceRerunTriggers: [...RERUN_EVERYTHING, ...HOST_ENTRIES],",
		"projects: [",
		'name: "unit",',
		'include: ["tests/**/*.test.ts"],',
		'exclude: [...PROCESS_TESTS, "tests/core/browser/**"],',
		'name: "process",',
		"include: PROCESS_TESTS,",
		"retry: HOST_CASE_RETRIES,",
		'include: ["extensions/**/*.ts", "lib/**/*.ts"],',
		'exclude: ["**/index.ts", "**/types.ts"],',
	],
	"vitest.browser.config.ts": [
		"forceRerunTriggers: RERUN_EVERYTHING,",
		'include: ["tests/core/browser/**/*.test.ts"],',
	],
};

/** A name vitest.config.ts gives a value its lanes read. */
interface Read {
	/** The name. */
	name: string;
	/** The line that gives it, whole. */
	opens: string;
	/** The line that ends its list, where it is one. */
	closes?: string;
	/** The lines its list keeps, whatever joins them. */
	keeps: string[];
}

/** What the lanes' lines read of vitest.config.ts, each as it is given. */
const READ: Read[] = [
	{
		name: "RERUN_EVERYTHING",
		opens: "export const RERUN_EVERYTHING = [",
		closes: "].map((file) => join(import.meta.dirname, file));",
		keeps: [
			'"package.json",',
			'"pnpm-lock.yaml",',
			'"vitest.config.ts",',
			'"vitest.browser.config.ts",',
			'"tests/setup/**",',
		],
	},
	{
		name: "HOST_ENTRIES",
		opens: "const HOST_ENTRIES = [",
		closes: "];",
		keeps: [
			'join(import.meta.dirname, "scripts", "pi-host.mjs"),',
			'join(import.meta.dirname, "scripts", "pi-host.ts"),',
			'join(import.meta.dirname, "lib", "internal", "stripped-source-start.mjs"),',
		],
	},
	{
		name: "PROCESS_TESTS",
		opens: "const PROCESS_TESTS = [",
		closes: "];",
		keeps: [],
	},
	{
		name: "HOST_CASE_RETRIES",
		opens:
			'const HOST_CASE_RETRIES = process.env.PI_HOST_ASKS_TWICE === "1" ? 1 : 0;',
		keeps: [],
	},
];

/** The files at the package's top that vitest reads unasked. */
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

/** Whether `line`, trimmed, is a comment and nothing after it. */
const comment = (line: string): boolean =>
	/^(?:\/\/|\/?\*)/.test(line) && !/\*\/\s*\S/.test(line);

/** The lines of a config's `text`, trimmed, past the comments. */
const written = (text: string): string[] =>
	text
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => !comment(line));

/**
 * What a vitest config's `text` sets of the watched names otherwise
 * than `held` writes them, each as a line saying what is wrong.
 */
function rerouted(file: string, text: string, held: string[]): string[] {
	const found = written(text).filter((line) => SETS.test(line));
	const wrong = [
		...found
			.filter((line) => !held.includes(line))
			.map(
				(line) =>
					`${file} sets \`${line}\`, which this rule doesn't hold: ${TWICE}`,
			),
		...held
			.filter((line) => !found.includes(line))
			.map((line) => `${file} no longer sets \`${line}\``),
	];
	if (wrong.length > 0 || found.join("\n") === held.join("\n")) return wrong;
	return [
		`${file} sets the lines this rule holds another number of times, ` +
			`or in another order, than: ${held.join(" ")}`,
	];
}

/**
 * What vitest.config.ts's `text` gives a name the lanes read otherwise
 * than `read` writes it, each as a line.
 */
function regiven(text: string, read: Read): string[] {
	const lines = written(text);
	const given = new RegExp(`(?<![\\w.$])${read.name}\\s*[-+*/|&?]*=(?!=)`);
	const times = lines.filter((line) => given.test(line)).length;
	const at = lines.indexOf(read.opens);
	if (at < 0) return [`${read.name} is no longer given by \`${read.opens}\``];
	const ends = lines.findIndex((line, i) => i > at && line.startsWith("]"));
	const list = read.closes === undefined ? [] : lines.slice(at + 1, ends);
	return [
		...(times === 1
			? []
			: [`${read.name} is given ${times} times, so it reads two ways`]),
		...(read.closes === undefined || lines[ends] === read.closes
			? []
			: [`${read.name}'s list no longer ends \`${read.closes}\``]),
		...read.keeps
			.filter((line) => !list.includes(line))
			.map((line) => `${read.name} no longer holds \`${line}\``),
	];
}

/** The `names` at the package's top that vitest would read unasked. */
const strays = (names: string[]): string[] =>
	names
		.filter((name) => FOUND_UNASKED.test(name) && !(name in LANES))
		.map(
			(name) =>
				`${name} is a config vitest finds by itself, which this rule doesn't hold: ${TWICE}`,
		);

/** A package.json whose scripts are the held ones and `scripts`. */
function scripted(scripts: Record<string, string>): string {
	const held = Object.entries(RUNS).map(([name, may]) => [name, may[0]]);
	return JSON.stringify({
		scripts: { ...Object.fromEntries(held), ...scripts },
	});
}

/** What vitest.config.ts is held to. */
const CONFIG_HELD = LANES["vitest.config.ts"] ?? [];

/**
 * A vitest.config.ts of the held lines alone: what each name the
 * lanes read is given, then the lines that set a watched name. The
 * cases change this and never the package's own config, so a change
 * to that file's other lines fails none of them.
 */
const CONFIG = [
	...READ.flatMap((read) => [
		read.opens,
		...read.keeps,
		...(read.closes === undefined ? [] : [read.closes]),
	]),
	...CONFIG_HELD,
].join("\n");

/** What the rule finds in a vitest.config.ts's `text`, as one text. */
const finds = (text: string): string =>
	[
		...rerouted("vitest.config.ts", text, CONFIG_HELD),
		...READ.flatMap((read) => regiven(text, read)),
	].join("\n");

/** CONFIG with its line `old` written as `now`: `old` must be in it. */
function changed(old: string, now: string): string {
	expect(CONFIG, `the held config has no line ${old}`).toContain(old);
	return CONFIG.replace(old, now);
}

/** CONFIG with `line` after its last. */
const withLine = (line: string): string => `${CONFIG}\n${line}`;

/** CONFIG with `line` put in the list `opens` opens. */
const listing = (opens: string, line: string): string =>
	changed(opens, `${opens}\n${line}`);

describe("the checks stay whole", () => {
	it("has each name a gate runs run its own check", () => {
		const found = emptied(readFileSync(join(TOP, "package.json"), "utf8"));

		expect(
			found,
			"package.json has a check the gates run by name run something else. " +
				`Put it back; where it must change, ${TWICE}:\n${found.join("\n")}`,
		).toEqual([]);
	});

	it.each(Object.entries(LANES))(
		"holds every line of %s that decides which tests run",
		(file, held) => {
			const text = readFileSync(join(TOP, file), "utf8");
			const found = [
				...rerouted(file, text, held),
				...(file === "vitest.config.ts"
					? READ.flatMap((read) => regiven(text, read))
					: []),
			];

			expect(
				found,
				`${file} changes which tests run, or whether a failure counts. ` +
					`Put each line back; where one must change, ${TWICE}:\n${found.join("\n")}`,
			).toEqual([]);
		},
	);

	it("finds no further config at the package's top for vitest to read", () => {
		const found = strays(readdirSync(TOP));

		expect(found, found.join("\n")).toEqual([]);
	});

	it("lets through a script, a process test, a trigger and a setting it doesn't watch", () => {
		expect(emptied(scripted({ "test:more": "vitest run more" }))).toEqual([]);
		expect(finds(CONFIG)).toBe("");
		expect(
			finds(listing("const PROCESS_TESTS = [", '"tests/more.test.ts",')),
		).toBe("");
		expect(
			finds(listing("export const RERUN_EVERYTHING = [", '"more.json",')),
		).toBe("");
		expect(finds(withLine("testTimeout: 9000,"))).toBe("");
		expect(finds(withLine("// retry: 3,"))).toBe("");
		expect(finds(withLine(" * retry: 3, as a comment says it"))).toBe("");
		expect(strays(["vitest.config.ts", "vitest.browser.config.ts"])).toEqual(
			[],
		);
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

	it("finds a lane that runs fewer tests, or asks a failed one again", () => {
		expect(
			finds(
				changed(
					'exclude: [...PROCESS_TESTS, "tests/core/browser/**"],',
					"exclude: [\n...PROCESS_TESTS,\n" +
						'"tests/core/browser/**",\n"tests/slow/**",\n],',
				),
			),
		).toContain("vitest.config.ts sets `exclude: [`");
		for (const line of [
			"retry: 3,",
			"passWithNoTests: true,",
			'"bail": 1,',
			'testNamePattern: "only this",',
			"test: { dir: 'tests/lib' },",
		]) {
			expect(finds(withLine(line))).toContain(
				`vitest.config.ts sets \`${line}\`, which this rule doesn't hold`,
			);
		}
		expect(finds(changed('name: "process",', ""))).toContain(
			'vitest.config.ts no longer sets `name: "process",`',
		);
		expect(finds(withLine("/* a comment */ retry: 3,"))).toContain(
			"sets `/* a comment */ retry: 3,`",
		);
		expect(finds(withLine("include: PROCESS_TESTS,"))).toContain(
			"another number of times, or in another order",
		);
	});

	it("finds a list or a count the lanes read given another way", () => {
		expect(finds(changed('=== "1" ? 1 : 0;', '=== "1" ? 5 : 0;'))).toContain(
			"HOST_CASE_RETRIES is no longer given by",
		);
		expect(finds(withLine("HOST_CASE_RETRIES = 5;"))).toContain(
			"HOST_CASE_RETRIES is given 2 times",
		);
		expect(finds(withLine("HOST_CASE_RETRIES += 5;"))).toContain(
			"HOST_CASE_RETRIES is given 2 times",
		);
		expect(finds(changed('"pnpm-lock.yaml",\n', ""))).toContain(
			'RERUN_EVERYTHING no longer holds `"pnpm-lock.yaml",`',
		);
		expect(
			finds(
				changed(
					"const PROCESS_TESTS = [\n];",
					"const PROCESS_TESTS = [\n].slice(0, 1);",
				),
			),
		).toContain("PROCESS_TESTS's list no longer ends `];`");
	});

	it("finds a config vitest would read in the held one's place", () => {
		expect(
			strays(["vitest.config.mts", "vite.config.js", "vitest.workspace.ts"]),
		).toHaveLength(3);
		expect(strays(["vitest.config.mjs"])).toEqual([
			"vitest.config.mjs is a config vitest finds by itself, " +
				`which this rule doesn't hold: ${TWICE}`,
		]);
		expect(strays(["vitest.config.ts.orig", "vitest-notes.md"])).toEqual([]);
	});
});
