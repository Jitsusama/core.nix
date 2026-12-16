/**
 * The host's own section of the package's config file, `host`: what a
 * person may turn off in the shared hosts, and the variables a launcher
 * gives a pi, which the host holds no name of itself. Read once as a
 * host starts, so a change takes effect at its next restart.
 *
 * Each field is read alone: one the host can't take is said in the
 * journal and keeps its default, and the rest are read, so a slip in
 * one never costs a conversation the key variables beside it. What
 * it can't take it says by its place and quotes none of, since a key
 * pasted where a name goes would be written whole into the journal.
 * A file that can't be read leaves every default and is said with
 * what that costs. The host starts either way: one refusing to start
 * would end every conversation it holds, where one told no variable
 * still serves each provider that reads the harness's own.
 *
 * The launcher's command that resolves the host's key is read as the
 * host starts too, from the `workplace` section, where the facts of
 * the place a machine works at are told
 * (`lib/internal/workplace/token-command.ts`). The host runs it as the
 * person, outside every fence, so it comes from the home folder's own
 * config alone (`lib/internal/workplace/own-config.ts`): the same file
 * as the host's section unless the host was started with another
 * config home, which a fenced command may have written.
 */
import { homedir } from "node:os";
import {
	type ConfigLoadResult,
	loadPackageConfig,
} from "../../lib/internal/config/loader.ts";
import { packageConfigPath } from "../../lib/internal/paths.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { namesACredential } from "../../lib/internal/secrets/secrets.ts";
import {
	ownConfig,
	STRAYED,
	strayed,
} from "../../lib/internal/workplace/own-config.ts";
import {
	settledTokenCommand,
	whyNoTokenCommand,
} from "../../lib/internal/workplace/token-command.ts";
import { keyVariablesOf, OWN_KEY_VARIABLE } from "../engine/budget-keys.ts";
import {
	type GatewayKey,
	gatewayKey,
	NO_TOKEN_COMMAND,
	type ToldCommand,
} from "./gateway-key.ts";

/** The config file's section the host reads. */
export const HOST_SECTION = "host";

/** What the host's section sets. */
export interface HostSettings {
	/** Give V8's pooled pages back once quiet (engine/quiet-collection.ts); on by default. */
	readonly collectWhenQuiet: boolean;
	/**
	 * The variables a launcher's provider reads its gateway key from, in
	 * the order the host reads its own from them. The host hands each
	 * conversation its key under these and the harness's own; none named
	 * leaves the harness's own alone.
	 */
	readonly keyVariables: readonly string[];
	/**
	 * The variable a launcher says in how it launched a pi, which the
	 * engine writes for each conversation (engine/harness-settings.ts);
	 * none named writes none.
	 */
	readonly launchSettingsVariable?: string;
}

const DEFAULTS: HostSettings = { collectWhenQuiet: true, keyVariables: [] };

/** A name a shell would take for a variable. */
const VARIABLE_NAME = /^[A-Za-z_][A-Za-z0-9_]*$/;

/** What the harness's own variables start with, which no launcher's may. */
const OWN_PREFIX = "PI_";

/** Variables every command leans on, which the host must never write over. */
const LEANT_ON: ReadonlySet<string> = new Set(["PATH", "HOME"]);

/** What the section gave, and each field of it the host couldn't take. */
interface SectionRead {
	readonly settings: HostSettings;
	/** Each refusal, as the words that follow "The host section of FILE". */
	readonly refused: readonly string[];
}

/**
 * Why `name` can't be a variable the gateway key goes under, or nothing
 * where it can. The key is written under each such name in every
 * conversation, request and subagent, so one the harness gives another
 * meaning is refused, and so is one whose name doesn't say it holds a
 * credential, since the scrubber judges a credential by its name.
 */
function keyRefusal(name: string): string | undefined {
	if (!VARIABLE_NAME.test(name)) return "isn't a variable's name";
	if (name.startsWith(OWN_PREFIX))
		return "is one of the harness's own variables";
	if (!namesACredential(name))
		return "doesn't say by its name that it holds a credential (as one ending _KEY or TOKEN does), so its value would go unscrubbed from what a command prints";
	return undefined;
}

/** The key variables `value` names that the host can take, in their order, each once. */
function keyVariablesIn(value: unknown, refused: string[]): readonly string[] {
	if (value === undefined) return DEFAULTS.keyVariables;
	if (!Array.isArray(value)) {
		refused.push("has a keyVariables that isn't a list of variables' names");
		return DEFAULTS.keyVariables;
	}
	const taken: string[] = [];
	for (const [at, name] of value.entries()) {
		// The harness's own is a key variable whatever is named.
		if (name === OWN_KEY_VARIABLE) continue;
		const why =
			typeof name === "string" ? keyRefusal(name) : "isn't a variable's name";
		// Said by its place and never quoted: a key pasted where a name
		// goes would be written whole into the host's journal.
		if (why !== undefined)
			refused.push(
				`names, as entry ${at + 1} of keyVariables, one that ${why}`,
			);
		else if (typeof name === "string" && !taken.includes(name))
			taken.push(name);
	}
	return taken;
}

/**
 * Why `name` can't be the variable launch settings are written under, or
 * nothing where it can. The engine writes it after a conversation's own
 * launch, so a name that means something else would be written over.
 */
function launchRefusal(
	name: unknown,
	keyVariables: readonly string[],
): string | undefined {
	if (typeof name !== "string" || !VARIABLE_NAME.test(name))
		return "isn't a variable's name";
	if (name.startsWith(OWN_PREFIX))
		return "is one of the harness's own variables";
	if (LEANT_ON.has(name)) return "is a variable every command leans on";
	if (keyVariables.includes(name)) return "is named in keyVariables too";
	if (namesACredential(name))
		return "says by its name that it holds a credential, which launch settings aren't";
	return undefined;
}

/** Read the host's section field by field: its defaults for none, and for each field refused. */
export function readHostSection(value: unknown): SectionRead {
	if (value === undefined) return { settings: DEFAULTS, refused: [] };
	if (!isRecord(value))
		return { settings: DEFAULTS, refused: ["must be an object"] };
	const refused: string[] = [];
	const collect = value.collectWhenQuiet;
	if (collect !== undefined && typeof collect !== "boolean")
		refused.push("has a collectWhenQuiet that isn't true or false");
	const keyVariables = keyVariablesIn(value.keyVariables, refused);
	const launch = value.launchSettingsVariable;
	const why =
		launch === undefined ? undefined : launchRefusal(launch, keyVariables);
	if (why !== undefined)
		refused.push(`names a launchSettingsVariable that ${why}`);
	return {
		settings: {
			collectWhenQuiet:
				typeof collect === "boolean" ? collect : DEFAULTS.collectWhenQuiet,
			keyVariables,
			...(typeof launch === "string" && why === undefined
				? { launchSettingsVariable: launch }
				: {}),
		},
		refused,
	};
}

/**
 * What a host says once as it starts of the variables it goes by: the
 * names alone, never a value. `keyVariables` are those the key goes
 * under in every conversation, the harness's own among them
 * (engine/budget-keys.ts). A host told none of a launcher's says what
 * that costs and which setting cures it. It can't say such a provider
 * gets nothing: a variable the host's own environment holds reaches
 * each conversation as it was when the host started, which works until
 * that key lapses.
 */
export function variablesSaid(
	settings: HostSettings,
	keyVariables: readonly string[],
	path: string,
): string {
	const section = `the ${HOST_SECTION} section of ${path}`;
	const key =
		settings.keyVariables.length > 0
			? `Each conversation's gateway key goes under ${keyVariables.join(", ")}, as ${section} names them.`
			: `Each conversation's gateway key goes under ${keyVariables.join(", ")} alone, since ${section} names no keyVariables. A provider that reads its key from another variable gets none from this host: it sends whatever the host's own environment held under that variable when the host started, never renewed, or nothing. Name the variable in keyVariables and restart the host.`;
	const launch = settings.launchSettingsVariable
		? `Its launch settings go under ${settings.launchSettingsVariable}.`
		: "The host writes no conversation's launch settings, since no launchSettingsVariable is named there: one a launcher wrote for the host itself reaches every conversation unchanged.";
	return `${key} ${launch}`;
}

/**
 * What a host says once as it starts of the command its key is resolved
 * by: its `program`'s name alone, never its words, or, told none, why
 * (`untold`, where the config tried to name one) and what that costs.
 * `inherited` is whether the host's environment holds a key, which is
 * then never resolved; `path` is the home folder's own config.
 */
export function commandSaid(
	program: string | undefined,
	untold: string | undefined,
	inherited: boolean,
	path: string,
): string {
	if (program !== undefined) {
		return inherited
			? `The host's key comes from its environment and is never renewed; the launcher's command ${path} names (${program}) is run for none.`
			: `The host's key is resolved by the launcher's command ${path} names: ${program}.`;
	}
	const why = untold ?? NO_TOKEN_COMMAND;
	return inherited
		? `The host's key comes from its environment and is never renewed; no launcher's command would resolve another, since ${why} (${path}).`
		: `The host can resolve no key: its environment holds none and ${why} (${path}). Each request fails until tokenCommand there names the launcher's command that prints the key, as the list of its words; the host reads it again at each request until then, and needs no restart.`;
}

/**
 * What a host says once, of each command it was told after it
 * started: its `program` and how many words come `after` it, never
 * the words. A command changed in its words alone is said again, in
 * the same line where their count is the same, since the host holds
 * the command it last said and compares that. `sameAs` says it is,
 * word for word, the command a refusal or its own failure just let
 * go, so whoever mended the config can tell whether the host read
 * the mend.
 */
export function commandToldLate(
	program: string,
	after: number,
	path: string,
	sameAs?: LetGoBy,
): string {
	const words =
		after === 0
			? "alone"
			: `and ${after} ${after === 1 ? "word" : "words"} after it`;
	const same =
		sameAs === undefined
			? ""
			: `, word for word the command ${sameAs === "failure" ? "its failure" : "the refusal"} let go`;
	return `The host's key is resolved from now on by the launcher's command ${path} names: ${program} ${words}${same}. The host started told none and read it at a request; it reads it again at each request until the command prints a key, keeps it then, and reads it again once the command fails or the gateway refuses that key.`;
}

/**
 * What stands for no command in what a host last said it was told
 * late, with why none: a reason that changes is said too, and no
 * command, which is a list, opens so.
 */
const noneTold = (untold: string | undefined): string =>
	`none: ${untold ?? NO_TOKEN_COMMAND}`;

/** What let a command told late go: the gateway's refusal of its key, or its own failure. */
export type LetGoBy = "refusal" | "failure";

/**
 * What a host says each time a refusal lets a command it was told
 * late go: what it goes by, which is a 401 in a request's error and
 * says no key, how it reads that, and that `path` is read again,
 * which is where a command named wrongly is mended. It says the
 * other readings too: a command named rightly whose key grew old,
 * and a refusal come late of a key an earlier command printed,
 * which is said again only where a command was kept in between.
 */
export function keyRefusedLate(path: string): string {
	return `A request's error named a 401, which the host reads as the gateway refusing the key the launcher's command ${path} names printed. The host started told none, so it lets that command go and reads ${path} again at its next request: a command named wrongly is mended there with no restart, and one named rightly is kept again once it prints a key. A request still out with an older key may say this once more, where a command was kept again before its own refusal comes.`;
}

/**
 * What a host says each time a command it was told late, and had
 * kept, fails and is let go: `why`, which is the command's program
 * and how it ended, never a line of its own (gateway-key.ts,
 * NoKey), and that `path` is read again. Without it a host
 * that kept a command for days would leave it with no line, and
 * the journal would end on a command the host no longer goes by.
 */
export function keyFailedLate(path: string, why: string): string {
	return `The launcher's command ${path} names, which the host was told after it started and had kept, gave no key at a request: ${why}. The host lets that command go and reads ${path} again at its next request: a command named wrongly is mended there with no restart, and one named rightly is kept again once it prints a key.`;
}

/**
 * What a host says the first time a command it hasn't kept gives no
 * key, and again only once that command has printed one since,
 * another is run or none was told in between: `why`, which is the
 * command's program and how it
 * ended, never a line of its own, and when the command is run or
 * read again, by whether the host
 * was told it `late`. Without it such a command's failures reach
 * their requests alone, and nothing beside those sessions could
 * read that the host has no key; the read of a machine after each
 * harness is laid on it counts these lines.
 */
export function keyGaveNone(path: string, why: string, late: boolean): string {
	const next = late
		? `The host started told none, so it reads ${path} again at its next request, and a command named wrongly is mended there with no restart`
		: `The host was told that command as it started, so it runs it again at each request, and a command named wrongly is mended there and by a restart of the host`;
	return `The launcher's command ${path} names gave no key at a request: ${why}. ${next}. This is said once for each command, until it prints a key.`;
}

/**
 * What a host says once where its config tells none after a command
 * it was told late, kept or not, let go or not: why, and that every
 * request fails until one is named, since the command last said is
 * run no more. Without it the journal would end on that command.
 * `still` says none was told before it too, for another reason:
 * the journal would otherwise end on a reason no longer the
 * config's, and a mend that misses would be said nowhere but in a
 * session's failure.
 */
export function noneToldLate(
	path: string,
	untold?: string,
	still = false,
): string {
	const why = untold ?? NO_TOKEN_COMMAND;
	const mend =
		"tokenCommand there names the launcher's command that prints the key, as the list of its words; the host reads it at its next request and needs no restart";
	return still
		? `The host is told no launcher's command still, and why has changed: ${why} (${path}). Each request fails until ${mend}.`
		: `The host is told no launcher's command now: ${why} (${path}). The command it was told after it started is run no more, so each request fails until ${mend}.`;
}

/**
 * What the home folder's own config `own` tells of the launcher's
 * command: the command, or why none is told where it tried to name
 * one.
 */
function toldBy(own: ConfigLoadResult): ToldCommand {
	const command = settledTokenCommand(own);
	const untold = strayed(own)
		? STRAYED
		: command.unread && whyNoTokenCommand(command.unread);
	return {
		...(command.value === undefined ? {} : { command: command.value }),
		...(untold ? { untold } : {}),
	};
}

/** Read the host's settings from the package's config file at `path`. */
export async function hostSettings(
	report: (said: string) => void,
	path?: string,
): Promise<HostSettings> {
	return hostSettingsIn(await loadPackageConfig(path), report);
}

/** The host's settings as the config `loaded` tells them. */
function hostSettingsIn(
	loaded: ConfigLoadResult,
	report: (said: string) => void,
): HostSettings {
	if (!loaded.ok) {
		report(
			`${loaded.error}; the host keeps its defaults, so it is told none of a launcher's variables`,
		);
		return DEFAULTS;
	}
	if (loaded.strays?.includes(HOST_SECTION))
		report(
			`${loaded.path} holds a ${HOST_SECTION} section beside sections rather than in it, where nothing reads it; move it inside sections`,
		);
	const { settings, refused } = readHostSection(
		loaded.config.sections[HOST_SECTION],
	);
	for (const why of refused)
		report(
			`The ${HOST_SECTION} section of ${loaded.path} ${why}; the host keeps its default for that and reads the rest`,
		);
	return settings;
}

/** What a host starts on of its settings, each part from the one reading. */
export interface HostStart {
	readonly settings: HostSettings;
	/** What the service takes of them (run.ts): spread into its options. */
	readonly service: { readonly keyVariables: readonly string[] };
	/** What the engine takes of them (engine/contract.ts): spread into its options. */
	readonly engine: {
		readonly key: GatewayKey;
		readonly collectWhenQuiet: boolean;
		readonly launchSettingsVariable?: string;
	};
}

/**
 * Read the host's settings as it starts and say once, in the journal,
 * the names it goes by. The service, the host's own key and the engine
 * each take their part from this one reading, so none can go by a name
 * the others weren't told. The command the key is resolved by is read
 * beside it, from the home folder's own config, and said on a line of
 * its own. A host told none reads that config again at each request
 * its key is resolved for, until a command it is told prints a key,
 * and again once that command fails or the gateway refuses its key,
 * and says each command it is so told once, by its program and the
 * count of its words. It says each such refusal and each such
 * failure too, and what it reads after one: the command, saying
 * where that is unchanged, or that the config tells none by then.
 */
export async function hostStart(options: {
	readonly env: NodeJS.ProcessEnv;
	readonly report: (said: string) => void;
	/** The config file, for tests; the package's own under `env` otherwise. */
	readonly path?: string;
	/** The home folder whose own config names the command, unless `env`'s. */
	readonly home?: string;
}): Promise<HostStart> {
	const { env, report } = options;
	const path = options.path ?? packageConfigPath(env);
	const loaded = await loadPackageConfig(path);
	const settings = hostSettingsIn(loaded, report);
	report(variablesSaid(settings, keyVariablesOf(settings.keyVariables), path));
	const { keyVariables, collectWhenQuiet, launchSettingsVariable } = settings;
	const home = options.home ?? env.HOME ?? homedir();
	const own = ownConfig(home);
	const told = toldBy(own);
	/**
	 * The command last said of as told late, so each is said once:
	 * held here whole and never written, since its words may hold
	 * what a journal shouldn't.
	 */
	let saidLate: string | undefined = noneTold(told.untold);
	/** The command last let go and what let it go, until the next is said. */
	let letGo: { readonly whole: string; readonly by: LetGoBy } | undefined;
	const letGoBy = (by: LetGoBy, said: string): void => {
		if (saidLate !== undefined) letGo = { whole: saidLate, by };
		saidLate = undefined;
		report(said);
	};
	const key = gatewayKey({
		env,
		keyVariables,
		...(told.command === undefined ? {} : { tokenCommand: told.command }),
		...(told.untold === undefined ? {} : { untold: told.untold }),
		toldNow: () => {
			const again = ownConfig(home);
			const now = toldBy(again);
			const [program, ...words] = now.command ?? [];
			const whole =
				program === undefined
					? noneTold(now.untold)
					: JSON.stringify(now.command);
			if (whole === saidLate) return now;
			const still = saidLate?.startsWith(noneTold("")) ?? false;
			saidLate = whole;
			const was = letGo;
			letGo = undefined;
			if (program === undefined) {
				// Said after any command said late, kept or not, and
				// where why none is told has changed: a host told none
				// for the one reason since it started returned above.
				report(noneToldLate(again.path, now.untold, still));
				return now;
			}
			const sameAs = whole === was?.whole ? was.by : undefined;
			report(commandToldLate(program, words.length, again.path, sameAs));
			return now;
		},
		refusedLate: () => letGoBy("refusal", keyRefusedLate(own.path)),
		failedLate: (why) => letGoBy("failure", keyFailedLate(own.path, why)),
		gaveNone: (why, late) => report(keyGaveNone(own.path, why, late)),
	});
	report(commandSaid(told.command?.[0], told.untold, key.inherited, own.path));
	return {
		settings,
		service: { keyVariables },
		engine: {
			key,
			collectWhenQuiet,
			...(launchSettingsVariable === undefined
				? {}
				: { launchSettingsVariable }),
		},
	};
}
