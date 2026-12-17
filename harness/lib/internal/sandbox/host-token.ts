/**
 * A change host's token for the agent fence, asked for outside it.
 *
 * Where a place of work keeps its changes on a host of its own, its
 * tools take a bearer for that host from one variable when another
 * names the host, and send it to that host alone. Inside the fence they
 * otherwise find no credential, since the program that prints one
 * answers only outside, and the place's token cache is hidden: so a
 * fenced session could neither read a pull request nor push a branch
 * with them.
 *
 * So pi asks that program here, outside, and hands each fenced command
 * the token and the host. It is a token for the change host as the
 * person, writing included, for up to a day: less than an unfenced
 * session holds, which is the whole token cache, but more than the
 * GitHub door gives, which keeps its token outside. That risk is
 * recorded (ISXEG8, 23 November) and closes once the change host stands
 * behind the door the way GitHub does, the command holding only a
 * stand-in. A machine without the program, or whose program gives no
 * token, hands none, and the place's tools inside fail as they did
 * before. Where no owner here can be trusted, nothing is asked at all.
 *
 * The package holds no host's name, no program's and no variable's.
 * The host is the one the machine's config names as its change host
 * (`../workplace/change-host.ts`); which program prints its token, with
 * which words, and which two variables a command reads them from, the
 * config tells too (`../workplace/change-host-token.ts`). Both are read
 * from the home folder's own config each time a token is asked for, as
 * the fence reads what its machine hides, and only where no link leads
 * that file out of the home's settings, so no fenced command can move
 * the host a token is asked for, the program that is run or the names
 * it is handed under. A machine whose config names no host, or names
 * one that can't be read, asks for nothing and hands no token, and so
 * does one whose config tried to say how its token is asked and can't
 * be read. A machine whose config says nothing of how is asked as
 * every machine was before a config could say
 * (`host-token-told-before.ts`).
 */

import { execFileSync } from "node:child_process";
import { toldChangeHost } from "../workplace/change-host.ts";
import {
	type HostTokenTold,
	toldHostToken,
} from "../workplace/change-host-token.ts";
import { HOST_TOKEN_BEFORE } from "./host-token-told-before.ts";
import {
	type NoOwner,
	noOwner,
	systemFolders,
	systemProgram,
} from "./system-program.ts";

/**
 * Where a place's program lies: its installer puts it in
 * `/usr/local/bin`, which only root writes, and never in the system's
 * own profiles.
 */
const PROGRAM_FOLDERS = ["/usr/local/bin"] as const;

/**
 * How long one answer is used before asking again. The program keeps
 * its own token until it is nearly spent, so asking costs a few
 * milliseconds, and asking every quarter hour notices a fresh login
 * soon.
 */
export const ASK_EVERY_MS = 15 * 60_000;

/**
 * The least a token must have left to be handed on. A command started
 * with it may run for hours, so one with less is asked for afresh.
 */
export const FRESH_BELOW_MS = 2 * 60 * 60_000;

/**
 * How long the program has to answer before a command runs without it.
 * The call holds pi's shared host while it waits, and the program
 * answers in under half a second even when it makes a token afresh, so
 * a hung one costs the host at most four seconds a quarter hour.
 */
const PATIENCE_MS = 2000;

/** A JWT: three base64url parts, each letters, digits, `-` and `_`. */
const JWT = /^[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/;

/** The longest token taken, well past a workplace token's 1 to 2 KiB. */
const LONGEST = 8192;

/**
 * What a fenced command is handed for its change host: the token, the
 * host it is for, and the two variables the machine names them by.
 */
export interface HostHanded {
	readonly token: string;
	readonly host: string;
	readonly names: HostTokenTold["variables"];
}

/** Gives a change host's token and host for a fenced command, or nothing. */
export type HostTokenSource = () => HostHanded | undefined;

/**
 * Asks the program `told` names for a token for `host`, afresh or from
 * its cache, throwing when it gives none.
 */
export type TokenAsk = (
	told: HostTokenTold,
	fresh: boolean,
	host: string,
) => string;

/**
 * What the program runs with: who it runs as and where its broker
 * listens, and a `PATH` of the system's own folders alone. pi's own
 * `PATH` can hold a folder a fenced command writes, such as a project's
 * `.direnv/bin`, and the program, run outside the fence, would find a
 * program planted there.
 */
export function askEnvironment(
	env: NodeJS.ProcessEnv = process.env,
	folders: readonly string[] = systemFolders(),
): NodeJS.ProcessEnv {
	const kept = ["HOME", "USER", "LOGNAME", "XDG_RUNTIME_DIR", "LANG"];
	return {
		...Object.fromEntries(
			kept.flatMap((name) => {
				const value = env[name];
				return value === undefined ? [] : [[name, value]];
			}),
		),
		PATH: folders.join(":"),
	};
}

/**
 * The words the program is run with: the command's own after its
 * program, then the host, then the word for a fresh one where one is
 * asked for and the machine names it.
 */
export function askWords(
	told: HostTokenTold,
	fresh: boolean,
	host: string,
): string[] {
	return [
		...told.command.slice(1),
		host,
		...(fresh && told.fresh !== undefined ? [told.fresh] : []),
	];
}

/**
 * Runs the program from where only root puts it, or throws when it
 * isn't there. It runs while pi waits, at most twice a quarter hour and
 * up to `PATIENCE_MS` each; it answers from its cache in a few
 * milliseconds.
 */
function askProgram(told: HostTokenTold, fresh: boolean, host: string): string {
	const program = systemProgram(told.command[0] ?? "", PROGRAM_FOLDERS);
	if (!program) throw new Error("no such program where only root puts it");
	return execFileSync(program, askWords(told, fresh, host), {
		encoding: "utf8",
		timeout: PATIENCE_MS,
		stdio: ["ignore", "pipe", "ignore"],
		env: askEnvironment(),
	});
}

/**
 * How this machine's token is asked for and handed on: as its own
 * config tells it; as every machine's was before a config could say,
 * where the config says nothing of it; and by nothing where the config
 * tried to say and can't be read, so a slip in it hands a fenced
 * command less, never something else.
 */
export function askedBy(home?: string): HostTokenTold | undefined {
	const settled = toldHostToken(home);
	if (settled.unread !== undefined) return undefined;
	return settled.value ?? HOST_TOKEN_BEFORE;
}

/**
 * When `token` runs out, in milliseconds, read from its claims; nothing
 * when it isn't a JWT or names no expiry. The signature isn't checked:
 * the host checks it, and this only says when to ask again.
 */
export function expiresAt(token: string): number | undefined {
	if (token.length > LONGEST || !JWT.test(token)) return undefined;
	const claims = token.split(".")[1] ?? "";
	try {
		const exp: unknown = JSON.parse(
			Buffer.from(claims, "base64url").toString("utf8"),
		)?.exp;
		return typeof exp === "number" && Number.isFinite(exp)
			? exp * 1000
			: undefined;
	} catch {
		// Claims that aren't JSON: not a token to hand on.
		return undefined;
	}
}

/**
 * A source that asks the program at most once a quarter hour, keeping
 * its answer, a refusal included, so a machine without the program pays
 * a failed lookup a few times an hour rather than once a command. A
 * token with under two hours left is asked for afresh, where the
 * machine names a word for that; when that fails, the one in hand
 * serves until the quarter hour or its expiry, whichever is sooner, so
 * a failing program is asked no more often than a working one. A token
 * that is spent, or isn't a JWT, is never handed on.
 *
 * Where `unowned` says no owner here can be trusted, nothing is asked,
 * since no program found could be trusted either. Nothing is said of
 * it: the fence is refused there before any command asks for a token,
 * and that refusal already says why (`sandbox.ts`). The guard stays so
 * that a fence built some other way still never runs a program from an
 * untrusted folder.
 *
 * `host` says the machine's change host, and `told` how its token is
 * asked for, as each answer is asked for, and the answer is kept with
 * the host it was asked for and the names it was told to go under: a
 * config that names another host, other names, or none, is heard at
 * the next quarter hour, and no token is ever handed on beside a host
 * it wasn't made for or under a name it wasn't asked with.
 */
export function hostTokens(
	ask: TokenAsk = askProgram,
	now: () => number = Date.now,
	unowned: () => NoOwner | undefined = () => noOwner(),
	host: () => string | undefined = () => toldChangeHost(),
	told: () => HostTokenTold | undefined = () => askedBy(),
): HostTokenSource {
	let held: { handed: HostHanded | undefined; until: number } | undefined;
	const lasting = (token: string | undefined, at: number) =>
		token !== undefined && (expiresAt(token) ?? 0) - at >= FRESH_BELOW_MS;
	return () => {
		const at = now();
		if (held && at < held.until) return held.handed;
		const trusted = unowned() === undefined;
		const to = trusted ? host() : undefined;
		const how = to === undefined ? undefined : told();
		if (to === undefined || how === undefined) {
			held = { handed: undefined, until: at + ASK_EVERY_MS };
			return undefined;
		}
		let token = tried(ask, how, false, to);
		// A fresh one only replaces it when one comes: a token with an hour
		// left still serves a command that ends sooner. A machine that
		// names no word for a fresh one would only be given the same again.
		if (!lasting(token, at) && how.fresh !== undefined) {
			token = tried(ask, how, true, to) ?? token;
		}
		const expiry = token === undefined ? 0 : (expiresAt(token) ?? 0);
		const handed =
			token !== undefined && expiry > at
				? { token, host: to, names: how.variables }
				: undefined;
		const next = at + ASK_EVERY_MS;
		const until =
			handed === undefined
				? next
				: Math.min(
						next,
						lasting(handed.token, at) ? expiry - FRESH_BELOW_MS : expiry,
					);
		held = { handed, until };
		return handed;
	};
}

/** The program's answer for `host`, trimmed, or nothing when it gives none. */
function tried(
	ask: TokenAsk,
	told: HostTokenTold,
	fresh: boolean,
	host: string,
): string | undefined {
	try {
		const answer = ask(told, fresh, host).trim();
		return expiresAt(answer) === undefined ? undefined : answer;
	} catch {
		// No such program on this machine, its service down, or the broker
		// said no: commands run without the change host, as they did before.
		return undefined;
	}
}

/**
 * What a fenced command is handed for its change host, given what was
 * `handed`: the token and the host, under the names they were asked
 * with.
 */
export function hostVariables(
	handed: HostHanded | undefined,
): Record<string, string> {
	return handed
		? {
				[handed.names.token]: handed.token,
				[handed.names.host]: handed.host,
			}
		: {};
}
