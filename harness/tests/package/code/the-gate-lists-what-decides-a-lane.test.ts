/**
 * The files of main that decide what a lane runs are named in
 * `scripts/lanes-decided-by-main.txt`, and nothing else is.
 *
 * A pass names the main it was made against, and main moving a judge
 * under it voids it only where the judge is on that list: one that
 * picks the tests a change reaches, the lane a test runs in, whether
 * test:host is owed, what a run over a join of main and a head runs,
 * or which lanes there are. Every other judge
 * `scripts/judged-by-main.txt` names may move and the pass stands,
 * since what it judges that run judges again by the newer main's
 * copy. So a file left off the list is a lane main changed that an
 * older pass never ran, and a file on it for no reason voids passes
 * that were whole: in the seven days to 18 December 2026, 40
 * landings moved a judge and 16 of them one that decides a lane.
 * This holds the list to the scripts as they stand, both ways.
 *
 * What it reads of a script is whether it starts tests or the check
 * that picks them: vitest, a `pnpm test` word, the check's own
 * program or a lane. Each script that does is on the list or among
 * those weighed and left off below, with why, and a script that comes
 * to start one fails here until it is weighed. It is a guard against
 * forgetting and no fence: a script that picks tests by a word this
 * file doesn't know passes it.
 *
 * The list is read as git reads glob pathspecs from the top of the
 * repository the package is a folder of, one a line, `#` opening a
 * comment, and is asked of a repository made here, so what a line
 * covers is git's word and not this file's.
 *
 * `--changed` runs this file for the scripts it imports below. A
 * change to another script, or to the list alone, is caught where
 * the whole of tests/package runs, as every gate runs it.
 */

import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	fromTop,
	gateList,
	holdingThePackage,
	ranBeside,
	script,
	shells,
} from "../../scripts/support/gate-list.ts";
import { disposeRepo, REAL_GIT_MS } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a
// script it names changes alone.
import "../../../scripts/gate-here.sh";
import "../../../scripts/gate-lanes.sh";
import "../../../scripts/gate-lists.sh";
import "../../../scripts/gate-objects.sh";
import "../../../scripts/hgate-run.sh";
import "../../../scripts/host-gate.sh";
import "../../../scripts/host-run.sh";
import "../../../scripts/lent-check.sh";
import "../../../scripts/lent-check-gate.sh";
import "../../../scripts/lent-check-run.sh";
import "../../../scripts/lent-check-words.sh";
import "../../../scripts/merge-gate.sh";
import "../../../scripts/merged-rules.sh";
import "../../../scripts/related-host.sh";

const NAME = "lanes-decided-by-main.txt";
const LIST = gateList(NAME);
const JUDGES = gateList("judged-by-main.txt");

/**
 * The scripts that start tests and are left off the list, each with
 * why a move of it leaves no older pass short.
 */
const LEFT_OFF: Record<string, string> = {
	"hgate-run.sh":
		"the kept run's own program, laid alone from the main of the minute a run is laid: what its gate runs is the listed scripts', and what its run over a join is given to run is the listed lists'",
	"merge-gate.sh":
		"it runs main's counting rules over what git makes of main and the head and no test a change reaches, and the run over a join runs those rules again by the newer main's copy",
	"host-run.sh":
		"a lent builder's run of test:host, which no gate takes while the package is a folder of its repository",
	"lent-check-words.sh":
		"the words of a lent builder's check, which no gate takes while the package is a folder of its repository",
};

/** A script's lines of code: no comment, and no line that only says something to a reader. */
function code(name: string): string[] {
	const says = /^(?:say|echo|printf|fail|tell|")/;
	return script(name)
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => !line.startsWith("#") && !says.test(line));
}

/**
 * The shell scripts that start tests, or the check that picks them:
 * vitest, a `pnpm test` word, the check's own program, or a lane.
 */
function startingTests(): string[] {
	const starts =
		/\bvitest (?:run|related)\b|"\$vitest" run\b|(?:^|exec )pnpm test(?::[\w-]+)?\b|\bscripts\/lent-check-run\.sh\b|^gate_lane_start /;
	return shells()
		.filter((name) => code(name).some((line) => starts.test(line)))
		.sort();
}

/** The lists of main's a run over a join reads to say what it runs. */
function readOverAJoin(): string[] {
	return [
		...new Set(
			[...script("hgate-run.sh").matchAll(/^\s*\{ by_list \S+ (\S+\.txt) /gm)]
				.map((found) => found[1])
				.filter((name) => name !== undefined),
		),
	].sort();
}

/** The shell scripts the list names, by name. */
const listedShells = (covered: Set<string>): string[] =>
	shells()
		.filter((name) => covered.has(fromTop(`scripts/${name}`)))
		.sort();

describe("the list of what decides a lane's run", () => {
	let repo = "";
	let covered = new Set<string>();
	let judged = new Set<string>();

	beforeAll(async () => {
		repo = await holdingThePackage("lanes-decided-by-main");
		covered = await LIST.namedIn(repo);
		judged = await JUDGES.namedIn(repo);
	}, REAL_GIT_MS);

	afterAll(() => {
		disposeRepo(repo);
	});

	it("holds a path, and every line names one under the package's folder", () => {
		expect(LIST.lines().length, "the list holds no path").toBeGreaterThan(0);
		expect(LIST.outside()).toEqual([]);
	});

	// The repository's own gate lets no early pass stand by a list with
	// a line that names no file main holds, since a file mistyped or
	// renamed would go unread.
	it(
		"names with every line a file the package holds",
		async () => {
			expect(await LIST.namingNothingIn(repo)).toEqual([]);
		},
		REAL_GIT_MS,
	);

	it("names only what main's gate judges by main's own copy", () => {
		expect(judged.size, "what judged-by-main.txt names").toBeGreaterThan(0);
		expect([...covered].filter((path) => !judged.has(path))).toEqual([]);
	});

	it("names every script that starts tests or the check that picks them, but for those weighed and left off", () => {
		const starting = startingTests();
		expect(starting, "the scripts that start tests").toContain(
			"lent-check-run.sh",
		);

		expect(
			starting.filter((name) => !(name in LEFT_OFF)),
			"a script that starts tests is listed, or left off with why",
		).toEqual(listedShells(covered));
		expect(
			Object.keys(LEFT_OFF).filter((name) => !starting.includes(name)),
			"a script left off that starts no test any more",
		).toEqual([]);
	});

	it("names each program a listed script runs from the folder it lies in", () => {
		const programs = ranBeside(listedShells(covered).flatMap(code));
		expect(programs, "what host-gate.sh walks main's tree by").toContain(
			"host-reach.ts",
		);

		expect(
			programs.filter((name) => !covered.has(fromTop(`scripts/${name}`))),
		).toEqual([]);
	});

	it("names each list of main's that a run over a join reads to say what it runs", () => {
		const lists = readOverAJoin();
		expect(lists).toEqual([
			"both-moved-by-rules.txt",
			"both-moved-by-tests.txt",
		]);

		expect(
			lists.filter((name) => !covered.has(fromTop(`scripts/${name}`))),
		).toEqual([]);
	});

	it("names itself, so a landing that takes a line off voids the passes made by it", () => {
		expect([...covered]).toContain(fromTop(`scripts/${NAME}`));
	});

	it("names no judge that decides no lane, nor a file a gate reads of the checkout it judges", () => {
		const others = [
			...Object.keys(LEFT_OFF).map((name) => `scripts/${name}`),
			"scripts/gate-objects.sh",
			"scripts/gate-lists.sh",
			"scripts/gate-here.sh",
			"scripts/lent-check.sh",
			"scripts/judged-by-main.txt",
			"scripts/measure.ts",
			"host/generation",
			"tests/package/code/tests-stay-on.test.ts",
			"tests/package/code/skips-waiting.txt",
			"biome.jsonc",
			"vitest.config.ts",
			"package.json",
		].map(fromTop);
		expect(
			others.filter((path) => !judged.has(path)).sort(),
			"what main's gate reads of the checkout it judges, never of main by its path",
		).toEqual(
			["package.json", "scripts/measure.ts", "vitest.config.ts"].map(fromTop),
		);

		expect(others.filter((path) => covered.has(path))).toEqual([]);
	});

	it("is the list the last gate and a kept run's join ask", () => {
		expect(script("gate-lists.sh")).toContain(`LANES="${NAME}"\n`);
		expect(script("gate-objects.sh")).toContain(
			'lanes_unmoved "$began_on" "$asked_main" || return 1\n',
		);
		expect(script("hgate-run.sh")).toContain(`/scripts/${NAME}\n`);
	});
});
