/**
 * The queue reads heavy work by what it is handed and by nothing of
 * its own: a build tool and a repository it has never heard of are
 * given their turns and refused as any are once a config tells them,
 * and handed none, no program is a place's own builder and no folder
 * a heavy checkout, whatever they are called.
 */

import { describe, expect, it } from "vitest";
import {
	heavyBuildOf,
	heavyBuildRefusal,
	namesHeavyBuild,
} from "../../../../lib/internal/priority/builds-away.ts";
import {
	pushesApart,
	searchesCheckoutWhole,
} from "../../../../lib/internal/priority/heavy-walks.ts";
import {
	EVAL_TESTS_GIB,
	heavyStepAt,
	KIND_SAID,
	kindOf,
	leastGibOfCommand,
	needsGibOfCommand,
	pushesHeavy,
	walkOf,
} from "../../../../lib/internal/priority/queue.ts";
import { runsInCheckout } from "../../../../lib/internal/priority/queued-exec.ts";
import { markedStepsOf } from "../../../../lib/internal/priority/step-variable.ts";
import {
	apartFolders,
	atCheckoutRoot,
	checkoutFolders,
	namesCheckout,
	sharedGit,
	type Told,
} from "../../../../lib/internal/priority/told.ts";
import { BEFORE_TOLD } from "../../../../lib/internal/priority/told-before.ts";

const home = "/home/someone";

/** A place's own build tool, and one that builds its dev environment. */
const BUILDERS = [
	{
		program: "forge",
		builds: ["make", "ship"],
		tests: ["prove"],
		evaluates: { verb: "run", target: ":grades" },
	},
	{ program: "camp", environments: ["pitch"] },
] as const;

/** A repository whose walks are heavy, kept apart on some machines. */
const DEPOT = {
	home: "depot",
	git: "store",
	roots: ["trees/*/work"],
	apart: "/mnt/depot",
} as const;

/** The kind of a walk of a heavy checkout's git objects, as a job carries it. */
const WALK = Object.keys(KIND_SAID).find((kind) => kind.endsWith("-walk"));

const TOLD: Told = { heavyBuilders: BUILDERS, heavyCheckouts: [DEPOT] };
const tree = `${home}/depot/trees/fix/work`;
const inDepot = { ...TOLD, home, cwd: tree };
const elsewhere = { ...TOLD, home, cwd: `${home}/src/tideline` };

/**
 * Every build, test, evaluation and dev environment the queue knew by
 * name before a config told it, as some machine's config still tells.
 */
const NAMED_BEFORE = BEFORE_TOLD.heavyBuilders.flatMap(
	({ program, builds = [], tests = [], environments = [], evaluates }) => [
		...[...builds, ...tests].map((verb) => `${program} ${verb} //a/b:c`),
		...environments.map((verb) => `${program} ${verb}`),
		...(evaluates === undefined
			? []
			: [`${program} ${evaluates.verb} //a/b${evaluates.target}`]),
	],
);

/** The checkout it knew, under the home and where a machine kept it apart. */
const [KNOWN_BEFORE] = BEFORE_TOLD.heavyCheckouts;

describe("a builder the config tells", () => {
	it.each([
		"forge make //a:b",
		"forge ship //a:b",
		"./bin/forge make //a:b",
		"forge --jobs 4 make //a:b",
		"cd x && timeout 600 forge make //a:b 2>&1 | tee out",
		"bash -c 'forge make //a:b'",
		"forge run //a:grades",
	])("waits a build's turn for its build: %s", (command) => {
		expect(kindOf(command, elsewhere)).toBe("build");
	});

	it.each([
		["a verb it wasn't told", "forge query //a:b"],
		["its test, which takes no turn of its own", "forge prove //a:b"],
		["its help", "forge --help make"],
		["a verb that only begins as one", "forge makes //a:b"],
		["a program that only begins as it", "forgery make //a:b"],
		["its name as a file moved", "mv forge make"],
		["its name in a quoted word", "echo 'forge make //a:b'"],
		["a run of a target ending otherwise", "forge run //a:grades2"],
	])("takes no turn for %s: %s", (_what, command) => {
		expect(kindOf(command, elsewhere)).toBeUndefined();
	});

	// The shape a config is read by takes a dot and a plus in a name
	// (workplace/heavy.ts), and each word is put into a pattern, where
	// either would stand for more than itself.
	it("is read letter for letter, a dot and a plus as themselves", () => {
		const dotted = {
			home,
			cwd: `${home}/src/tideline`,
			heavyBuilders: [
				{
					program: "g++.12",
					builds: ["all"],
					evaluates: { verb: "run", target: ":a.b" },
				},
			],
			heavyCheckouts: [{ home: "depot", roots: ["trees/*/w.k"] }],
		};

		expect(kindOf("g++.12 all", dotted)).toBe("build");
		expect(kindOf("g++x12 all", dotted)).toBeUndefined();
		expect(kindOf("ggg.12 all", dotted)).toBeUndefined();
		expect(leastGibOfCommand("g++.12 run //x:a.b", dotted)).toBe(
			EVAL_TESTS_GIB,
		);
		expect(leastGibOfCommand("g++.12 run //x:axb", dotted)).toBe(0);
		expect(
			atCheckoutRoot(`${home}/depot/trees/fix/w.k`, dotted),
			"the root as told",
		).toBe(true);
		expect(
			atCheckoutRoot(`${home}/depot/trees/fix/wxk`, dotted),
			"another letter where the dot is",
		).toBe(false);
	});

	// The queue names the step its heavy work runs in, as a variable
	// said for that step is read by (cores-said.ts).
	it("is the heavy step of a command that runs it", () => {
		const command = "cd x && forge make //a:b";
		const steps = markedStepsOf(command);

		expect(heavyStepAt(steps, command, elsewhere)).toBe(1);
		expect(heavyStepAt(steps, command, { home })).toBeUndefined();
	});

	it("holds its run of evaluation tests to their memory", () => {
		const grades = "forge run //a:grades";

		expect(leastGibOfCommand(grades, TOLD)).toBe(EVAL_TESTS_GIB);
		expect(needsGibOfCommand("build", grades, TOLD)).toBe(EVAL_TESTS_GIB);
		expect(leastGibOfCommand("forge make //a:b", TOLD)).toBe(0);
		expect(leastGibOfCommand(grades), "told none").toBe(0);
	});

	it.each([
		"forge make //a:b",
		"forge prove //a:b",
		"cd /tmp && forge ship //a:b",
	])(
		"is refused on the person's own machine, wherever it runs: %s",
		(command) => {
			const own = { ...elsewhere, machine: "tern", ownMachine: "tern" };
			const why = heavyBuildRefusal(command, own);

			expect(namesHeavyBuild(command, TOLD), command).toBe(true);
			expect(why).toContain("is a heavy build, refused on tern");
			expect(why).toContain("A forge make, ship or prove runs in a cloud room");
			expect(why).toContain("and forge's verbs that build nothing.");
			expect(
				heavyBuildRefusal(command, { ...own, machine: "skiff" }),
				"on another machine",
			).toBeUndefined();
		},
	);

	it("builds a dev environment only where the shell stands in a heavy checkout", () => {
		expect(heavyBuildOf("camp pitch", inDepot)).toMatchObject({ by: "dev" });
		expect(heavyBuildOf("camp pitch", elsewhere)).toBeUndefined();
		expect(heavyBuildOf("camp strike", inDepot)).toBeUndefined();
	});
});

describe("a checkout the config tells", () => {
	it("gives git's walks of its objects a walk's turn", () => {
		for (const walking of [
			"git fetch origin main",
			"git push origin HEAD:refs/heads/x",
			"git rebase origin/main",
			`git -C ${tree} gc --auto`,
			"cd ~/depot/trees/fix/work && git pull --rebase",
		]) {
			expect(walkOf(walking, inDepot), walking).toBeDefined();
			expect(kindOf(walking, inDepot), walking).toBe(WALK);
		}
		expect(walkOf("git fetch origin main", inDepot)).toBe("main-fetch");
		expect(walkOf("git fetch origin main", elsewhere)).toBeUndefined();
		expect(pushesHeavy("git push origin x", inDepot), "a push from it").toBe(
			true,
		);
	});

	it("leaves the same walks alone in any other folder", () => {
		expect(kindOf("git fetch origin main", elsewhere)).toBeUndefined();
		expect(
			pushesHeavy("git push origin x", elsewhere),
			"a push elsewhere",
		).toBe(false);
		// A folder that only begins as the checkout's is another.
		expect(
			kindOf("git fetch", { ...TOLD, home, cwd: `${home}/depot-notes` }),
		).toBeUndefined();
	});

	it("reads a search from its folder or a told root as one of the whole checkout", () => {
		const searched = (cwd: string) =>
			searchesCheckoutWhole("rg needle", { ...TOLD, home, cwd });

		expect({
			folder: searched(`${home}/depot`),
			root: searched(tree),
			within: searched(`${tree}/lib`),
			besideRoot: searched(`${home}/depot/trees/fix`),
			elsewhere: searched(`${home}/src/tideline`),
		}).toEqual({
			folder: true,
			root: true,
			within: false,
			besideRoot: false,
			elsewhere: false,
		});
		expect(kindOf("rg needle", inDepot)).toBe("build");
		expect(
			atCheckoutRoot(`${home}/depot/trees/a/b/work`, inDepot),
			"a root's star is one folder",
		).toBe(false);
	});

	it("refuses a Nix build in it on the person's own machine", () => {
		const own = { machine: "tern", ownMachine: "tern" };

		expect(
			heavyBuildRefusal("nix build .#x", { ...inDepot, ...own }),
		).toContain("`nix build .#x` is a heavy build, refused on tern");
		expect(
			heavyBuildRefusal("nix build ~/depot/trees/fix/work#x", {
				...elsewhere,
				...own,
			}),
		).toContain("is a heavy build, refused on tern");
		expect(
			heavyBuildRefusal("nix build .#x", { ...elsewhere, ...own }),
		).toBeUndefined();
	});

	it("is named by the home or by its path under it", () => {
		const names = (words: string) => namesCheckout(words, inDepot);

		expect(
			[
				"~/depot/trees/fix",
				"$HOME/depot",
				"${HOME}/depot#x",
				`${home}/depot/x`,
			].map(names),
		).toEqual([true, true, true, true]);
		expect(["~/depot-notes", "/srv/depot/x", "depot"].map(names)).toEqual([
			false,
			false,
			false,
		]);
	});

	it("is pushed from apart only where a machine keeps it outside the home", () => {
		const push = "git -C /mnt/depot/trees/fix/work push origin x";

		expect(apartFolders(inDepot)).toEqual(["/mnt/depot"]);
		expect(pushesApart(push, elsewhere), "from where it is kept apart").toBe(
			true,
		);
		expect(pushesApart("git push origin x", inDepot), "from the home's").toBe(
			false,
		);
		// Its home's folder is that very place, so nothing is apart.
		expect(apartFolders({ ...TOLD, home: "/mnt" })).toEqual([]);
		expect(
			pushesApart(push, { ...TOLD, home: "/mnt" }),
			"apart is the home's own folder",
		).toBe(false);
	});

	it("is where a git handed its folder runs in its tree", () => {
		const checkouts = checkoutFolders(inDepot);

		expect(checkouts).toEqual([`${home}/depot`]);
		expect({
			inTree: runsInCheckout(["-C", tree, "push"], checkouts),
			inFolder: runsInCheckout(["-C", `${home}/depot`, "fetch"], checkouts),
			elsewhere: runsInCheckout(["-C", `${home}/src/x`, "push"], checkouts),
			handedNoFolder: runsInCheckout(["push", tree], checkouts),
			toldNoCheckout: runsInCheckout(["-C", tree, "push"], []),
		}).toEqual({
			inTree: true,
			inFolder: true,
			elsewhere: false,
			handedNoFolder: false,
			toldNoCheckout: false,
		});
	});
});

describe("the one repository a fetch of main is answered from", () => {
	const annex = { home: "src/annex", git: ".git" };

	it("is the git of the one checkout, where it tells one", () => {
		expect(sharedGit(inDepot)).toBe(`${home}/depot/store`);
	});

	// A fetch of main is known by its command and not by its folder, so
	// with two checkouts one's fetch would be answered by the other's:
	// each takes its own turn, whether or not the second tells a git.
	it("is none where no checkout tells a git, or more than one is told", () => {
		expect(
			sharedGit({ home, heavyCheckouts: [DEPOT, { home: "src/annex" }] }),
		).toBeUndefined();
		expect(
			sharedGit({ home, heavyCheckouts: [{ home: "src/annex" }, DEPOT] }),
		).toBeUndefined();
		expect(sharedGit({ home })).toBeUndefined();
		expect(sharedGit({ home, heavyCheckouts: [] })).toBeUndefined();
		expect(
			sharedGit({ home, heavyCheckouts: [{ home: "depot" }] }),
		).toBeUndefined();
		expect(sharedGit({ home, heavyCheckouts: [DEPOT, annex] })).toBeUndefined();
	});

	it("leaves each of two checkouts its own walks", () => {
		const both = { home, heavyCheckouts: [DEPOT, annex] };

		expect(kindOf("git fetch", { ...both, cwd: `${home}/src/annex/lib` })).toBe(
			WALK,
		);
		expect(kindOf("git fetch", { ...both, cwd: tree })).toBe(WALK);
		expect(
			kindOf("git fetch", { ...both, cwd: `${home}/src` }),
		).toBeUndefined();
	});
});

// The package holds no build tool's name and no repository's: what a
// machine's config doesn't tell isn't heavy here, whatever it is
// called. Only what reads a machine's config falls back on what the
// queue knew before (told-workplace-heavy.test.ts).
describe("a machine told no heavy work, or another place's", () => {
	const own = { machine: "tern", ownMachine: "tern" };
	const before = `${home}/${KNOWN_BEFORE?.home}/trees/fix/src`;

	it.each([
		["none", {}],
		["empty lists", { heavyBuilders: [], heavyCheckouts: [] }],
		["another place's", TOLD],
	] as const)(
		"reads no program as a place's own builder, told %s",
		(_how, told) => {
			for (const command of NAMED_BEFORE) {
				const where = { ...told, home, cwd: before };
				expect(kindOf(command, where), command).toBeUndefined();
				expect(leastGibOfCommand(command, told), command).toBe(0);
				expect(
					heavyBuildRefusal(command, { ...where, ...own }),
					command,
				).toBeUndefined();
			}
		},
	);

	it.each([
		["none", {}],
		["empty lists", { heavyBuilders: [], heavyCheckouts: [] }],
		["another place's", TOLD],
	] as const)("reads no folder as a heavy checkout, told %s", (_how, told) => {
		const where = { ...told, home, cwd: before };

		expect(kindOf("git fetch origin main", where)).toBeUndefined();
		expect(kindOf("git push origin x", where)).toBeUndefined();
		expect(kindOf("rg needle", where)).toBeUndefined();
		expect(pushesHeavy("git push origin x", where), "a push from it").toBe(
			false,
		);
		expect(
			pushesApart(`git -C ${KNOWN_BEFORE?.apart}/x push origin y`, where),
			"a push from where it was kept apart",
		).toBe(false);
		expect(
			heavyBuildRefusal("nix build .#x", { ...where, ...own }),
		).toBeUndefined();
	});

	// A folder only a wrapper's hidden options name is in doubt, and a
	// doubt reads as a heavy checkout only where the machine has one.
	it("reads no folder in doubt as a heavy checkout, told builders and no checkout", () => {
		const doubted = "bwrap --args 3 nix build .#x 3<args.bin";
		const where = { home, cwd: `${home}/notes`, ...own };

		expect(
			heavyBuildRefusal(doubted, { ...where, ...TOLD }),
			"in doubt beside a checkout",
		).toBeDefined();
		expect(
			heavyBuildRefusal(doubted, {
				...where,
				heavyBuilders: BUILDERS,
				heavyCheckouts: [],
			}),
		).toBeUndefined();
	});

	it("reads what it knew before as heavy only when handed it", () => {
		const where = { ...BEFORE_TOLD, home, cwd: before };

		// Two builds and a test, its run of evaluation tests, and a dev
		// environment: each waits a build's turn or is refused here.
		expect(
			NAMED_BEFORE.map(
				(command) =>
					kindOf(command, where) ??
					(heavyBuildRefusal(command, { ...where, ...own }) && "refused"),
			),
		).toEqual(["build", "build", "refused", "build", "refused"]);
		expect(kindOf("git fetch origin main", where)).toBe(WALK);
	});

	it("reads no command as one that could build heavily, told nothing", () => {
		for (const command of [...NAMED_BEFORE, "nix build .#x", "forge make"]) {
			expect(namesHeavyBuild(command, {}), command).toBe(false);
		}
		expect(checkoutFolders({ home })).toEqual([]);
		expect(apartFolders({ home })).toEqual([]);
	});
});
