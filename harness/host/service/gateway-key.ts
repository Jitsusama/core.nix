/**
 * The work host's gateway key, kept current for a host that outlives it.
 *
 * The work launcher resolves one key at start and execs pi, which is
 * enough for a conversation but not for a host: the personal key expires
 * about daily, and the dev daemon renews it in its encrypted cache ahead
 * of that. So the host resolves the key the way the launcher does, keeps
 * it beside the cache's plaintext expiry stamp, and resolves it again
 * when the stamp moves, when the expiry is near, or once after the
 * gateway refuses it. A failed resolve fails the request with the dev
 * tool's own cure; it never falls back to another key.
 *
 * The host holds no name of the launcher's command: the machine's
 * config tells it (`lib/internal/workplace/token-command.ts`), read
 * as the host starts. A command told then is the host's until it
 * restarts. A host told none, with no key in its environment, fails
 * each request saying which setting names one, and asks the config
 * again at the next, until a command it is told prints a key, which
 * it then keeps until that command fails or the gateway refuses
 * that key, and asks again then: a machine given its settings after
 * its host started needs no
 * second restart, and neither does one that named its command
 * wrongly the first time, whether that one failed or printed
 * something that was no key.
 *
 * Known wrong: the stamp is still one launcher's cache path. A
 * machine whose launcher keeps none there has no stamp, which is an
 * unknown expiry, so its command is run for every request.
 */

import { type ExecFileException, execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { basename, join } from "node:path";
import {
	AUTH_HEADER_VARIABLE,
	OWN_KEY_VARIABLE,
} from "../engine/budget-keys.ts";

/** How long before the stamped expiry a key is resolved afresh. */
const RENEW_LEAD_MS = 10 * 60 * 1000;

/** How long one resolve may take before it counts as failed. */
const RESOLVE_TIMEOUT_MS = 30_000;

/** A resolver's answer: the key's text, never logged or returned whole. */
export type ResolveKey = () => Promise<string>;

/** The host's view of its one gateway key. */
export interface GatewayKey {
	/** The key every provider request uses now, resolving it when due. */
	current(): Promise<string>;
	/**
	 * Say the gateway refused `key`, the one a request went with, so
	 * the next request resolves again. A key no longer held is passed
	 * over: its refusal says nothing of the one resolved since. None
	 * named is taken as the one held.
	 */
	refused(key?: string): void;
	/** Whether the key came from the host's environment and never renews. */
	readonly inherited: boolean;
}

/** What a machine's config tells of the launcher's command. */
export interface ToldCommand {
	/** The command, its program first, where one is told. */
	readonly command?: readonly string[];
	/** Why none is told, in fixed words, where the config tried to name one. */
	readonly untold?: string;
}

/** What a gateway key is read from. */
export interface GatewayKeyOptions {
	/** The host's environment, checked in the launcher's order. */
	env: NodeJS.ProcessEnv;
	/**
	 * The variables a launcher's provider reads its key from, as the
	 * host's settings name them; read last, in their order. None reads
	 * only the harness's own.
	 */
	keyVariables?: readonly string[];
	/**
	 * The launcher's command that prints the cached personal key, as the
	 * machine's config names it: its program, then its words. None leaves
	 * a host with no key in its environment unable to resolve one.
	 */
	tokenCommand?: readonly string[];
	/**
	 * Why no command is named, in fixed words, where the config tried to
	 * name one and couldn't be read; a failed resolve says it.
	 */
	untold?: string;
	/**
	 * What the config tells now, asked at each resolve of a host that
	 * was told no command as it started, until one it tells prints a
	 * key, and again once that command fails or the gateway refuses
	 * its key. Without it such a host is told none until it restarts.
	 */
	toldNow?: () => ToldCommand;
	/**
	 * Told each time the gateway's refusal lets a command told late
	 * go, so the host's journal can say the config is read again.
	 */
	refusedLate?: () => void;
	/**
	 * Told each time a command told late and kept since fails and is
	 * let go, so the journal says the config is read again: a host
	 * that kept a command for days would otherwise leave it with no
	 * line, and one whose config tells none by then with no reason.
	 * `why` is what the journal may hold of the failure
	 * ({@link NoKey}): the command's program and how it ended, never
	 * its words or a line of its own, which the request alone carries.
	 */
	failedLate?: (why: string) => void;
	/**
	 * Told the first time a command the host hasn't kept gives no
	 * key, and again only once it has printed one since, another
	 * command is run or none was told in between: one told as the
	 * host started, or one told late
	 * and never kept, whose failures reach their requests alone
	 * otherwise. `why` is what the journal may hold of the failure,
	 * as `failedLate`'s is, and `late` whether the config is read
	 * again at the next request.
	 */
	gaveNone?: (why: string, late: boolean) => void;
	/** Resolves the cached personal key; defaults to the command told. */
	resolve?: ResolveKey;
	/** How long the command told may take, for tests; half a minute otherwise. */
	resolveWithinMs?: number;
	/** The cache's plaintext expiry stamp. */
	stampFile?: string;
	/** The clock, for tests. */
	now?: () => number;
}

/**
 * The key a host's provider requests use. A usable key in the host's
 * environment wins and stays fixed, as the launcher treats it; otherwise
 * the personal key is resolved by the launcher's command and renewed as
 * its cache stamp says.
 */
export function gatewayKey(options: GatewayKeyOptions): GatewayKey {
	const fixed = inheritedKey(options.env, options.keyVariables ?? []);
	if (fixed !== undefined) {
		return {
			inherited: true,
			current: () => Promise.resolve(fixed),
			refused: () => {
				// An inherited key has no renewal source; the refusal reaches
				// the request as it is.
			},
		};
	}
	const stampFile = options.stampFile ?? defaultStampFile(options.env);
	const now = options.now ?? Date.now;
	if (options.resolve) return renewingKey(options.resolve, stampFile, now);
	const told = resolverOf(
		{
			...(options.tokenCommand === undefined
				? {}
				: { command: options.tokenCommand }),
			...(options.untold === undefined ? {} : { untold: options.untold }),
		},
		options.toldNow,
		options.resolveWithinMs ?? RESOLVE_TIMEOUT_MS,
		{
			refused: options.refusedLate,
			failed: options.failedLate,
			gaveNone: options.gaveNone,
		},
	);
	return renewingKey(told.resolve, stampFile, now, told.refused);
}

/** One resolved key and the stamp it was read beside. */
interface Held {
	key: string;
	stamp: string | undefined;
	/** How many refusals had come as its resolve began. */
	refusals: number;
}

function renewingKey(
	resolve: ResolveKey,
	stampFile: string,
	now: () => number,
	toldRefused?: () => void,
): GatewayKey {
	let held: Held | undefined;
	let pending: Promise<string> | undefined;
	// Counted, so a refusal that comes while a resolve runs isn't
	// written over as that resolve ends: the key it brings is held
	// as of the refusals before it, and the next request resolves.
	let refusals = 0;

	const renew = async (): Promise<string> => {
		const stamp = await readStamp(stampFile);
		const began = refusals;
		const key = await resolve();
		held = { key, stamp, refusals: began };
		return key;
	};

	return {
		inherited: false,
		async current() {
			if (pending) return pending;
			const stamp = await readStamp(stampFile);
			if (held && held.refusals === refusals && !due(held, stamp, now()))
				return held.key;
			// Another request may have started a resolve while the stamp was read.
			if (pending) return pending;
			pending = renew().finally(() => {
				pending = undefined;
			});
			return pending;
		},
		refused(key) {
			// A request still out on the key before is refused late: the
			// gateway never saw the one held, so it stands, and so does
			// the command that printed it.
			if (key !== undefined && held !== undefined && key !== held.key) return;
			refusals += 1;
			toldRefused?.();
		},
	};
}

/** Whether a held key must be resolved again before it is used. */
function due(held: Held, stamp: string | undefined, at: number): boolean {
	if (stamp === undefined) return true;
	if (stamp !== held.stamp) return true;
	const expires = Date.parse(stamp);
	if (Number.isNaN(expires)) return true;
	return expires - at < RENEW_LEAD_MS;
}

async function readStamp(file: string): Promise<string | undefined> {
	try {
		return (await readFile(file, "utf8")).trim();
	} catch {
		// No stamp is an unknown expiry, which resolves on every request
		// rather than trusting a key nothing dates.
		return undefined;
	}
}

/**
 * The launcher's inherited key, in its order: the harness's own
 * variable, the bearer in its header variable, then the launcher's own
 * variables, as the host was told them. A value that is blank, or opens
 * with `!` as a command for a key does, is no key.
 */
export function inheritedKey(
	env: NodeJS.ProcessEnv,
	keyVariables: readonly string[],
): string | undefined {
	const own = usable(env[OWN_KEY_VARIABLE]);
	if (own) return own;
	const header = env[AUTH_HEADER_VARIABLE]?.trim();
	if (header?.startsWith("Bearer ")) {
		const bearer = usable(header.slice("Bearer ".length));
		if (bearer) return bearer;
	}
	for (const name of keyVariables) {
		const told = usable(env[name]);
		if (told) return told;
	}
	return undefined;
}

function usable(value: string | undefined): string | undefined {
	const trimmed = value?.trim();
	if (!trimmed || trimmed.startsWith("!")) return undefined;
	return trimmed;
}

function defaultStampFile(env: NodeJS.ProcessEnv): string {
	return join(
		env.HOME ?? homedir(),
		".cache",
		"dev",
		"tokens",
		"llm_gateway",
		"expires_at",
	);
}

/** What a host told no command says of a key it can't resolve. */
export const NO_TOKEN_COMMAND =
	"this machine's package config names no tokenCommand in its workplace section";

/**
 * The launcher's own resolver: the command told prints the cached
 * key, run as it is written, by no shell. Told no command as it
 * starts, it asks `toldNow` for one at each resolve, keeps the first
 * that prints a key, and until then fails, saying why and what mends
 * it. What a command prints is no key until the gateway takes it, so
 * the host asks again once the gateway refuses what a command told
 * late printed, telling `refusedLate` as it lets the command go: one
 * named wrongly is mended in the config alone, whether it failed or
 * printed something else. A refusal that lands while a kept command
 * runs lets it go all the same, since the key refused was that
 * command's too. A kept command that fails is let go as well,
 * telling `failed`: it brings no key the gateway could refuse, so
 * nothing else would send the host to its config. Each is told at
 * the letting go alone, so a command that keeps failing is said
 * once. A command that isn't kept and gives no key, told as the
 * host started or told late, tells `gaveNone` the first time, so
 * the host's journal holds that its requests fail, and how the
 * command ended. A refusal that names its key and comes late, of a
 * key an earlier command printed, never reaches here: the key held
 * passes it over. One that names no key is taken as the held key's,
 * and lets the command kept since go, at the cost of one more run.
 * A command told as the host started is the host's until it
 * restarts, refused or not.
 */
function resolverOf(
	started: ToldCommand,
	toldNow: (() => ToldCommand) | undefined,
	withinMs: number,
	letGo: {
		readonly refused: (() => void) | undefined;
		readonly failed: ((why: string) => void) | undefined;
		readonly gaveNone: ((why: string, late: boolean) => void) | undefined;
	},
): { readonly resolve: ResolveKey; readonly refused: () => void } {
	let told = started;
	// Whether the host is told its command late: it started told
	// none, and has a config to ask.
	const late = started.command?.[0] === undefined && toldNow !== undefined;
	// Whether the command is the host's for now: one told as it
	// started, or one told since that has printed a key the gateway
	// hasn't refused and hasn't failed since.
	let kept = !late;
	// The command last said to have given no key, whole, until it
	// prints one: each is said once for a run of failures.
	let saidFailing: string | undefined;
	const refused = () => {
		if (!late || !kept) return;
		kept = false;
		letGo.refused?.();
	};
	const resolve = async () => {
		// Whether this resolve asks the config: only such a one keeps
		// the command it ran, so a refusal that lands while a kept
		// command runs isn't written over as that run ends.
		const asking = !kept;
		if (asking && toldNow) told = toldNow();
		const [program, ...words] = told.command ?? [];
		if (program === undefined) {
			const mend = asking
				? "the host reads it at its next request"
				: "restart the host";
			const why = `the host's environment holds no key and ${told.untold ?? NO_TOKEN_COMMAND}; once tokenCommand there names the launcher's command that prints the key, as the list of its words, ${mend}`;
			// A command named again after none was told is said anew.
			saidFailing = undefined;
			throw new Error(`${UNRESOLVED}: ${why}`);
		}
		let key: string;
		try {
			key = await printedBy(program, words, withinMs, late);
		} catch (error) {
			const why = error instanceof NoKey ? error.journal : UNRESOLVED;
			const whole = JSON.stringify(told.command);
			if (late && kept) {
				kept = false;
				letGo.failed?.(why);
			} else if (whole !== saidFailing) {
				letGo.gaveNone?.(why, late);
			}
			saidFailing = whole;
			throw error;
		}
		saidFailing = undefined;
		if (asking) kept = true;
		return key;
	};
	return { resolve, refused };
}

/**
 * The key `program` prints, run with `words` by no shell. A key is
 * one word of plain ASCII characters ({@link ONE_WORD}), so what
 * holds a blank, a second line or any other character is no key: a
 * request would carry it in a header its sender refuses before the
 * gateway is asked, and no refusal would let the command go. Nor
 * is a word past {@link KEY_AT_MOST} characters, which a gateway
 * turns away as a header too long and not as a key refused, or one
 * that opens with an exclamation mark, which stands for a command
 * to run for a key wherever pi's config holds one, and which a key
 * from the environment may open with neither.
 * `readAgain` says the config is read again at the next resolve, for
 * the words of a program that isn't found.
 */
function printedBy(
	program: string,
	words: readonly string[],
	withinMs: number,
	readAgain: boolean,
): Promise<string> {
	return new Promise((resolve, reject) => {
		execFile(
			program,
			words,
			{ timeout: withinMs, encoding: "utf8" },
			(error, stdout, stderr) => {
				const key = stdout.trim();
				const more = key !== "" && !ONE_WORD.test(key);
				if (error || !key || more) {
					const command = [program, ...words];
					// One plain word that is no key is one too long, and its
					// length is no secret.
					const long = more && PLAIN_WORD.test(key) ? key.length : undefined;
					const how = { withinMs, readAgain, more, long };
					const said = whyNoKey(command, stderr, error, how);
					const kept = whyNoKey(command, stderr, error, {
						...how,
						journal: true,
					});
					reject(new NoKey(`${UNRESOLVED}: ${said}`, `${UNRESOLVED}: ${kept}`));
					return;
				}
				resolve(key);
			},
		);
	});
}

/** How every failed resolve begins. */
const UNRESOLVED = "Gateway key could not be resolved";

/**
 * A told command's failure to give a key. Its message is what the
 * request fails saying, which may carry the command's own last line
 * to the session that asked ({@link lastSaid}). `journal` is what the
 * host's journal may hold of it: the same, but for that line, since
 * the journal holds a command's program and never a word of its own,
 * and a line a launcher says may hold a word of the command or a key.
 */
class NoKey extends Error {
	readonly journal: string;
	constructor(said: string, journal: string) {
		super(said);
		this.journal = journal;
	}
}

/** How a request's failure opens a command's own last line, where it says no more. */
const SAID = "the launcher's command said: ";

/** How it opens one after saying how the command ended. */
const SAYING_LAST = "saying last: ";

/** What stands in the host's journal where a launcher's own line was. */
const LINE_KEPT_BACK =
	"(a line of the launcher's own, which this journal never holds: run the command by hand, as the host's user, to see it)";

/**
 * `text` as the host's journal may hold it. A request's failure
 * carries a launcher's own last line to its session, and what
 * reports a failed request to the journal says it by that message,
 * whole or inside words of its own: a parked conversation's warm, a
 * first prompt that fails, a subagent's key. So each line of `text`
 * is cut from where such a failure opens the launcher's line
 * ({@link SAID}, {@link SAYING_LAST}) to its end, which says how to
 * see it. The first such opening on a line is the host's, since the
 * launcher's line follows it, so a line that says the opening words
 * itself is cut with the rest. Only an opening that follows the
 * words every such failure begins with ({@link UNRESOLVED}) is one:
 * a line holding the opening words alone, as a folder's name may, is
 * written whole, where a cut would lose the host's own words after
 * them. Words that say both in that order are cut still.
 */
export function withoutLaunchersLine(text: string): string {
	const failure = text.indexOf(UNRESOLVED);
	if (failure < 0) return text;
	let begins = 0;
	const cut = (line: string): string => {
		const from = Math.max(0, failure - begins);
		begins += line.length + 1;
		const ends = [SAID, SAYING_LAST]
			.map((opens) => [line.indexOf(opens, from), opens.length] as const)
			.filter(([at]) => at >= 0)
			.map(([at, length]) => at + length);
		if (ends.length === 0) return line;
		return `${line.slice(0, Math.min(...ends))}${LINE_KEPT_BACK}`;
	};
	return text.split("\n").map(cut).join("\n");
}

/** The longest line of a command's own that a request's failure carries. */
const SAID_AT_MOST = 200;

/**
 * The most characters a key has. A signed token runs to a thousand
 * or so, and the header that carries it is turned away as too long
 * where its whole line passes 8192 characters at a common proxy, its
 * name and scheme counted, so the bound stands well under that.
 */
const KEY_AT_MOST = 4096;

/**
 * What a key is: one word of ASCII's printing characters, which is
 * all a request's header carries whole, {@link KEY_AT_MOST} of them
 * at most and the first no exclamation mark, as a key from the
 * environment may open with none either ({@link usable}).
 */
const ONE_WORD = new RegExp(`^(?!!)[!-~]{1,${KEY_AT_MOST}}$`, "u");

/** One word a key could be but for its length. */
const PLAIN_WORD = /^(?!!)[!-~]+$/u;

/**
 * A character no plain line has: a control, a format character such
 * as one that turns the text's direction, one no script assigns, or a
 * separator of lines or paragraphs. A tab is read as a blank first.
 */
const NOT_PLAIN = /[\p{C}\p{Zl}\p{Zp}]/u;

/**
 * The last line a failed command said of itself, where a request's
 * failure may carry it: `undefined` where it said none, and `null`
 * where it said one that is kept back, since it runs past
 * {@link SAID_AT_MOST} characters, holds a character no plain line
 * has ({@link NOT_PLAIN}), or says the `command` back, whole or from
 * one of its words on: that word's own name with every word after
 * it, in a row, as a usage line does, of the program or of a program
 * it runs. A command of its program alone has no such line. A line
 * that holds only some of its words, or its last alone, is carried:
 * the tool's own cure often names its program's next word.
 */
function lastSaid(
	stderr: string,
	command: readonly string[],
): string | null | undefined {
	const last = stderr.trim().split("\n").filter(Boolean).at(-1);
	const line = last?.replaceAll("\t", " ").trim();
	if (line === undefined || line === "") return undefined;
	const namesItself = command.some(
		(word, from) =>
			from < command.length - 1 &&
			line.includes([basename(word), ...command.slice(from + 1)].join(" ")),
	);
	const kept =
		line.length > SAID_AT_MOST || namesItself || NOT_PLAIN.test(line);
	return kept ? null : line;
}

/**
 * Why a told `command` gave no key: the last line it said of itself,
 * said as the command's and not the host's, where that may be carried
 * ({@link lastSaid}) and the command wasn't stopped for running long,
 * else fixed words that name its program, how it ended and the
 * setting that names it, never its other words, which a request's
 * failure would carry to where a model reads them. `readAgain` says
 * the config is read again at the next resolve, so a program's name
 * mended there needs no restart. `more` says it printed more than a
 * key is: a blank, a second line, a character that isn't plain
 * ASCII, a word too long or one that opens with an exclamation
 * mark; `long` is its length where it is one word too long, which
 * is said, since run by hand such a print looks like a key. Where
 * it ended well, that is said before any line of its own, which
 * follows as its last. `journal` asks for what the host's journal
 * may hold: no line of the command's own, only that it said one.
 * The words end by whose it is to
 * run the command by hand: a model reads them too, and would run a
 * program whose work is printing the key.
 */
function whyNoKey(
	command: readonly string[],
	stderr: string,
	error: ExecFileException | null,
	how: {
		readonly withinMs: number;
		readonly readAgain: boolean;
		readonly more: boolean;
		readonly long?: number | undefined;
		readonly journal?: boolean;
	},
): string {
	const { withinMs, readAgain, more, long, journal } = how;
	const named = `the launcher's command (${command[0]}), which tokenCommand in the workplace section of this machine's package config names,`;
	if (error?.code === "ENOENT") {
		const mend = readAgain
			? "mend the program's name there, which the host reads at its next request and needs no restart for, or mend the host's PATH and restart the host"
			: "mend the program's name there or the host's PATH, and restart the host";
		return `${named} wasn't found by the host; ${mend}`;
	}
	const said = lastSaid(stderr, command);
	// Node marks killed only a command it stopped at the time allowed:
	// one it stops for printing past what is read isn't, and says its
	// own code (gateway-key-command.test.ts holds both).
	const ranLong = error?.killed === true;
	const printedMore = more && !error;
	if (typeof said === "string" && !ranLong && !printedMore && !journal)
		return `${SAID}${said}`;
	const printed =
		long === undefined
			? `printed more than a key, which is one word of at most ${KEY_AT_MOST} plain ASCII characters and opens with no exclamation mark,`
			: `printed one word of ${long} characters, which is longer than a key, ${KEY_AT_MOST} at most,`;
	const ended = ranLong
		? `was stopped after ${withinMs / 1000} seconds`
		: error
			? `ended ${error.code ?? error.signal ?? "badly"}`
			: more
				? printed
				: "printed no key";
	const why =
		said === undefined
			? "and said nothing of why"
			: journal
				? "and said a last line, which a request's failure carries where it may and this journal never does"
				: said === null
					? "and its last line is kept from here, since it runs long, isn't plain or says the command's words back"
					: `${SAYING_LAST}${said}`;
	return `${named} ${ended} ${why}; it is for the person to run by hand, as the host's user, to see why`;
}
