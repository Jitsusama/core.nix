/**
 * The heavy work only a place knows, as a machine's config tells it:
 *
 *     "sections": { "workplace": {
 *       "heavyBuilders": [{
 *         "program": "NAME",
 *         "builds": ["VERB"], "tests": ["VERB"],
 *         "environments": ["VERB"],
 *         "evaluates": { "verb": "VERB", "target": "ENDING" }
 *       }],
 *       "heavyCheckouts": [{
 *         "home": "FOLDER/FROM/HOME",
 *         "git": "FOLDER/WITHIN",
 *         "roots": ["FOLDER/WITHIN"],
 *         "apart": "/FOLDER/FROM/THE/ROOT"
 *       }]
 *     } }
 *
 * The package holds no program's name and no repository's. The machine
 * queue knows the builders every place has (Nix, cargo, a type check)
 * by itself; a build tool of one place's own, and a repository so
 * large that git's walks of its objects must take turns, are told
 * here, and handed to whatever reads a command (`lib/internal/priority`).
 *
 * A heavy builder is a program and what its verbs do. One of its
 * `builds` waits a build's turn on any machine; one of its `builds` or
 * `tests` is refused on the person's own machine, wherever it runs,
 * since such a program is its place's own; one of its `environments`
 * builds a dev environment, refused there where the shell stands in a
 * heavy checkout; and its `evaluates` is the verb that runs a target
 * whose name ends as `target` says, a run of evaluation tests, held to
 * their memory.
 *
 * A heavy checkout is a folder of the home that holds a repository's
 * git and its trees: a push, fetch, rebase or other walk of git's
 * objects under it waits a walk's turn, and a Nix build under it is
 * refused on the person's own machine. Its `git` is the one
 * repository within it that its every tree is a worktree of: a fetch
 * of main from one tree leaves the same main for all, so the queue
 * answers a fetch of main from one just made, on a machine where one
 * checkout tells its git; where several do, each fetch takes its own
 * turn. Its `roots` are where a checkout's files start within it,
 * besides the folder itself, each `*` any one folder: a search from
 * one covers a whole checkout, and waits as a build does. `apart` is
 * where a machine that keeps it outside the home has it: a push there
 * takes no walk's turn and is still given the queue's push hooks.
 *
 * Both are settled as the section's other keys are (`workplace.ts`):
 * each on its own, a key spelt another way refused rather than passed
 * over, and a section written beside `sections` told apart from none.
 * Every word is put into a pattern a command is read by, so each is
 * held to the letters a program's name, a verb or a folder is written
 * in, and the lists to a length a reading stays quick over.
 */

import { type ConfigLoadResult, loadPackageConfig } from "../config/loader.ts";
import { isRecord } from "../record.ts";
import {
	type KeyRead,
	type KeyUnread,
	meant,
	type SettledWorkplace,
	settledOne,
	settledWorkplace,
	whyKeyUnread,
} from "./workplace.ts";

/** A run of evaluation tests: a builder's verb, and how its target's name ends. */
export interface Evaluates {
	readonly verb: string;
	readonly target: string;
}

/** A build tool of one place's own, and what its verbs do. */
export interface HeavyBuilder {
	/** The program, by the name a step runs it by. */
	readonly program: string;
	/** Its verbs that build: a build's turn, and refused on the person's own machine. */
	readonly builds?: readonly string[];
	/** Its verbs that test: refused on the person's own machine, with no turn of their own. */
	readonly tests?: readonly string[];
	/** Its verbs that build a dev environment of the heavy checkout a shell stands in. */
	readonly environments?: readonly string[];
	/** Its run of evaluation tests, held to their memory. */
	readonly evaluates?: Evaluates;
}

/** A folder holding a repository whose git walks are heavy. */
export interface HeavyCheckout {
	/** Its folder, from the home folder. */
	readonly home: string;
	/** The one repository its every tree is a worktree of, from its folder. */
	readonly git?: string;
	/** Where a checkout's files start within it besides the folder itself, a `*` any one folder. */
	readonly roots?: readonly string[];
	/** Where a machine that keeps it outside the home has it, from the root. */
	readonly apart?: string;
}

/** The heavy work a place tells of. */
export interface Heavy {
	readonly heavyBuilders?: readonly HeavyBuilder[];
	readonly heavyCheckouts?: readonly HeavyCheckout[];
}

/** A key the heavy work is told by. */
export type HeavyKey = keyof Heavy;

/** What a config settles of the heavy work, and how each key it tried to tell went unread. */
export interface SettledHeavy extends Heavy {
	readonly unread?: { readonly [Key in HeavyKey]?: KeyUnread };
}

/** The whole section as one read of a config settles it, the heavy work with the rest. */
export interface SettledPlace extends SettledWorkplace, Heavy {
	readonly unread?: SettledWorkplace["unread"] & SettledHeavy["unread"];
}

/** How many builders, checkouts, verbs or roots a list holds at most. */
const MOST = 8;

/** A program's name as a step runs it: no path, and led by no hyphen. */
const PROGRAM = /^[A-Za-z0-9][A-Za-z0-9._+-]{0,62}$/u;

/** A verb: one word a program is given, led by a letter. */
const VERB = /^[A-Za-z][A-Za-z0-9_-]{0,31}$/u;

/** How a target's name ends: the marks a target is written in, no space. */
const TARGET = /^[A-Za-z0-9._:/-]{1,63}$/u;

/** One part of a folder's path: never `.` or `..`, which climb. */
const PART = /^(?!\.{1,2}$)[A-Za-z0-9._-]{1,63}$/u;

/** How many parts a folder's path holds at most. */
const MOST_PARTS = 8;

/** The shapes in words, as every sentence about them says. */
const BUILDERS_RULE = `a list of at most ${MOST} builders, each a program (a bare name of letters, digits and . _ + -) with at least one of builds, tests and environments (lists of at most ${MOST} verbs, each a word led by a letter) or evaluates (a verb and a target, how a target's name ends)`;
const CHECKOUTS_RULE = `a list of at most ${MOST} checkouts, each a home (a folder from the home folder, its parts of letters, digits and . _ -), with git (a folder within it), roots (at most ${MOST} folders within it, a part of one may be *) and apart (a folder from the root) where it has them`;

/** Whether `value` is a list of verbs in the shape read. */
function isVerbs(value: unknown): value is readonly string[] {
	return (
		Array.isArray(value) &&
		value.length > 0 &&
		value.length <= MOST &&
		value.every((verb) => typeof verb === "string" && VERB.test(verb))
	);
}

/** Whether `value` is a run of evaluation tests in the shape read. */
function isEvaluates(value: unknown): value is Evaluates {
	return (
		isRecord(value) &&
		onlyKeys(value, ["verb", "target"]) &&
		typeof value.verb === "string" &&
		VERB.test(value.verb) &&
		typeof value.target === "string" &&
		TARGET.test(value.target)
	);
}

/** Whether `record` holds no key but `keys`: a slip in one is no builder. */
function onlyKeys(
	record: Record<string, unknown>,
	keys: readonly string[],
): boolean {
	return Object.keys(record).every((key) => keys.includes(key));
}

/** A builder's keys that say what its verbs do. */
const VERBS = ["builds", "tests", "environments"] as const;

/** Whether `value` is a builder in the shape read. */
function isBuilder(value: unknown): value is HeavyBuilder {
	if (!isRecord(value)) return false;
	if (!onlyKeys(value, ["program", ...VERBS, "evaluates"])) return false;
	const { program, evaluates } = value;
	const told = VERBS.filter((key) => value[key] !== undefined);
	return (
		typeof program === "string" &&
		PROGRAM.test(program) &&
		told.every((key) => isVerbs(value[key])) &&
		(evaluates === undefined || isEvaluates(evaluates)) &&
		(told.length > 0 || evaluates !== undefined)
	);
}

/** Whether `path` is a folder's path of parts, a part matching `part`. */
function isFolder(path: string, part: (one: string) => boolean): boolean {
	const parts = path.split("/");
	return parts.length <= MOST_PARTS && parts.every(part);
}

/** Whether `value` names a folder from the root, written as it resolves. */
function isFromRoot(value: unknown): value is string {
	return (
		typeof value === "string" &&
		value.startsWith("/") &&
		isFolder(value.slice(1), (part) => PART.test(part))
	);
}

/** Whether `value` is a checkout's roots in the shape read. */
function isRoots(value: unknown): value is readonly string[] {
	return (
		Array.isArray(value) &&
		value.length <= MOST &&
		value.every(
			(root) =>
				typeof root === "string" &&
				isFolder(root, (part) => part === "*" || PART.test(part)),
		)
	);
}

/** Whether `value` is a checkout in the shape read. */
function isCheckout(value: unknown): value is HeavyCheckout {
	if (!isRecord(value)) return false;
	if (!onlyKeys(value, ["home", "git", "roots", "apart"])) return false;
	const { home, git, roots, apart } = value;
	const isWithin = (folder: unknown) =>
		typeof folder === "string" && isFolder(folder, (part) => PART.test(part));
	return (
		isWithin(home) &&
		(git === undefined || isWithin(git)) &&
		(roots === undefined || isRoots(roots)) &&
		(apart === undefined || isFromRoot(apart))
	);
}

/** A list of at most {@link MOST}, each of the shape `is` reads. */
function listOf<T>(
	value: unknown,
	is: (one: unknown) => one is T,
): readonly T[] | undefined {
	if (!Array.isArray(value) || value.length > MOST) return undefined;
	const list: readonly unknown[] = value;
	return list.every(is) ? list : undefined;
}

/**
 * A list key as `section` tells it, untold where it names none. The
 * key without its last letter is the likeliest slip, and is refused
 * with the spellings `meant` knows.
 */
function listIn<T>(
	section: Record<string, unknown>,
	key: HeavyKey,
	is: (one: unknown) => one is T,
): KeyRead<readonly T[]> {
	const one = key.slice(0, -1);
	const slipped = (said: string) =>
		meant(key, said) || said === one || meant(one, said);
	if (Object.keys(section).some(slipped)) return { ok: false };
	if (section[key] === undefined) return { ok: true, value: undefined };
	const list = listOf(section[key], is);
	return list === undefined ? { ok: false } : { ok: true, value: list };
}

/**
 * The builders `section` tells, no program told twice: a reader goes
 * by a program's one entry, so a second would be told and never read.
 */
function buildersIn(
	section: Record<string, unknown>,
): KeyRead<readonly HeavyBuilder[]> {
	const read = listIn(section, "heavyBuilders", isBuilder);
	if (!read.ok || read.value === undefined) return read;
	const programs = new Set(read.value.map(({ program }) => program));
	return programs.size === read.value.length ? read : { ok: false };
}

/**
 * The heavy work `loaded` settles, each key on its own: told, untold,
 * or unread and how. An empty list is told: a place with no builder of
 * its own says so.
 */
export function settledHeavy(loaded: ConfigLoadResult): SettledHeavy {
	const builders = settledOne(loaded, buildersIn);
	const checkouts = settledOne(loaded, (section) =>
		listIn(section, "heavyCheckouts", isCheckout),
	);
	const unread = {
		...(builders.unread === undefined
			? {}
			: { heavyBuilders: builders.unread }),
		...(checkouts.unread === undefined
			? {}
			: { heavyCheckouts: checkouts.unread }),
	};
	return {
		...(builders.value === undefined ? {} : { heavyBuilders: builders.value }),
		...(checkouts.value === undefined
			? {}
			: { heavyCheckouts: checkouts.value }),
		...(Object.keys(unread).length === 0 ? {} : { unread }),
	};
}

/**
 * The whole section as the config settles it now, read once: the
 * machine and its timed projects (`workplace.ts`) and the heavy work,
 * each key on its own.
 */
export async function settledPlace(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
): Promise<SettledPlace> {
	const loaded = await load();
	const place = await settledWorkplace(async () => loaded);
	const heavy = settledHeavy(loaded);
	const unread = { ...place.unread, ...heavy.unread };
	return {
		...place,
		...heavy,
		...(Object.keys(unread).length === 0 ? {} : { unread }),
	};
}

/**
 * Why the config left a key of the heavy work unread, in fixed words a
 * model may read: what failed and what would mend it, with nothing of
 * the config's own text.
 */
export function whyNoHeavy(how: KeyUnread, key: HeavyKey): string {
	return whyKeyUnread(
		how,
		key,
		key === "heavyBuilders" ? BUILDERS_RULE : CHECKOUTS_RULE,
	);
}
