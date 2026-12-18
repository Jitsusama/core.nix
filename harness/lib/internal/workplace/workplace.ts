/**
 * Where this harness works, as its machine's config tells it.
 *
 * The harness is one package for any person's machines, so it holds no
 * name of the place it runs at: not the machine its person sits at, nor
 * anything else only that place knows. What a behaviour needs of the
 * place is said once, in the package's config:
 *
 *     "sections": { "workplace": {
 *       "ownMachine": "SHORT-NAME",
 *       "timedProjects": ["WORD"],
 *       "heavyBuilders": [{ "program": "NAME", "builds": ["VERB"] }],
 *       "heavyCheckouts": [{ "home": "PATH/FROM/HOME", "roots": ["PATH"] }],
 *       "hidden": [{ "home": "PATH/FROM/HOME/", "route": "ONE LINE" }],
 *       "changeHost": "HOST",
 *       "changeHostToken": { "command": ["PROGRAM"], "variables": {} },
 *       "tokenCommand": ["PROGRAM", "WORD"],
 *       "modelProxy": "https://HOST/PATH",
 *       "room": { "root": "/PATH", "store": "NAME" },
 *       "publicCommits": { "remotes": ["HOST/OWNER/"], "refuse": [] }
 *     } }
 *
 * and handed to whatever reads it as an argument, never read as a
 * module loads. The first two keys are settled here; the build
 * tools and the large repositories whose work the queue orders by
 * `heavy.ts`, by this file's rule for a key; the places a
 * machine hides from fenced commands are settled by `hidden.ts`, at
 * once, since the fence is laid in one step, by this file's rule for a
 * key; the host its changes live on by `change-host.ts`, how that
 * host's token is asked for by `change-host-token.ts`, and its
 * launcher's command for the gateway key by `token-command.ts`, and
 * how its cloud machines are laid out by `room.ts`, and which remotes
 * are public with what a commit bound for one may not hold by
 * `public-commits.ts`, by the same rule. Each machine that asks needs it in its own config: a
 * spawn reads the config of the machine it is asked on. A machine told
 * nothing does without: a sentence that would name the machine says
 * its role instead, never an empty name, and that the config names
 * none. One whose config tried to say and can't be read says which way
 * it failed, in fixed words, so a broken config doesn't read as one
 * that says nothing. A key this reader doesn't know is passed over, so
 * a config written for a later harness is read by this one, unless it
 * is a key it does know spelt another way, which nothing later would
 * be. Each key is read on its own: one out of shape is left untold,
 * and said so, and the other is read as it is written, so a slip in
 * the list the queue reads turns off no refusal the machine's name
 * decides, and a slip in the name untimes no project.
 */

import { type ConfigLoadResult, loadPackageConfig } from "../config/loader.ts";
import { isRecord } from "../record.ts";

/** The section of the package's config the place is told in. */
export const WORKPLACE_SECTION = "workplace";

/** What the section holds. */
export interface Workplace {
	/**
	 * The machine the person sits at, by the short name its node goes
	 * by and a spawn's `machine` names: the one that holds their
	 * credentials, which work a cloud machine can't take starts on
	 * instead.
	 */
	readonly ownMachine?: string;
	/**
	 * The projects whose runs are timed, each by a word its folder's
	 * name holds: its checkout, or a tree or snapshot of it. The queue
	 * gives a timed run and a deploy's stamp from such a folder a turn
	 * of their own (`lib/internal/priority/queue.ts`).
	 */
	readonly timedProjects?: readonly string[];
}

/** A key of the section. */
export type WorkplaceKey = keyof Workplace;

/**
 * How one key a config tried to tell went unread: the config didn't
 * load, the section isn't an object to hold a key, the key isn't in
 * the shape read, the section is written beside
 * `sections` rather than in it, where nothing reads it, or a second
 * one is, beside a section in `sections` that doesn't tell the key.
 */
export type KeyUnread = "config" | "section" | "shape" | "beside" | "second";

/** The keys a config tried to tell and couldn't, each with how. */
export type WorkplaceUnread = { readonly [Key in WorkplaceKey]?: KeyUnread };

/**
 * What a machine's config settles of the place, key by key, and how
 * each key it tried to tell and couldn't went unread. Each key is
 * settled on its own, so a slip in one undoes nothing another decides.
 * A key left unread is never told beside it ({@link settled} builds
 * every one): a reader that decides on that key has to say what it
 * does with a config that couldn't be read, apart from one that tells
 * nothing.
 */
export interface SettledWorkplace extends Workplace {
	readonly unread?: WorkplaceUnread;
}

/** What a config that didn't load settles: every key unread. */
export const UNREAD_CONFIG: SettledWorkplace = {
	unread: { ownMachine: "config", timedProjects: "config" },
};

/**
 * A machine's short name, as a spawn's `machine` takes one and compares
 * it, exactly: one label of letters, digits and hyphens, at most 63. It
 * is put into lines a model reads, so nothing else is taken: no dot,
 * which no spawn lands by, and no more than a label's length.
 */
const OWN_MACHINE = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?$/;

/** The shape in words, as every sentence about it says. */
const OWN_MACHINE_RULE = "letters, digits and hyphens, at most 63, with no dot";

/**
 * A word a timed project's folder name holds: letters, digits, dots,
 * hyphens and underscores, led by a letter or digit, 3 to 63 long. It
 * is matched within any one part of a path, so nothing that parts a
 * path is taken, and nothing so short that most paths hold it: a word
 * of one letter would time every suite on the machine.
 */
const TIMED_PROJECT = /^[A-Za-z0-9][A-Za-z0-9._-]{2,62}$/;

/** How many timed projects a machine is told at most. */
const MOST_TIMED_PROJECTS = 16;

/** The shape in words, as every sentence about it says. */
const TIMED_PROJECTS_RULE = `a list of at most ${MOST_TIMED_PROJECTS} words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit`;

/**
 * Whether `key` is `known` in another case or with its words parted: a
 * hand's slip, which would otherwise read as a machine told nothing,
 * since an unknown key is passed over.
 */
export function meant(known: string, key: string): boolean {
	return (
		key !== known &&
		key.replace(/[-_ ]/gu, "").toLowerCase() === known.toLowerCase()
	);
}

/** Whether `value` is `timedProjects` in the shape read. */
function isTimedProjects(value: unknown): value is readonly string[] {
	return (
		Array.isArray(value) &&
		value.length <= MOST_TIMED_PROJECTS &&
		value.every((word) => typeof word === "string" && TIMED_PROJECT.test(word))
	);
}

/**
 * One key of a section as it is written, untold where the section
 * names none, or not `ok` where it isn't in the shape read.
 */
export type KeyRead<T> =
	| { readonly ok: true; readonly value: T | undefined }
	| { readonly ok: false };

/** `ownMachine` as `section` tells it, untold where it names none. */
function ownMachineIn(section: Record<string, unknown>): KeyRead<string> {
	if (Object.keys(section).some((key) => meant("ownMachine", key))) {
		return { ok: false };
	}
	const { ownMachine } = section;
	if (ownMachine === undefined) return { ok: true, value: undefined };
	return typeof ownMachine === "string" && OWN_MACHINE.test(ownMachine)
		? { ok: true, value: ownMachine }
		: { ok: false };
}

/**
 * `timedProjects` as `section` tells it, untold where it names none.
 * The key without its last letter is the likeliest slip of all, and is
 * refused with the spellings {@link meant} knows.
 */
function timedProjectsIn(
	section: Record<string, unknown>,
): KeyRead<readonly string[]> {
	const slipped = (key: string) =>
		meant("timedProjects", key) ||
		key === "timedProject" ||
		meant("timedProject", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { timedProjects } = section;
	if (timedProjects === undefined) return { ok: true, value: undefined };
	return isTimedProjects(timedProjects)
		? { ok: true, value: timedProjects }
		: { ok: false };
}

/**
 * The place as the package's config says now, each key settled on its
 * own. A config that won't load tells nothing; a key out of shape
 * isn't told, nor is any key of a section that isn't an object; and a
 * key the section in `sections` doesn't tell isn't either where a
 * section written beside `sections` names it, or can't be seen not to.
 * Each says how in `unread`, so what would have read the key can say
 * it wasn't told. Only how: the loader's own words carry a path and
 * may quote the config's text, and this goes into lines a model reads.
 */
export async function settledWorkplace(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
): Promise<SettledWorkplace> {
	const loaded = await load();
	if (!loaded.ok) return UNREAD_CONFIG;
	const places = placesOf(loaded);
	return settled(
		settledKey(places, ownMachineIn),
		settledKey(places, timedProjectsIn),
	);
}

/**
 * Where a config may hold the section: in `sections`, where it is
 * read, and beside it at the file's root, where it is dropped.
 */
interface Places {
	readonly section: unknown;
	readonly stray?: { readonly value: unknown };
}

/** Where a config that loaded holds the section. */
export function placesOf(
	loaded: Extract<ConfigLoadResult, { ok: true }>,
): Places {
	return {
		section: loaded.config.sections[WORKPLACE_SECTION],
		...(loaded.strays?.includes(WORKPLACE_SECTION)
			? { stray: { value: loaded.strayValues?.[WORKPLACE_SECTION] } }
			: {}),
	};
}

/** One key as a config settles it: told, untold, or unread and how. */
export type SettledKey<T> =
	| { readonly value?: T; readonly unread?: undefined }
	| { readonly value?: undefined; readonly unread: KeyUnread };

/**
 * One key as `places` settle it by `read`. The section in `sections`
 * comes first: a key it tells is told, whatever is written beside it,
 * and one it has out of shape is unread for that. A key it doesn't
 * tell is unread where a section written beside `sections` names it,
 * in shape or not, or isn't an object to be seen not to: a copy left
 * at the root that never held the key says nothing of it.
 */
export function settledKey<T>(
	{ section, stray }: Places,
	read: (section: Record<string, unknown>) => KeyRead<T>,
): SettledKey<T> {
	if (section !== undefined) {
		if (!isRecord(section)) return { unread: "section" };
		const inPlace = read(section);
		if (!inPlace.ok) return { unread: "shape" };
		if (inPlace.value !== undefined) return { value: inPlace.value };
	}
	if (stray === undefined) return {};
	if (isRecord(stray.value)) {
		const beside = read(stray.value);
		if (beside.ok && beside.value === undefined) return {};
	}
	return { unread: section === undefined ? "beside" : "second" };
}

/**
 * One key of the section as `loaded` settles it by `read`, for a key
 * settled in a file of its own beside this one: a config that didn't
 * load leaves it unread, and the rest is {@link settledKey}'s rule.
 */
export function settledOne<T>(
	loaded: ConfigLoadResult,
	read: (section: Record<string, unknown>) => KeyRead<T>,
): SettledKey<T> {
	return loaded.ok ? settledKey(placesOf(loaded), read) : { unread: "config" };
}

/** The place of its keys as each was settled. */
function settled(
	own: SettledKey<string>,
	timed: SettledKey<readonly string[]>,
): SettledWorkplace {
	const unread: WorkplaceUnread = {
		...(own.unread === undefined ? {} : { ownMachine: own.unread }),
		...(timed.unread === undefined ? {} : { timedProjects: timed.unread }),
	};
	return {
		...(own.value === undefined ? {} : { ownMachine: own.value }),
		...(timed.value === undefined ? {} : { timedProjects: timed.value }),
		...(Object.keys(unread).length === 0 ? {} : { unread }),
	};
}

/**
 * Whether `machine` is the person's own, as the config names it. A
 * label's case tells no two machines apart, so a name set as `Tern`
 * for a node that goes by `tern` still names it. Nothing else is
 * forgiven: a reader that decides on this shows both names where the
 * person can see them (`quest config`), so a wrong one is seen.
 */
export function isOwnMachine(
	machine: string,
	ownMachine: string | undefined,
): boolean {
	return (
		ownMachine !== undefined &&
		machine.toLowerCase() === ownMachine.toLowerCase()
	);
}

/**
 * Why a line has no name for the person's own machine, in fixed words
 * a model may read, or nothing where the config names it: the config
 * names none, or it tried to and couldn't be read.
 */
export function whyUntold(settled: SettledWorkplace): string | undefined {
	if (settled.ownMachine !== undefined) return undefined;
	const how = settled.unread?.ownMachine;
	return how === undefined
		? `this machine's package config names none, where ownMachine in its ${WORKPLACE_SECTION} section would`
		: whyUnread(how, ["ownMachine"]);
}

/**
 * Why the config tells no timed project though it tried to, in the
 * same fixed words, or nothing where it tells some or never named any.
 */
export function whyUntimed(settled: SettledWorkplace): string | undefined {
	const how = settled.unread?.timedProjects;
	return how === undefined ? undefined : whyUnread(how, ["timedProjects"]);
}

/** What a refusal calls the config a machine's own keys are read from. */
export const OWN_CONFIG = "this machine's package config";

/**
 * Why the config left `keys` unread, each in the one way `how`, in
 * fixed words a model may read: what failed and what would mend it,
 * with nothing of the config's own text. Only a key out of shape is
 * said by its name, since its shape is its own; a key settled
 * elsewhere says its own shape and takes the rest from here, naming
 * no key. `config` is what the file is called, where it isn't the
 * machine's own.
 */
export function whyUnread(
	how: KeyUnread,
	keys: readonly WorkplaceKey[],
	config: string = OWN_CONFIG,
): string {
	switch (how) {
		case "config":
			return `${config} couldn't be read`;
		case "section":
			return `the ${WORKPLACE_SECTION} section of ${config} isn't an object holding its keys`;
		case "shape":
			return `the ${WORKPLACE_SECTION} section of ${config} isn't in the shape read, where ${shapesOf(keys)}`;
		case "beside":
			return `${WORKPLACE_SECTION} is written beside "sections" in ${config}, not in it, where nothing reads it`;
		case "second":
			return `a second ${WORKPLACE_SECTION} is written beside "sections" in ${config}, where nothing reads it`;
	}
}

/**
 * Why the config left `key` unread, for a key settled in a file of its
 * own: {@link whyUnread}'s fixed words, with the key's own shape, `rule`
 * in words, where it was out of shape.
 */
export function whyKeyUnread(
	how: KeyUnread,
	key: string,
	rule: string,
	config: string = OWN_CONFIG,
): string {
	return how === "shape"
		? `the ${WORKPLACE_SECTION} section of ${config} isn't in the shape read, where ${key}, spelt so, is ${rule}`
		: whyUnread(how, [], config);
}

/** The shape each of `keys` is read in, as one clause. */
function shapesOf(keys: readonly WorkplaceKey[]): string {
	const own = keys.includes("ownMachine");
	const timed = keys.includes("timedProjects");
	if (own && timed) {
		return `ownMachine, spelt so, is a machine's short name (${OWN_MACHINE_RULE}) and timedProjects, spelt so, is ${TIMED_PROJECTS_RULE}`;
	}
	return timed
		? `timedProjects, spelt so, is ${TIMED_PROJECTS_RULE}`
		: `ownMachine, spelt so, is a machine's short name: ${OWN_MACHINE_RULE}`;
}
