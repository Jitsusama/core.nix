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
 * as the host starts. A command once told is the host's until it
 * restarts. A host told none, with no key in its environment, fails
 * each request saying which setting names one, and asks the config
 * again at the next, so a machine given its settings after its host
 * started needs no second restart.
 *
 * Known wrong: the stamp is still one launcher's cache path. A
 * machine whose launcher keeps none there has no stamp, which is an
 * unknown expiry, so its command is run for every request.
 */

import { type ExecFileException, execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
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
	/** Say the gateway refused the key, so the next request resolves again. */
	refused(): void;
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
	 * was told no command, until it tells one. Without it such a host
	 * is told none until it restarts.
	 */
	toldNow?: () => ToldCommand;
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
	return renewingKey(
		options.resolve ??
			resolverOf(
				{
					...(options.tokenCommand === undefined
						? {}
						: { command: options.tokenCommand }),
					...(options.untold === undefined ? {} : { untold: options.untold }),
				},
				options.toldNow,
				options.resolveWithinMs ?? RESOLVE_TIMEOUT_MS,
			),
		options.stampFile ?? defaultStampFile(options.env),
		options.now ?? Date.now,
	);
}

/** One resolved key and the stamp it was read beside. */
interface Held {
	key: string;
	stamp: string | undefined;
}

function renewingKey(
	resolve: ResolveKey,
	stampFile: string,
	now: () => number,
): GatewayKey {
	let held: Held | undefined;
	let pending: Promise<string> | undefined;
	let refusedSince = false;

	const renew = async (): Promise<string> => {
		const stamp = await readStamp(stampFile);
		const key = await resolve();
		held = { key, stamp };
		refusedSince = false;
		return key;
	};

	return {
		inherited: false,
		async current() {
			if (pending) return pending;
			const stamp = await readStamp(stampFile);
			if (held && !refusedSince && !due(held, stamp, now())) return held.key;
			// Another request may have started a resolve while the stamp was read.
			if (pending) return pending;
			pending = renew().finally(() => {
				pending = undefined;
			});
			return pending;
		},
		refused() {
			refusedSince = true;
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
 * key, run as it is written, by no shell. Told no command, it asks
 * `toldNow` for one at each resolve, keeps the first it is told, and
 * until then fails, saying why none is told and what mends it.
 */
function resolverOf(
	started: ToldCommand,
	toldNow: (() => ToldCommand) | undefined,
	withinMs: number,
): ResolveKey {
	let told = started;
	return () => {
		if (told.command?.[0] === undefined && toldNow) told = toldNow();
		const [program, ...words] = told.command ?? [];
		if (program === undefined) {
			const mend = toldNow
				? "the host reads it at its next request"
				: "restart the host";
			const why = `the host's environment holds no key and ${told.untold ?? NO_TOKEN_COMMAND}; once tokenCommand there names the launcher's command that prints the key, as the list of its words, ${mend}`;
			return Promise.reject(new Error(`${UNRESOLVED}: ${why}`));
		}
		return printedBy(program, words, withinMs);
	};
}

/** The key `program` prints, run with `words` by no shell. */
function printedBy(
	program: string,
	words: readonly string[],
	withinMs: number,
): Promise<string> {
	return new Promise((resolve, reject) => {
		execFile(
			program,
			words,
			{ timeout: withinMs, encoding: "utf8" },
			(error, stdout, stderr) => {
				const key = stdout.trim();
				if (error || !key) {
					const why = whyNoKey(program, words, stderr, error, withinMs);
					reject(new Error(`${UNRESOLVED}: ${why}`));
					return;
				}
				resolve(key);
			},
		);
	});
}

/** How every failed resolve begins. */
const UNRESOLVED = "Gateway key could not be resolved";

/** The longest line of a command's own that a request's failure carries. */
const SAID_AT_MOST = 200;

/** Node's code for a command stopped for printing more than is read. */
const PRINTED_TOO_MUCH = "ERR_CHILD_PROCESS_STDIO_MAXBUFFER";

/**
 * The last line a failed command said of itself, where a request's
 * failure may carry it: `undefined` where it said none, and `null`
 * where it said one that is kept back, since it runs past
 * {@link SAID_AT_MOST} characters, holds a character no plain line has, or
 * names the command by every one of its `words`, as a usage line
 * does. A line that holds only some of them is carried: the tool's
 * own cure often names its program's next word.
 */
function lastSaid(
	stderr: string,
	words: readonly string[],
): string | null | undefined {
	const line = stderr.trim().split("\n").filter(Boolean).at(-1)?.trim();
	if (line === undefined || line === "") return undefined;
	const namesItself =
		words.length > 0 && words.every((word) => line.includes(word));
	const plain = [...line].every((character) => character >= " ");
	return line.length > SAID_AT_MOST || namesItself || !plain ? null : line;
}

/**
 * Why a told command gave no key: the last line it said of itself,
 * where that may be carried ({@link lastSaid}) and the command wasn't
 * stopped for running long, else fixed words that name its program,
 * how it ended and the setting that names it, never its other words,
 * which a request's failure would carry to where a model reads them.
 */
function whyNoKey(
	program: string,
	words: readonly string[],
	stderr: string,
	error: ExecFileException | null,
	withinMs: number,
): string {
	const named = `the launcher's command (${program}), which tokenCommand in the workplace section of this machine's package config names,`;
	if (error?.code === "ENOENT") {
		return `${named} wasn't found by the host; mend the program's name there or the host's PATH, and restart the host`;
	}
	const said = lastSaid(stderr, words);
	const ranLong = error?.killed === true && error.code !== PRINTED_TOO_MUCH;
	if (typeof said === "string" && !ranLong) return said;
	const how = ranLong
		? `was stopped after ${withinMs / 1000} seconds`
		: error
			? `ended ${error.code ?? error.signal ?? "badly"}`
			: "printed no key";
	const why =
		said === undefined
			? "and said nothing of why"
			: said === null
				? "and its last line is kept from here, since it runs long, isn't plain or names the command whole"
				: `saying last: ${said}`;
	return `${named} ${how} ${why}; run it by hand as the host's user to see`;
}
