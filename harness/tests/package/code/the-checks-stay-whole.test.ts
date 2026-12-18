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
 * typecheck` the same way. Long because the gate runs main's copy of
 * this one file by its name, and it imports nothing of the package's,
 * so nothing it holds is read from a copy the head can change.
 *
 * Of package.json it holds the package's name, since a config's
 * import of a package of that name would be answered by this one,
 * the script each of those names runs, and that pnpm runs none before
 * or after it. The files that decide which tests a lane runs and
 * whether a failure counts it holds whole, each by a digest of its
 * text (HELD): vitest's two configs and the one file of the package
 * they load, whose plugin could set anything the config can. Reading
 * a config for the lines that matter would miss a line that undoes
 * one from elsewhere in the file, so every line counts, a comment
 * too. Two lists of vitest.config.ts may grow all the same (GROWS),
 * at their end only: the entries a list held when its digest was
 * taken count as any line does, and an entry after them, of the one
 * shape said there, changes no digest. So a test the process lane
 * held then can't leave it, to nowhere or to the other list. That
 * lane's list takes no entry after those its digest holds, though:
 * a test new to the lane names itself, so no two changes meet at
 * the list's end, and an entry after them is refused. Each
 * name in that lane's list is a file of that plain path, so a folder
 * named like a test, or a suite moved from under its name, is
 * refused. Every whole-host suite stays named in it, since it is the
 * only lane `pnpm test:host` runs, or names itself for that lane,
 * `*.process.test.ts`, where the config takes such a name into it.
 * A test of such a name is a file, and none of the browser lane's,
 * so each has one lane. And the package's top holds no further
 * config for vitest to find.
 *
 * A held file changes in two changes, then: one that puts its new
 * entry in HELD, which the refusal names whole, and then the one that
 * changes the file. The first carries nothing to weigh the entry by,
 * so it says what the file is to become, and whoever reads the second
 * holds it to that. An entry is the digest of a file's whole text
 * and, for vitest.config.ts, how many entries each growing list had
 * then: a digest taken anew takes in every entry there is, and each
 * text is read by its own counts. An entry allows one text: a file
 * changed again before it lands goes round again. A file keeps two
 * entries at most, and two only while a change of it waits: the one
 * it has and the one it is to have. The change that changes the file
 * takes the older out. Nothing here makes it, since this copy can't
 * tell an entry that waits from one left behind, so whoever reads
 * that change holds it to that: while the older stays, its text is
 * one change away, and with it every test named since its digest was
 * taken, which its counts leave free.
 *
 * What the lists cost: the last line of the list that grows is its
 * one free place, so two changes that each add a line there don't
 * merge, and the second to land takes main in first. And a list's opening and closing lines
 * are this rule's own, so one of them changes in three: a change that
 * takes the list out of GROWS and holds the file whole, the change of
 * the line, and one that names the list again. For the process
 * lane's list the first does more: `unnamed` and `unplain` read that
 * list by PROCESS whatever GROWS holds, so it also has them read the
 * list by the new line as by the old, and has the cases here count
 * one list fewer.
 *
 * What this doesn't hold, each a reader's to weigh:
 * - a test renamed to name itself, which leaves the unit lane for
 *   the process lane, and one named since the older digest HELD
 *   keeps was taken and then taken out,
 *   or one that named itself renamed back, which goes back to the
 *   unit lane, where a suite that asks for a host skips, since only
 *   `pnpm test:host` gives it one;
 * - what a lane ran at a head cut before a held file changed: the
 *   gates run the lanes at the head's own commit, by the text it left
 *   main with, and this reads what the merge makes, so what lands is
 *   main's text and what ran was the older, until the head is made
 *   again on main;
 * - a test's file emptied of its cases, and one made a link: the gate
 *   writes a link out as a file holding its target, so main's copy
 *   reads it as a file, and only a head's own run of this refuses it;
 * - a retry or a skip a test or a setup file asks for itself, and the
 *   setup files and reporters whole, which run in every file of a
 *   lane;
 * - a test file moved under tests/core/browser, whose lane no gate
 *   runs, or one no list names deleted;
 * - the files the held scripts start (scripts/lint.ts,
 *   scripts/load-check.ts, the reporter `pnpm test:host` names) and
 *   the tools the lock file resolves `knip` and `vitest` to;
 * - knip's own config, pnpm's settings, the shell it runs a script
 *   by among them, and the scripts it runs at an install;
 * - scripts/lent-check-run.sh, which runs vitest and sets what it
 *   reads of the environment, and of which the gate runs the head's
 *   own copy.
 */

import { createHash } from "node:crypto";
import { lstatSync, readdirSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, posix } from "node:path";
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

/** The name the package goes by, which no import of a config's may mean. */
const NAME = "agentic-harness.pi";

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
 * One text a held file may have: the digest of it whole, and after it
 * how many entries each list of GROWS, in that order, had when it was
 * taken, which the digest takes in.
 */
type Held = [is: string, ...holds: number[]];

/**
 * Each file that decides what a lane runs, beside every text of it
 * this rule allows: the one it has and, while a change of it waits,
 * the one it is about to have.
 */
const HELD: Record<string, Held[]> = {
	[CONFIG]: [
		["8d7cbb850aeb65f6ab9505b79fe308e6", 5, 140],
		// The text that lets a merge gate's own run on a cloud room name how
		// many unit files run at once (`PI_UNIT_WORKERS`), which waits to
		// land: every other run keeps four, and no test changes its lane.
		["cadf6aedae47666adc58e107a500e1b4", 19, 140],
	],
	"vitest.browser.config.ts": [["171255166b2a8c43bcbb02f8fadac2b0"]],
	"tests/setup/scripts-as-text.ts": [["2d2139f2430a04d4a3ea5c1654558031"]],
};

/** A list of a held file that may grow at its end. */
interface Grows {
	/** The line that opens it, whole. */
	opens: string;
	/** The line that closes it, whole. */
	closes: string;
	/** A line that may join it: one entry, of one shape. */
	entry: RegExp;
}

/** The tests of the process lane, each named whole, with no pattern. */
const PROCESS: Grows = {
	opens: "const PROCESS_TESTS = [",
	closes: "];",
	entry: /^\t"tests\/[\w./-]+\.test\.ts",$/,
};

/**
 * The lists of vitest.config.ts that may grow: the files whose change
 * reruns every test, where one more only reruns more, at the gate's
 * cost in time alone, and the tests of the process lane. Their order
 * here is the order of the counts in an entry of HELD.
 */
const GROWS: Grows[] = [
	{
		opens: "export const RERUN_EVERYTHING = [",
		closes: "].map((file) => join(import.meta.dirname, file));",
		entry: /^\t"[^"\\]+",$/,
	},
	PROCESS,
];

/**
 * What more the first change does where the list whose opening or
 * closing line must change is the process lane's, which `unnamed`
 * and `unplain` read whatever GROWS holds.
 */
const TAUGHT =
	" and that has this rule read the list by the new line as by the old";

/** The folder whose every suite starts a whole host. */
const SUITES = "tests/host/end-to-end";

/** The name by which a test puts itself in the process lane. */
const SELF_NAMED = /\.process\.test\.ts$/;

/** The line of the config that takes such a name into that lane, whole. */
const BY_NAME =
	'const SELF_NAMED_PROCESS_TESTS = "tests/**/*.process.test.ts";';

/** The folder whose tests the browser lane runs. */
const BROWSER = "tests/core/browser";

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
 * `text`, or the package go by another name, each as a line. pnpm reads the file as this does, so a key
 * written twice reads the same to both.
 */
function emptied(text: string): string[] {
	const { name: named, scripts: given } = entries(JSON.parse(text));
	const scripts = entries(given);
	const renamed =
		named === NAME
			? []
			: [`name is no longer ${NAME}, by which nothing a config imports goes`];
	const rerun = Object.entries(RUNS).flatMap(([name, may]) => {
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
	return [...renamed, ...rerun];
}

/**
 * A held file's `text` without the entries its lists have grown by: a
 * line between a list's opening and the first line that closes it,
 * where it is one entry of that list's shape and comes after as many
 * as `holds` gives that list. Every other line stays, so an entry
 * held, a list closed another way, or a line among the entries that
 * is no entry, is still read.
 */
function outside(text: string, grows: Grows[], holds: number[]): string {
	const kept: string[] = [];
	let at = -1;
	let seen = 0;
	for (const line of text.split("\n")) {
		const list = grows[at];
		if (list?.entry.test(line) === true) {
			seen += 1;
			if (seen > (holds[at] ?? seen)) continue;
		}
		kept.push(line);
		if (list === undefined) {
			at = grows.findIndex((each) => each.opens === line);
			seen = 0;
		} else if (line === list.closes) at = -1;
	}
	return kept.join("\n");
}

/**
 * What `list` names in a held file's `text`, each entry without its
 * quotes, or nothing where the text doesn't open the list once and
 * close it.
 */
function listed(text: string, list: Grows): string[] | undefined {
	const lines = text.split("\n");
	const opens = lines.indexOf(list.opens);
	const closes = lines.indexOf(list.closes, opens + 1);
	if (opens < 0 || closes < 0) return undefined;
	if (lines.includes(list.opens, opens + 1)) return undefined;
	return lines
		.slice(opens + 1, closes)
		.filter((line) => list.entry.test(line))
		.map((line) => line.slice(2, -2));
}

/** The digest this rule holds a file by, of its `text`. */
const digest = (text: string): string =>
	createHash("sha256").update(text).digest("hex").slice(0, 32);

/**
 * What is wrong with the held file `file`, whose text is `text` or
 * which is gone, against the texts `allowed`, where the lists
 * `grows` of it may grow: nothing, or one line. A text fits an entry
 * that counts no more of a list than the list has, so an entry never
 * holds a place a test is yet to be named at.
 */
function moved(
	file: string,
	text: string | undefined,
	allowed: Held[],
	grows: Grows[] = [],
): string[] {
	if (text === undefined)
		return [`${file} is gone, and this rule holds it: ${TWICE}`];
	const lists = grows.map((list) => listed(text, list));
	const lost = grows.find((_, at) => lists[at] === undefined);
	if (lost !== undefined)
		return [
			`${file} doesn't open \`${lost.opens}\` once and close it, ` +
				"so this rule can't tell that list's entries from its other lines. " +
				"Where one of those two lines must change, first land a change " +
				`that takes the list out of GROWS${lost === PROCESS ? TAUGHT : ""}`,
		];
	const has = lists.map((list) => list?.length ?? 0);
	const fits = allowed.some(
		([is, ...holds]) =>
			holds.length === has.length &&
			holds.every((count, at) => count <= (has[at] ?? 0)) &&
			is === digest(outside(text, grows, holds)),
	);
	if (fits) return [];
	const now = JSON.stringify([digest(text), ...has]);
	const free =
		grows.length > 0
			? " but for an entry added at the end of a list that may grow, " +
				"of the shape GROWS gives that list"
			: "";
	return [
		`${file} is not as this rule holds it: every line of it counts${free}. ` +
			`Put it back as main has it; where it must change, ${TWICE}, ` +
			`by putting ${now} in HELD beside the entry ${file} has now, ` +
			"in place of any other there, once the change that other waits " +
			"for has landed or been given up",
	];
}

/**
 * The whole-host suites among `files` that the process lane's list in
 * a config's `text` doesn't name: a name written anywhere else in the
 * config puts a suite in no lane that gives it a host. A suite that
 * names itself is in the lane where the text holds BY_NAME, which
 * the digest then holds to its use.
 */
const unnamed = (text: string, files: string[]): string[] => {
	const named = listed(text, PROCESS) ?? [];
	const byName = text.split("\n").includes(BY_NAME);
	const out = byName
		? "is not in the process lane, so `pnpm test:host` runs it no longer: " +
			"name it *.process.test.ts, and in no list"
		: "is not named in PROCESS_TESTS, so `pnpm test:host` runs it no longer";
	return files
		.filter((file) => file.endsWith(".test.ts"))
		.filter((file) => !(byName && SELF_NAMED.test(file)))
		.map((file) => `${SUITES}/${file}`)
		.filter((path) => !named.includes(path))
		.map((path) => `${path} ${out}`);
};

/** What a name the process lane's list holds past those held is told. */
const CLOSED =
	"is a new line in PROCESS_TESTS, and that list takes none, since two " +
	"changes that each add a line at its end don't merge: name the file " +
	"NAME.process.test.ts, which puts it in the process lane, and take its " +
	"line out of the list";

/**
 * The names the process lane's list of a config's `text` has past
 * the `held` its digest takes in, each with what it is told. The
 * digest holds those to their places, so a name put in the place of
 * one is refused as any changed line is, and a list that is shorter
 * has none past them.
 */
const added = (text: string, held: number): string[] =>
	(listed(text, PROCESS) ?? []).slice(held).map((path) => `${path} ${CLOSED}`);

/** What a path that names itself a process test is told as no file. */
const NO_FILE =
	"names itself a process test but is a folder or a link, so no lane runs a test under it: give that name to a file";

/** What one is told under the folder the browser lane runs. */
const TWO_LANES = `names itself a process test under ${BROWSER}, so the browser lane would run it as well, and a test has one lane: move it out of that folder or take the name off`;

/**
 * What is wrong with the `paths` that name themselves process tests, as
 * `isFile` tells a file: a folder of such a name leaves the unit lane
 * with every test under it, and the browser lane takes in its own too.
 */
const astray = (paths: string[], isFile: (path: string) => boolean): string[] =>
	paths.flatMap((path) => [
		...(isFile(path) ? [] : [`${path} ${NO_FILE}`]),
		...(path.startsWith(`${BROWSER}/`) ? [`${path} ${TWO_LANES}`] : []),
	]);

/** Each path under the package's tests that names itself a process test. */
const selfNamed = (): string[] =>
	readdirSync(join(TOP, "tests"), { recursive: true, encoding: "utf8" })
		.filter((path) => SELF_NAMED.test(path))
		.map((path) => posix.join("tests", path));

/**
 * The names in the process lane's list of a config's `text` that are
 * no file of that plain path, as `isFile` tells one. A name is taken
 * out of the unit lane as a pattern and into the process lane as a
 * file, so a folder of that name leaves both, and so does a suite
 * moved from under its name.
 */
const unplain = (text: string, isFile: (path: string) => boolean): string[] =>
	(listed(text, PROCESS) ?? [])
		.filter((path) => path !== posix.normalize(path) || !isFile(path))
		.map(
			(path) =>
				`${path} is named in PROCESS_TESTS and is no file of that plain path, ` +
				"so no lane runs what it names",
		);

/**
 * Whether `path` under `top` is a file, and no link to one. The gate
 * writes a link out as a file, so there a link reads as one: the
 * header says so among what this doesn't hold.
 */
function isPlainFile(path: string, top = TOP): boolean {
	try {
		return lstatSync(join(top, path)).isFile();
	} catch {
		return false;
	}
}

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
		name: NAME,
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

/** The one entry SMALL is held by, with the entries its two lists have. */
const SMALL_HELD: Held[] = [[digest(SMALL), 1, 2]];

/** SMALL with one more test named at the process lane's end. */
const GROWN = SMALL.replace(
	'two.test.ts",\n];',
	'two.test.ts",\n\t"tests/more.test.ts",\n];',
);

/** SMALL with `old` written as `now`: `old` must be in it. */
function changed(old: string, now: string): string {
	expect(SMALL, `the small config has no ${old}`).toContain(old);
	return SMALL.replace(old, now);
}

/** What the rule finds in a vitest.config.ts of `text` held as SMALL is. */
const finds = (text: string): string =>
	moved(CONFIG, text, SMALL_HELD, GROWS).join("\n");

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
			const grows = file === CONFIG ? GROWS : [];
			const found = moved(file, textOf(file), allowed, grows);

			expect(found, found.join("\n")).toEqual([]);
			expect(
				allowed.length,
				`HELD keeps more than two entries of ${file}: keep the one it has ` +
					"now and, while a change of it waits, the one it is about to have",
			).toBeLessThanOrEqual(2);
		},
	);

	// tests/package/suites/host-suites-run-alone.test.ts says the same
	// of a head by the head's own copy; this is the copy main judges by,
	// and it reads the list's own lines.
	it("has the process lane's list name every whole-host suite, each a file", () => {
		const text = textOf(CONFIG) ?? "";
		const held = (HELD[CONFIG] ?? []).map(([, , tests = 0]) => tests);
		const found = [
			...unnamed(text, namesIn(SUITES)),
			...unplain(text, isPlainFile),
			...added(text, Math.max(...held)),
		];

		expect(found, found.join("\n")).toEqual([]);
	});

	it("has each test that names itself for the process lane a file, in that lane alone", () => {
		const found = astray(selfNamed(), isPlainFile);

		expect(found, found.join("\n")).toEqual([]);
	});

	it("finds no further config at the package's top for vitest to read", () => {
		const found = strays(namesIn("."));

		expect(found, found.join("\n")).toEqual([]);
	});

	it("lets through a script it doesn't hold and an entry added at a list's end", () => {
		expect(emptied(scripted({ "test:more": "vitest run more" }))).toEqual([]);
		expect(finds(SMALL)).toBe("");
		expect(
			finds(changed('\t"package.json",', '\t"package.json",\n\t"more/**",')),
		).toBe("");
		expect(GROWN).not.toBe(SMALL);
		expect(finds(GROWN)).toBe("");
		expect(strays([CONFIG, "vitest.browser.config.ts"])).toEqual([]);
	});

	it("finds a name that runs something else, or beside something", () => {
		expect(emptied(scripted({ knip: "true" })).join("\n")).toBe(
			"scripts.knip is no longer knip --no-progress",
		);
		expect(
			emptied(scripted({ "test:host": "vitest run --project unit" })).join(),
		).toContain("scripts.test:host is no longer PI_HOST_REQUIRED=1 ");
		expect(emptied("{}")).toHaveLength(Object.keys(RUNS).length + 1);
		expect(emptied(scripted({}).replace(NAME, "vitest"))).toEqual([
			`name is no longer ${NAME}, by which nothing a config imports goes`,
		]);
		for (const name of ["prelint", "postload-check", "pretest:host"]) {
			expect(emptied(scripted({ [name]: "x" })).join("\n")).toContain(
				`scripts.${name} is set, which pnpm can run beside`,
			);
		}
	});

	// Each goes a way of its own through what the digest takes in: a
	// line outside the lists, a line among the entries that is no
	// entry, and an entry held that is gone, moved or pushed down.
	it.each([
		["a failed case asked again", changed("retry: 0", "retry: 3")],
		["a comment, which this reads as any line", changed("// The", "// Some")],
		[
			"a pattern among the process lane's tests",
			changed('two.test.ts",\n];', 'two.test.ts",\n\t"tests/**",\n];'),
		],
		[
			"a test taken out of the process lane",
			changed('\t"tests/one.test.ts",\n', ""),
		],
		[
			"a test of the process lane moved to the other list",
			changed('\t"tests/one.test.ts",\n', "").replace(
				'\t"package.json",\n',
				'\t"package.json",\n\t"tests/one.test.ts",\n',
			),
		],
		[
			"a file whose change reran every test taken out",
			changed('\t"package.json",\n', ""),
		],
		[
			"an entry added before a list's end",
			changed(
				'\t"tests/one.test.ts",',
				'\t"tests/more.test.ts",\n\t"tests/one.test.ts",',
			),
		],
	])("finds %s", (_, text) => {
		expect(finds(text)).toContain(
			`${CONFIG} is not as this rule holds it: every line of it counts ` +
				"but for an entry added at the end of a list that may grow, " +
				"of the shape GROWS gives that list.",
		);
	});

	it("finds a list it can't tell the entries of", () => {
		const lost =
			`${CONFIG} doesn't open \`${PROCESS.opens}\` once and close it, ` +
			"so this rule can't tell that list's entries from its other lines. " +
			"Where one of those two lines must change, first land a change " +
			"that takes the list out of GROWS and that has this rule read the " +
			"list by the new line as by the old";

		expect(
			finds(changed('two.test.ts",\n];', 'two.test.ts",\n].slice(0, 1);')),
		).toBe(lost);
		expect(finds(`${SMALL}${PROCESS.opens}\n];\n`)).toBe(lost);
		expect(finds(changed(PROCESS.opens, "const OTHER = ["))).toBe(lost);
	});

	it("says the entry that allows a held file's change, and takes it", () => {
		const text = changed("retry: 0", "retry: 1");
		const now: Held = [digest(text), 1, 2];
		const both = [...SMALL_HELD, now];

		expect(finds(text)).toContain(
			`by putting ${JSON.stringify(now)} in HELD beside the entry`,
		);
		expect(moved(CONFIG, text, both, GROWS)).toEqual([]);
		expect(moved(CONFIG, SMALL, both, GROWS)).toEqual([]);
	});

	// What the header says of an older entry left in HELD: its counts
	// read the file, so a test the newer digest took in is free to go.
	it("lets a test named since the older entry leave while that entry stays", () => {
		const retaken: Held = [digest(GROWN), 1, 3];
		const left = [...SMALL_HELD, retaken];

		expect(moved(CONFIG, GROWN, left, GROWS)).toEqual([]);
		expect(moved(CONFIG, SMALL, left, GROWS)).toEqual([]);
		expect(moved(CONFIG, SMALL, [retaken], GROWS)).toHaveLength(1);
	});

	// The file as it stands is read by the counts of the entry it had,
	// and the file to come by its own: neither entry moves the other.
	it("takes a list that has grown into the entry a change then names", () => {
		const text = GROWN.replace("retry: 0", "retry: 1");
		const now: Held = [digest(text), 1, 3];
		const both = [...SMALL_HELD, now];
		const more = '\t"tests/more.test.ts",\n';

		expect(finds(text)).toContain(`by putting ${JSON.stringify(now)} in`);
		expect(moved(CONFIG, GROWN, both, GROWS)).toEqual([]);
		expect(moved(CONFIG, text, both, GROWS)).toEqual([]);
		expect(moved(CONFIG, text.replace(more, ""), [now], GROWS)).toHaveLength(1);
		expect(
			moved(
				CONFIG,
				text.replace(more, `${more}\t"tests/most.test.ts",\n`),
				[now],
				GROWS,
			),
		).toEqual([]);
	});

	it("counts a list anew once a held entry has left it in two changes", () => {
		const fewer = changed('\t"tests/one.test.ts",\n', "");
		const now: Held = [digest(fewer), 1, 1];
		const grown = fewer.replace("\n];", '\n\t"tests/more.test.ts",\n];');

		expect(finds(fewer)).toContain(`by putting ${JSON.stringify(now)} in`);
		expect(grown).not.toBe(fewer);
		expect(moved(CONFIG, grown, [now], GROWS)).toEqual([]);
	});

	it("finds an entry that counts more of a list than it has, or counts none", () => {
		const right = JSON.stringify(SMALL_HELD[0]);

		expect(
			moved(CONFIG, SMALL, [[digest(SMALL), 1, 5]], GROWS).join(),
		).toContain(`by putting ${right} in`);
		expect(moved(CONFIG, SMALL, [[digest(SMALL)]], GROWS).join()).toContain(
			`by putting ${right} in`,
		);
	});

	it("finds a held file gone, or changed where no list may grow", () => {
		expect(moved(CONFIG, undefined, SMALL_HELD).join()).toContain(
			`${CONFIG} is gone, and this rule holds it`,
		);
		const plugin = "tests/setup/scripts-as-text.ts";
		const held: Held[] = [[digest(SMALL)]];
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
		const elsewhere = changed(`\t"${SUITES}/two.test.ts",\n`, "").replace(
			'\t"package.json",\n',
			`\t"package.json",\n\t"${SUITES}/two.test.ts",\n`,
		);
		expect(unnamed(elsewhere, ["two.test.ts"])).toHaveLength(1);
	});

	it("counts a suite that names itself only where the config takes the name", () => {
		const taken = `${SMALL}${BY_NAME}\n`;

		expect(unnamed(taken, ["x.process.test.ts"])).toEqual([]);
		expect(unnamed(SMALL, ["x.process.test.ts"])).toEqual([
			`${SUITES}/x.process.test.ts is not named in PROCESS_TESTS, so \`pnpm test:host\` runs it no longer`,
		]);
		expect(unnamed(`// ${BY_NAME}\n`, ["x.process.test.ts"])).toHaveLength(1);
		expect(unnamed(taken, ["two.test.ts", "three.test.ts"])).toEqual([
			`${SUITES}/three.test.ts is not in the process lane, so \`pnpm test:host\` runs it no longer: name it *.process.test.ts, and in no list`,
		]);
	});

	it("finds a test named for the process lane that is a folder, or the browser lane's", () => {
		const one = "tests/lib/one.process.test.ts";
		const two = `${BROWSER}/pages/two.process.test.ts`;

		expect(astray([one], () => true)).toEqual([]);
		expect(astray([one, two], (path) => path === two)).toEqual([
			`${one} names itself a process test but is a folder or a link, so no lane runs a test under it: give that name to a file`,
			`${two} names itself a process test under tests/core/browser, so the browser lane would run it as well, and a test has one lane: move it out of that folder or take the name off`,
		]);
		expect(astray([two], () => false)).toHaveLength(2);
	});

	it("finds a name in the process lane's list that is no file of that path", () => {
		expect(unplain(SMALL, () => true)).toEqual([]);
		expect(unplain(SMALL, (path) => path !== "tests/one.test.ts")).toEqual([
			"tests/one.test.ts is named in PROCESS_TESTS and is no file of " +
				"that plain path, so no lane runs what it names",
		]);
		expect(
			unplain(changed('"tests/one.', '"tests/../tests/one.'), () => true),
		).toHaveLength(1);
	});

	it("finds a test named in the process lane's list past those it held", () => {
		const swapped = GROWN.replace('\t"tests/one.test.ts",\n', "");

		expect(added(SMALL, 2)).toEqual([]);
		expect(added(changed('\t"tests/one.test.ts",\n', ""), 2)).toEqual([]);
		expect(added(GROWN, 2)).toEqual([
			"tests/more.test.ts is a new line in PROCESS_TESTS, and that list " +
				"takes none, since two changes that each add a line at its end " +
				"don't merge: name the file NAME.process.test.ts, which puts it " +
				"in the process lane, and take its line out of the list",
		]);
		expect(added(swapped, 2)).toEqual([]);
		expect(finds(swapped)).toContain("is not as this rule holds it");
	});

	it("tells a file from a folder, a link and nothing, where links are kept", async () => {
		const top = await mkdtemp(join(tmpdir(), "plain-"));
		try {
			await writeFile(join(top, "file"), "");
			await mkdir(join(top, "folder"));
			await symlink("file", join(top, "link"));

			expect(
				["file", "folder", "link", "none"].map((name) =>
					isPlainFile(name, top),
				),
			).toEqual([true, false, false, false]);
		} finally {
			await rm(top, { recursive: true, force: true });
		}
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
