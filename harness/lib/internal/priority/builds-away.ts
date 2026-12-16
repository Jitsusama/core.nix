/**
 * Where a place's heavy builds go: never on the person's own machine,
 * whose cores are his programs'. A word saying so didn't hold: on 3
 * December three builds of one large repository ran on the desktop by
 * lanes that judged them light, taking the load to 38 and the CPU
 * pressure to 58% while the Nix daemon compiled Rust on 3.4 cores
 * (K205V7, WCJQSG 833a4e81). So the shell's call is refused there,
 * naming where it goes instead. Which programs are a place's own
 * builders, and which folders hold its heavy checkouts, is the
 * machine's config's to tell (told.ts): told neither, nothing is
 * refused.
 */

import { homedir } from "node:os";
import { resolve } from "node:path";
import type { HeavyBuilder } from "../workplace/heavy.ts";
import { isOwnMachine } from "../workplace/workplace.ts";
import { ANY_BELOW, UNKNOWN_FOLDER } from "./bwrap-folder.ts";
import { devEnvOf, NAMED_ELSEWHERE } from "./dev-envs.ts";
import type { Where } from "./heavy-walks.ts";
import { NIX_FAST_BUILD, THERE_HERE } from "./needs.ts";
import { programsRun } from "./programs-run.ts";
import { MOST_SHELLS_DEEP, shellBodies } from "./shell-bodies.ts";
import {
	markedRunSteps,
	programPart,
	type RunStep,
	throughSubshells,
} from "./steps.ts";
import {
	builderOf,
	checkoutFolders,
	escapeRegExp,
	isUnder,
	namesCheckout,
	type Told,
	toldBuilderNames,
	toldEnvironments,
} from "./told.ts";
import { OPENING } from "./walk-steps.ts";
import { movedFolders, wrappedPrograms } from "./wrapped-program.ts";

/** Nix's programs that build, read past any wrapper beside the told builders. */
const NIX_BUILDERS: readonly string[] = [
	"nix",
	"nix-build",
	"nix-fast-build",
	"nom",
];

/**
 * A Nix build or check by program, past options of up to two words each
 * (`--option tarball-ttl 86400`), none of them the verb itself: nix's
 * own, nom's, which wraps it, and nix-build. One asking only for help
 * builds nothing.
 */
const NIX_BUILDS =
	/^\s*(?:\S*\/)?(?![^\n|]*[ \t](?:--help|-h)(?![\w-]))(?:(?:nix|nom)(?:[ \t]+-\S+(?:[ \t]+(?!build(?![\w-])|flake(?![\w-]))[^\s-]\S*){0,2})*[ \t]+(?:build|flake[ \t]+check)(?![\w-])|nix-build(?![\w.-]))/;

/** `nix-offload there --here`, which builds on this machine after all. */
const BUILDS_HERE_AFTER_ALL = new RegExp(THERE_HERE);

/**
 * A step that is a `cd` or a `pushd`, past a subshell's or a group's
 * opening and an option, with the folder it names, if it names one. Its
 * redirects are taken away first ({@link REDIRECTS}).
 */
const CD = /^\s*(?:cd|pushd)(?:\s+-[LPe@]+)*(?:\s+(?<to>[^\s;&|)]+))?[\s)}]*$/;

/** A step's redirects, as `>/dev/null` and `2>&1`, which move nothing. */
const REDIRECTS = /\s+\d*(?:>>?|<|>&|<&)\s*(?:&?\d+|\S+)/g;

/** A word's quotes, which the shell takes away. */
const QUOTES = /^(['"])(?<within>.*)\1$/;

/** The heavy build a command runs, and by what. */
export interface HeavyBuild {
	/** The program that builds, as written. */
	readonly run: string;
	/** A told builder, a Nix build in a heavy checkout, or a dev environment of one. */
	readonly by: "builder" | "nix" | "dev";
	/** The told builder, where it is by one. */
	readonly builder?: HeavyBuilder;
}

/**
 * The heavy build a command runs here, read as the queue reads work:
 * where the shell runs it, past prefixes, within `find -exec`, a
 * substitution and `bash -c`, never in quotes, a heredoc or a step
 * sent elsewhere (`nix-offload there`, `ssh`). A told builder is its
 * place's own, so any build or test by one counts, wherever it runs; a
 * Nix build or check counts where it runs in a heavy checkout's folder,
 * by `cd` or by where the session stands, or names one in its words.
 * Nothing for anything else.
 */
export function heavyBuildOf(
	command: string,
	where: Where = { home: homedir() },
): HeavyBuild | undefined {
	return heavyBuildWithin(command, where, 0);
}

/** {@link heavyBuildOf}, read `depth` shells in. */
function heavyBuildWithin(
	command: string,
	where: Where,
	depth: number,
): HeavyBuild | undefined {
	const folders = checkoutFolders(where);
	const inHeavy = (path: string) => isUnder(folders, path);
	const builders = new Set([
		...NIX_BUILDERS,
		...toldBuilderNames(where.heavyBuilders),
	]);
	const environments = toldEnvironments(where.heavyBuilders);
	// A folder anywhere below one may be in a heavy checkout where that
	// one is, or holds it (round 000036 on #2789, F4).
	const mayHoldHeavy = (here: string, folder: string) => {
		const said = folder.slice(0, -ANY_BELOW.length);
		// One only the shell can name may hold it.
		if (/[$`]/.test(said.replace(/^(?:~|\$HOME|\$\{HOME\})(?=\/|$)/u, "")))
			return true;
		const top = movedTo(here, said, where.home);
		const below = top === "/" ? top : `${top}/`;
		return inHeavy(top) || folders.some((one) => one.startsWith(below));
	};
	const namesHeavy = (words: string) => namesCheckout(words, where);
	// Where each step runs, followed from step to step as each `cd`
	// moves it, so a build after a `cd` out of a heavy checkout is left
	// alone and one after a `cd` into it is not, wherever the session
	// stands. A subshell's cd moves only the steps within it.
	const found = throughSubshells<RunStep, string, HeavyBuild | undefined>(
		markedRunSteps(command),
		where.cwd ?? where.home,
		({ step }, here) => {
			const moved = cdTo(step, here, where.home);
			if (moved !== undefined) return [undefined, moved] as const;
			const inHeavyHere = inHeavy(here);
			// Sent elsewhere by its words, and so never among the programs run
			// here, yet it builds here after all.
			if (
				BUILDS_HERE_AFTER_ALL.test(step) &&
				(inHeavyHere || namesHeavy(step))
			) {
				return [{ run: step.trim(), by: "nix" }, here] as const;
			}
			// The queue reads past a `nix develop -c`, so its own words are
			// read here first. A dev environment is read in the step as
			// written too, wrappers the queue strips and all.
			const programs = [programPart(step), ...programsRun(step)];
			for (const program of [step, ...programs]) {
				const env = devEnvOf(program, environments);
				if (
					env !== undefined &&
					((inHeavyHere && env.here) ||
						(env.own !== undefined && namesHeavy(env.own)))
				) {
					return [{ run: program.trim(), by: "dev" }, here] as const;
				}
			}
			// The queue strips only the wrappers it names bare, and may leave a
			// wrapper's option behind, so the step as written is read too, each
			// past every wrapper, by path and with options of its own. A
			// wrapper that moves the build into a heavy checkout, as `env -C`
			// and `systemd-run --working-directory=` naming a folder in one
			// do, builds there (round 000020 on #2764, C).
			const wrapped = [step, ...programs].flatMap((typed) => {
				const all = typed.trim().split(/\s+/);
				return wrappedPrograms(typed, builders).map((words) => {
					const before = all.slice(0, all.length - words.length);
					// The folder it is moved to, a relative one read from here, as
					// `cd` is (round 000001 on #2765, E); any other word naming a
					// heavy checkout moves nothing (G). One only the shell can work
					// out moves it there where it names one by home or by path
					// (round 000015 on #2768, B). A bwrap with no `--chdir` keeps
					// where it stands. A relative folder a bwrap mounts from a
					// folder in doubt may be anywhere, a heavy checkout too (round
					// 000008 on #2776, C). No folder is in doubt on a machine with
					// no heavy checkout.
					const moved =
						folders.length > 0 &&
						movedFolders(before, here, where.home).some(
							(folder) =>
								folder === UNKNOWN_FOLDER ||
								(folder.endsWith(ANY_BELOW) && mayHoldHeavy(here, folder)) ||
								inHeavy(movedTo(here, folder, where.home)) ||
								namesHeavy(folder),
						);
					return { words, moved };
				});
			});
			for (const { words, moved } of wrapped) {
				const program = words.join(" ");
				const builder = builderOf(program, where.heavyBuilders);
				if (builder !== undefined) {
					return [
						{ run: program.trim(), by: "builder", builder },
						here,
					] as const;
				}
				const builds = NIX_BUILDS.test(program) || NIX_FAST_BUILD.test(program);
				if (
					builds &&
					(((inHeavyHere || moved) && buildsHere(program)) ||
						namesHeavy(program))
				) {
					return [{ run: program.trim(), by: "nix" }, here] as const;
				}
			}
			return [undefined, here] as const;
		},
	).find((build): build is HeavyBuild => build !== undefined);
	if (found !== undefined) return found;
	const here = standingAfter(command, where);
	if (depth >= MOST_SHELLS_DEEP) return undefined;
	// A step's quotes are blanked, so each shell's body is found in the
	// whole command, and run where the steps before it left the shell.
	let from = 0;
	for (const body of shellBodies(command)) {
		const at = command.indexOf(body, from);
		if (at >= 0) from = at + body.length;
		const cwd = at < 0 ? here : standingAfter(command.slice(0, at), where);
		const within = heavyBuildWithin(body, { ...where, cwd }, depth + 1);
		if (within !== undefined) return within;
	}
	return undefined;
}

/**
 * Whether a Nix build builds the flake where the shell stands: naming
 * none, or one by `.` or `#`, rather than every one by its place.
 * nix-build reads the folder's default.nix, so it always does.
 */
function buildsHere(program: string): boolean {
	const words = program.trim().split(/\s+/);
	if (/(?:^|\/)nix-build$/.test(words[0] ?? "")) return true;
	const verb = words.findIndex((word) => word === "build" || word === "check");
	const named = words
		.slice(verb + 1)
		.filter((word) => !word.startsWith("-"))
		.map((word) => word.replace(/^['"]|['"]$/g, ""));
	return (
		named.length === 0 || named.some((word) => !NAMED_ELSEWHERE.test(word))
	);
}

/** Where a shell stands once the steps of `before` have run. */
function standingAfter(before: string, where: Where): string {
	const start = where.cwd ?? where.home;
	const stands = throughSubshells(
		markedRunSteps(before),
		start,
		({ step }, here) => {
			const moved = cdTo(step, here, where.home) ?? here;
			return [moved, moved] as const;
		},
	);
	return stands.at(-1) ?? start;
}

/** Where a `cd` step leaves a shell standing at `here`, or nothing for any other step. */
function cdTo(step: string, here: string, home: string): string | undefined {
	// The step itself, or the program it runs, as `X=$(cd dir` runs a cd.
	for (const said of [step, ...programsRun(step)]) {
		const bare = said.replace(REDIRECTS, "").trim().replace(OPENING, "");
		const cd = CD.exec(bare);
		if (cd !== null) return movedTo(here, cd.groups?.to, home);
	}
	return undefined;
}

/**
 * Where a `cd` to `to` leaves a shell standing at `here`: home when it
 * names nothing, and where it was when it names a folder only the shell
 * could work out, as `cd -` and `cd "$dir"` do.
 */
function movedTo(here: string, to: string | undefined, home: string): string {
	if (to === undefined) return home;
	const word = QUOTES.exec(to)?.groups?.within ?? to;
	const expanded = word.replace(/^(?:~|\$HOME|\$\{HOME\})(?=\/|$)/u, home);
	if (expanded === "-" || expanded.includes("$")) return here;
	return resolve(here, expanded);
}

/** A machine, and the one its person sits at as its config tells it. */
export interface OwnMachineWhere {
	/** The machine's name. */
	readonly machine: string;
	/**
	 * The person's own machine, by the name the package config's
	 * `workplace` section tells (`lib/internal/workplace`), or nothing on
	 * a machine told none.
	 */
	readonly ownMachine?: string;
}

/**
 * Whether a machine sends heavy builds away: the person's own does,
 * where every build and test goes to a lent builder or a cloud machine
 * (WCJQSG f5de2af0, e6d4cd5d). Nothing there is exempt: the
 * integration cell's capped evaluation is of the machine's own system,
 * and its builds run inside scripts a unit starts, which this never
 * reads (16V6F4, 4 December). An `elsewhere run` that would stay is
 * refused on the same machine (`elsewhere-here.ts`). The package holds
 * no machine's name, so a machine told none sends nothing away: it
 * can't tell it is the person's own. The two names are compared as
 * the config's reader compares them, a label's case apart.
 */
export function sendsBuildsAway(where: OwnMachineWhere): boolean {
	return isOwnMachine(where.machine, where.ownMachine);
}

/**
 * Whether a command could run a heavy build at all: on a machine told a
 * heavy builder or checkout, it holds the name of a program that
 * builds (each of {@link NIX_BUILDERS}, which a `nix-offload` holds
 * too, and each told builder's), however the name is quoted or broken
 * over lines: a quote within it, the `$` of a `$'...'` with it, and a
 * backslash are taken away first, as the shell takes them (council
 * 000028, F52). The cheap reading made before any other, since every
 * shell call on every machine is asked and nearly none builds
 * anything. An environment builder's name that a slash follows is a
 * folder, which runs no program: a name that is also a folder under
 * the root is in most commands that way.
 */
export function namesHeavyBuild(command: string, told: Told): boolean {
	const { heavyBuilders = [], heavyCheckouts = [] } = told;
	if (heavyBuilders.length === 0 && heavyCheckouts.length === 0) return false;
	const bare = command.replace(/\\\r?\n/gu, "").replace(/\$?["']|\\/gu, "");
	return (
		NIX_BUILDERS.some((name) => bare.includes(name)) ||
		[...toldBuilderNames(heavyBuilders)].some((name) => bare.includes(name)) ||
		[...toldEnvironments(heavyBuilders).keys()].some((name) =>
			new RegExp(`${escapeRegExp(name)}(?!\\/)`, "u").test(bare),
		)
	);
}

/** The longest a refused build is quoted, cut past it. */
const MOST_QUOTED = 120;

/** Where a command is read, and on which machine. */
interface MachineWhere extends Where, OwnMachineWhere {}

/** Why each kind of heavy build is refused here, ending its first sentence. */
const CORES =
	"whose cores are the person's own programs': on 3 December three such builds here took the load to 38 and the CPU pressure to 58%.";
const WHY: Readonly<Record<HeavyBuild["by"], string>> = {
	dev: "whose Nix daemon sends a dev environment's build to a lent builder with its inputs, over the person's home line: on 4 December one such build sent about 580 MB.",
	builder: CORES,
	nix: CORES,
};

/** `words` as a sentence lists them: `a`, `a or b`, `a, b or c`. */
function anyOfSaid(words: readonly string[]): string {
	const last = words.at(-1) ?? "";
	return words.length < 2
		? last
		: `${words.slice(0, -1).join(", ")} or ${last}`;
}

/** Where each kind of heavy build goes instead, in a sentence or two. */
function goes(build: HeavyBuild): string {
	if (build.by === "dev") {
		return "Build, test and use the dev environment in a cloud room, started with mesh_sprout, naming its folder. Its source can still be read and edited here.";
	}
	if (build.by === "nix" || build.builder === undefined) {
		return "A Nix build or check there goes to a lent builder from its tree: `cd <tree> && nix-offload there --changed` for the checks the tree's commits touch, or `nix-offload there <drv>^*` for one derivation, evaluated first with `nix eval --raw <flake>#<attribute>.drvPath`. Or run it in a cloud room, started with mesh_sprout.";
	}
	const { program, builds = [], tests = [] } = build.builder;
	return `A ${program} ${anyOfSaid([...builds, ...tests])} runs in a cloud room, which holds its checkout: start the work there with mesh_sprout, naming its folder, and run it in that session.`;
}

/** What still runs here, as a refusal's last sentence. */
function reads(build: HeavyBuild): string {
	const nix = "nix eval, nix path-info and nix derivation show";
	return build.builder === undefined
		? `Reads still run here: ${nix}.`
		: `Reads still run here: ${nix}, and ${build.builder.program}'s verbs that build nothing.`;
}

/**
 * Why `command` is refused on `where.machine`, or nothing: it runs a
 * heavy build ({@link heavyBuildOf}) on a machine that sends them
 * away. Reads, such as a told builder's queries, `nix eval` and `nix
 * path-info`, and anything sent elsewhere, go ahead.
 */
export function heavyBuildRefusal(
	command: string,
	where: MachineWhere,
): string | undefined {
	if (!sendsBuildsAway(where)) return undefined;
	const build = heavyBuildOf(command, where);
	if (build === undefined) return undefined;
	const quoted =
		build.run.length > MOST_QUOTED
			? `${build.run.slice(0, MOST_QUOTED - 3)}...`
			: build.run;
	return `\`${quoted}\` is a heavy build, refused on ${where.machine}, ${WHY[build.by]} ${goes(build)} ${reads(build)}`;
}
