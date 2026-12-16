/**
 * What a machine's config tells the queue of its place, and the
 * patterns a command is read by for it.
 *
 * The package names no project, no build tool of a place's own and no
 * repository, so the queue is handed them: the projects whose runs
 * are timed (`lib/internal/workplace/workplace.ts`), and the heavy
 * builders and heavy checkouts (`lib/internal/workplace/heavy.ts`).
 * They are handed on as an argument to whatever reads a command, never
 * read as a module loads, and left out, a command is read as on a
 * machine told nothing: no folder is a timed project's or a heavy
 * checkout's, and no program a place's own builder.
 *
 * The config holds every word here to letters a pattern takes as they
 * are written, and each is still escaped, so a list handed in by
 * anything else reads as its words and no more. A list's patterns are
 * made once and kept by the list itself.
 */

import { join } from "node:path";
import type { Heavy, HeavyBuilder, HeavyCheckout } from "../workplace/heavy.ts";
import type { Workplace } from "../workplace/workplace.ts";

/** What the queue is told of the place a command runs at. */
export type Told = Pick<Workplace, "timedProjects"> & Heavy;

/** `text` as a pattern that matches it and nothing else. */
export function escapeRegExp(text: string): string {
	return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** `words` as a pattern matching any one of them. */
function anyOf(words: readonly string[]): string {
	return words.map(escapeRegExp).join("|");
}

/** What is worked out of a list once, kept by the list. */
function kept<List extends object, Made>(
	make: (list: List) => Made,
): (list: List | undefined) => Made | undefined {
	const made = new WeakMap<List, Made>();
	return (list) => {
		if (list === undefined) return undefined;
		if (!made.has(list)) made.set(list, make(list));
		return made.get(list);
	};
}

/**
 * A builder run for one of `verbs`, read from the start of the program
 * a step runs: by its name or its path through a bin folder, past its
 * own options, each with its value if it takes one. Its words are
 * spaced within the step, so they never cross the line that joins two,
 * and one asked for its help runs nothing. An option's name opens with
 * a word character, so `--ab` reads only one way, and the help is
 * looked for only once a space follows the program, so a step of words
 * that only begin as its name isn't scanned again from each. `after`
 * is what may not follow the verb.
 */
function runsVerb(
	program: string,
	verbs: readonly string[],
	after: string,
): RegExp {
	return new RegExp(
		String.raw`^\s*(?:\S*\/\.?bin\/)?${escapeRegExp(program)}(?=[ \t])(?![^\n|]*[ \t](?:--help|-h)(?![\w-]))(?:[ \t]+--?\w[\w-]*(?:=\S+|[ \t]+[^\s-]\S*)?)*[ \t]+(?:${anyOf(verbs)})${after}`,
	);
}

/** Each told builder's build, as the queue reads one for its turn. */
const buildPatterns = kept((builders: readonly HeavyBuilder[]) =>
	builders.flatMap(({ program, builds }) =>
		builds === undefined ? [] : [runsVerb(program, builds, "(?![\\w-])")],
	),
);

/**
 * Whether a program a step runs is a told builder's build, which
 * waits a build's turn. Its tests take none of their own.
 */
export function buildsByTold(
	program: string,
	builders: readonly HeavyBuilder[] | undefined,
): boolean {
	return buildPatterns(builders)?.some((runs) => runs.test(program)) ?? false;
}

/** Each told builder with its build or test, as a refusal reads one. */
const heavyPatterns = kept((builders: readonly HeavyBuilder[]) =>
	builders.flatMap((builder) => {
		const verbs = [...(builder.builds ?? []), ...(builder.tests ?? [])];
		return verbs.length === 0
			? []
			: [
					{
						builder,
						runs: runsVerb(builder.program, verbs, "(?![\\w/-])"),
					},
				];
	}),
);

/**
 * The told builder a program a step runs builds or tests with, which
 * the person's own machine sends away, or nothing.
 */
export function builderOf(
	program: string,
	builders: readonly HeavyBuilder[] | undefined,
): HeavyBuilder | undefined {
	return heavyPatterns(builders)?.find(({ runs }) => runs.test(program))
		?.builder;
}

/** A told builder's run of evaluation tests, by its verb and how its target's name ends. */
const evaluatesPattern = kept((builders: readonly HeavyBuilder[]) => {
	const runs = builders.flatMap(({ program, evaluates }) =>
		evaluates === undefined
			? []
			: [
					String.raw`\b${escapeRegExp(program)}\s+${escapeRegExp(evaluates.verb)}\s+\S*${escapeRegExp(evaluates.target)}(?!\w)`,
				],
	);
	return runs.length === 0 ? undefined : new RegExp(runs.join("|"));
});

/**
 * The pattern of a told builder's run of evaluation tests, as a
 * program, or nothing where none is told one.
 */
export function evaluatesByTold(
	builders: readonly HeavyBuilder[] | undefined,
): RegExp | undefined {
	return evaluatesPattern(builders);
}

/** The names of the told builders that build or test. */
const builderNames = kept(
	(builders: readonly HeavyBuilder[]) =>
		new Set(
			builders
				.filter(({ builds, tests }) => builds ?? tests)
				.map(({ program }) => program),
		),
);

/** The told builders that build or test, by name. */
export function toldBuilderNames(
	builders: readonly HeavyBuilder[] | undefined,
): ReadonlySet<string> {
	return builderNames(builders) ?? NONE;
}

/** No name. */
const NONE: ReadonlySet<string> = new Set();

/** The told builders that build a dev environment, each name with its verbs. */
const environmentVerbs = kept(
	(builders: readonly HeavyBuilder[]) =>
		new Map(
			builders.flatMap(({ program, environments }) =>
				environments === undefined
					? []
					: [[program, new Set(environments)] as const],
			),
		),
);

/** The verbs by which each told builder builds a dev environment, by its name. */
export function toldEnvironments(
	builders: readonly HeavyBuilder[] | undefined,
): ReadonlyMap<string, ReadonlySet<string>> {
	return environmentVerbs(builders) ?? NO_ENVIRONMENTS;
}

/** No builder of a dev environment. */
const NO_ENVIRONMENTS: ReadonlyMap<string, ReadonlySet<string>> = new Map();

/** Where a command is read, for the folders its heavy checkouts lie in. */
interface Homed extends Pick<Heavy, "heavyCheckouts"> {
	readonly home: string;
}

/** Each heavy checkout's folder under `home`. */
export function checkoutFolders({ home, heavyCheckouts }: Homed): string[] {
	return (heavyCheckouts ?? []).map((checkout) => join(home, checkout.home));
}

/**
 * Each heavy checkout's folder where a machine keeps it apart from the
 * home: none for one whose home's folder is that very place.
 */
export function apartFolders({ home, heavyCheckouts }: Homed): string[] {
	return (heavyCheckouts ?? []).flatMap(({ home: folder, apart }) =>
		apart === undefined || apart === join(home, folder) ? [] : [apart],
	);
}

/**
 * The one repository a fetch of main is answered from: the git of the
 * one heavy checkout, under `home`, where it tells one. Nothing where
 * it tells none, and nothing where more than one checkout is told,
 * with a git or without: a fetch of main is known by its command and
 * not by its folder, so one in another checkout would be answered by
 * this one's.
 */
export function sharedGit({ home, heavyCheckouts }: Homed): string | undefined {
	const [only, ...others] = heavyCheckouts ?? [];
	if (only?.git === undefined || others.length > 0) return undefined;
	return join(home, only.home, only.git);
}

/** Whether `path` is one of `folders` or under one. */
export function isUnder(folders: readonly string[], path: string): boolean {
	return folders.some(
		(folder) => path === folder || path.startsWith(`${folder}/`),
	);
}

/** One root of a checkout as a pattern, a `*` any one folder. */
function rootPattern(root: string): string {
	return root
		.split("/")
		.map((part) => (part === "*" ? "[^/]+" : escapeRegExp(part)))
		.join("\\/");
}

/** A path that ends at a checkout's root: its folder, or a told root within it. */
const rootPatterns = kept((checkouts: readonly HeavyCheckout[]) =>
	checkouts.map(({ home, roots = [] }) => {
		const within =
			roots.length === 0
				? ""
				: `(?:${roots.map((root) => `\\/${rootPattern(root)}`).join("|")})?`;
		return {
			home,
			ends: new RegExp(`\\/${rootPattern(home)}${within}\\/?$`),
		};
	}),
);

/**
 * Whether `path` is the root of a heavy checkout under `home`: its
 * folder, or one of its told roots, where a search covers the whole
 * of a checkout.
 */
export function atCheckoutRoot(
	path: string | undefined,
	{ home, heavyCheckouts }: Homed,
): boolean {
	if (path === undefined) return false;
	return (
		rootPatterns(heavyCheckouts)?.some(
			(checkout) =>
				path.startsWith(join(home, checkout.home)) && checkout.ends.test(path),
		) ?? false
	);
}

/** A heavy checkout's folder named in a step's own words, by the home. */
const namedPattern = kept((checkouts: readonly HeavyCheckout[]) =>
	checkouts.length === 0
		? undefined
		: new RegExp(
				String.raw`(?:^|[\s:='"(<>])(?:~|\$HOME|\$\{HOME\})/(?:${anyOf(checkouts.map(({ home }) => home))})(?=[/\s#'"]|$)`,
			),
);

/**
 * Whether `words` name a heavy checkout's folder: by the home, as `~`
 * or `$HOME`, or by its path under `home`.
 */
export function namesCheckout(words: string, where: Homed): boolean {
	if (namedPattern(where.heavyCheckouts)?.test(words)) return true;
	return checkoutFolders(where).some(
		(folder) => words.includes(`${folder}/`) || words.includes(`${folder}#`),
	);
}
