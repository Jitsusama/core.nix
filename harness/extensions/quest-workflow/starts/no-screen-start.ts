/**
 * A pi started to run with no screen of pi's handing its session to its
 * realm's host before it draws, and leaving its tender in its place.
 *
 * A node starts such a session as it starts any: a plain `pi` in a hold,
 * here with `PI_SCREEN=none` (lib/internal/session/screen-variable.ts).
 * A plain pi always draws, and only a host binds a conversation with no
 * screen (host/engine/headless.ts). So this pi, in quest-workflow's
 * factory before any frame, asks its realm's background host to open
 * the session with what it was started with (its folder, model, first
 * words, sprout seed and quest), and then becomes the session's tender
 * (host/tender/tender.mjs): the same process id, so the hold never sees
 * an exit, and the hold lives as long as the session does
 * (host/service/tended.ts). A start given anything else, a flag a host
 * can't be told or words to say first, keeps its screen rather than
 * run without them.
 *
 * The tender is handed the way back as it starts ({@link plainPi}):
 * this pi's own program and the flags that say which model it runs,
 * to become on the session's log once the session leaves its host for
 * plain pi, and the variables that pi starts without.
 *
 * A start its node says has no person keeps its screen too. Under a host
 * a session is read as one with a person (lib/internal/session/
 * no-person.ts), since the hold its process runs in is the host's, so
 * every ask, gate and chime of such a start would wait there on
 * nobody. Here, in its own hold, it learns the node's word as any start
 * does and refuses each road to a person. The asking is of the worker
 * socket its machine names, and of nobody where it names none: a
 * machine made for the person starts no session without one.
 *
 * A pi started again on a log (`--session FILE`), as a hold's restart
 * is, tends the conversation its host already holds on that log, or has
 * the host adopt the log first.
 *
 * Only the pi a hold runs for its person is taken: one in a host is
 * bound there already, and one with no terminal of its own, or told to
 * print, is a run inside a session (a subagent, a check) that inherited
 * the variable from it. A pi that can't be handed over keeps pi's
 * screen, drops the variable so nothing it starts or carries asks again,
 * and says why once it is up: with no host listening, a start that
 * failed would leave its person nothing at all.
 */

import { spawnSync } from "node:child_process";
import { accessSync, constants } from "node:fs";
import { isAbsolute } from "node:path";
import { fileURLToPath } from "node:url";
import {
	hostKey,
	hostRealm,
	hostSocketPath,
} from "../../../host/service/address.ts";
import type { ControlRequest } from "../../../host/service/protocol.ts";
import { hosted, sessionEnv } from "../../../lib/core/session/index.ts";
import { startsOwn } from "../../../lib/internal/automated.ts";
import { runtimeDir } from "../../../lib/internal/paths.ts";
import {
	replaceInPlace,
	runnable,
} from "../../../lib/internal/process/replace-in-place.ts";
import {
	carriedEnvironment,
	leftBehind,
} from "../../../lib/internal/session/carried-environment.ts";
import { restartCommand } from "../../../lib/internal/session/park.ts";
import {
	asksNoScreen,
	SCREEN_VARIABLE,
} from "../../../lib/internal/session/screen-variable.ts";
import { uuidv7 } from "../../../lib/internal/session/uuidv7.ts";
import {
	controlRequest,
	hostProtocol,
} from "../../../lib/mesh/host-control.ts";
import { nodeSocket } from "../../../lib/mesh/node.ts";
import { startUnattended } from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { seedSayingNoKind } from "../../../lib/roles/index.ts";
import { isThinkingLevel } from "../../../lib/thinking/index.ts";
import { type ControlCall, OPEN_PATIENCE_MS } from "../verbs/spawn-host.ts";
import { flagValue, modelOf } from "./launched-spawn.ts";

/** The flags of a pi that prints and ends, which has no screen to give up. */
const PRINTS = ["-p", "--print", "--mode", "--export", "--list-models"];

/** The flags, each with a value, that a host is told what they say. */
const TOLD = new Set(["--session", "--model", "--thinking"]);

/**
 * The flags, each with a value, that a start on a log may carry and a
 * host needn't be told: a restart gives them again (park.ts), and the
 * log holds the model the session runs.
 */
const HELD_BY_ITS_LOG = new Set(["--models", "--provider"]);

/** What handing a start with no screen to its host needs. */
export interface NoScreenFacts {
	readonly argv: readonly string[];
	readonly env: Readonly<Record<string, string | undefined>>;
	/** The folder this pi was started in. */
	readonly cwd: string;
	/** Whether this pi has a terminal of its own, both ways. */
	readonly terminal: boolean;
	/** Why this process can't become its tender, or nothing when it can. */
	readonly irreplaceable: () => string | undefined;
	readonly call?: ControlCall;
	/**
	 * Whether the node at a worker socket says this start has no person,
	 * or nothing where it gave no answer; the node itself is asked where
	 * this is left out.
	 */
	readonly noPerson?: (socket: string) => Promise<boolean | undefined>;
}

/** Where a start with no screen went. */
export type NoScreenStart =
	/**
	 * Not handed over. With no `note`, no start this is for: pi starts
	 * as it would have. With one, asked for and not had: pi keeps its
	 * screen and says it.
	 */
	| { readonly handed: false; readonly note?: string }
	/** Its host runs it as `sessionId`, tended at `socket`. */
	| {
			readonly handed: true;
			readonly socket: string;
			readonly sessionId: string;
	  };

/** Whether `argv` holds one of `flags`, as `--flag` or `--flag=value`, up to `--`. */
function flagged(argv: readonly string[], flags: readonly string[]): boolean {
	for (const arg of argv) {
		if (arg === "--") return false;
		if (flags.some((flag) => arg === flag || arg.startsWith(`${flag}=`)))
			return true;
	}
	return false;
}

/**
 * The first of pi's own words in `argv` that a host can't be told: a
 * flag past those it takes, or words to say first, which a node hands a
 * start in its environment. Nothing when the host can be told all of it.
 */
function untold(argv: readonly string[]): string | undefined {
	const words = argv.slice(2);
	const resumed = flagged(words, ["--session"]);
	for (let at = 0; at < words.length; at += 1) {
		const word = words[at] ?? "";
		const [flag = "", inline] = word.split(/[=](.*)/s, 2);
		if (!word.startsWith("-") || word === "--") return "words to say first";
		if (!(TOLD.has(flag) || (resumed && HELD_BY_ITS_LOG.has(flag))))
			return flag;
		if (inline === undefined) at += 1;
	}
	return undefined;
}

function kept(why: string): NoScreenStart {
	return {
		handed: false,
		note: `This session was started to run with no screen of pi's (${SCREEN_VARIABLE}=none) and kept pi's screen: ${why}. It runs here as any session does, and nothing it starts asks for no screen.`,
	};
}

function messageOf(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/**
 * Why the start `facts` tell of can't run under a host for want of a
 * person, or nothing where its node says it has one or its machine
 * names no worker socket to ask at. A node that gives no answer has
 * not said a person is there, so that start keeps its screen too.
 */
async function personless(facts: NoScreenFacts): Promise<string | undefined> {
	const socket = workerSocket({ ...facts.env });
	if (socket === undefined) return undefined;
	const none = await (facts.noPerson ?? startUnattended)(socket).catch(
		() => undefined,
	);
	if (none === false) return undefined;
	return none
		? "its node says it was started with no person, and its host would run it as a session with one, so what it asked there would wait on nobody"
		: "its node gave no answer on whether it was started with no person, and its host would run it as a session with one";
}

/**
 * Hand the start `facts` tell of to its realm's background host, when
 * it asks for no screen and is the pi a hold runs for its person.
 */
export async function startWithNoScreen(
	facts: NoScreenFacts,
): Promise<NoScreenStart> {
	const { argv, env } = facts;
	if (!asksNoScreen(env)) return { handed: false };
	if (!facts.terminal || flagged(argv, PRINTS)) return { handed: false };
	const lost = untold(argv);
	if (lost !== undefined)
		return kept(
			`it was started with ${lost}, which its host can't be told; a host takes --model, --thinking and --session, and first words from its environment`,
		);
	const sessionFile = flagValue(argv, "--session");
	if (sessionFile !== undefined && !isAbsolute(sessionFile))
		return kept(`its log, ${sessionFile}, is named by no whole path`);
	const fixed = facts.irreplaceable();
	if (fixed)
		return kept(`this pi can't leave a tender in its place (${fixed})`);
	const dropped = leftBehind({ ...env });
	if (dropped !== undefined)
		return kept(
			`its ${dropped} is set to more than a plain word, which its host is never handed, so it would run there without it`,
		);
	const nobody = await personless(facts);
	if (nobody) return kept(nobody);
	let key: string;
	let socket: string;
	try {
		const realm = hostRealm(env);
		key = hostKey(realm, "background");
		socket = hostSocketPath(realm, "background", runtimeDir({ ...env }));
	} catch (error) {
		return kept(`no host can be named for it (${messageOf(error)})`);
	}
	const call = facts.call ?? controlRequest;
	const carried = carriedEnvironment({ ...env });
	try {
		if (sessionFile !== undefined) {
			const { parseListResult } = await hostProtocol();
			const list = await call(socket, { v: 1, id: uuidv7(), op: "list" });
			if (!list.ok)
				return kept(
					`the ${key} host wouldn't list what it holds: ${list.error.code}, ${list.error.message}`,
				);
			const held = parseListResult(list.result).sessions.find(
				(one) => one.file === sessionFile,
			);
			if (held) return { handed: true, socket, sessionId: held.sessionId };
		}
		const request: ControlRequest =
			sessionFile === undefined
				? opening(facts, carried)
				: {
						v: 1,
						id: uuidv7(),
						op: "adopt",
						sessionFile,
						attended: false,
						...(carried ? { env: carried } : {}),
					};
		const reply = await call(socket, request, OPEN_PATIENCE_MS);
		if (!reply.ok)
			return kept(
				`the ${key} host refused it: ${reply.error.code}, ${reply.error.message}`,
			);
		const { parseOpenResult } = await hostProtocol();
		return {
			handed: true,
			socket,
			sessionId: parseOpenResult(reply.result).sessionId,
		};
	} catch (error) {
		const code = error instanceof Error ? Reflect.get(error, "code") : "";
		if (code === "ENOENT" || code === "ECONNREFUSED" || code === "ENOTSOCK")
			return kept(`no ${key} host is listening at ${socket}`);
		return kept(
			`the ${key} host gave no answer to read (${messageOf(error)}), so it may hold a session of this start's all the same: look at what it lists`,
		);
	}
}

/** The open that starts a fresh session as this pi was started. */
function opening(
	facts: NoScreenFacts,
	carried: ReturnType<typeof carriedEnvironment>,
): ControlRequest {
	const { env } = facts;
	const named = modelOf(flagValue(facts.argv, "--model"));
	const { model } = named;
	const thinkingLevel =
		named.thinkingLevel ?? flagValue(facts.argv, "--thinking");
	const first = startsOwn(env.QUEST_WORKFLOW_FIRST_TEXT || undefined);
	// A start that names its own model keeps it, and the conversation a
	// host opens can't read this command line to learn that it did: its
	// seed goes on saying no kind of work (lib/roles/handed.ts). Only
	// where the open says the model: a word that names no provider is
	// told no host, and a seed stripped for it would leave the session
	// on neither what its start named nor what its kind chose.
	const seed = env.QUEST_WORKFLOW_SPROUT;
	const sprout = seed && model ? seedSayingNoKind(seed) : seed;
	return {
		v: 1,
		id: uuidv7(),
		op: "open",
		cwd: facts.cwd,
		attended: false,
		...(env.QUEST_WORKFLOW_AUTOLOAD_ID
			? { quest: env.QUEST_WORKFLOW_AUTOLOAD_ID }
			: {}),
		...(model ? { model } : {}),
		...(thinkingLevel !== undefined && isThinkingLevel(thinkingLevel)
			? { thinkingLevel }
			: {}),
		...(first ? { first } : {}),
		...(sprout ? { sprout } : {}),
		...(env.QUEST_WORKFLOW_ORCHESTRATE === "1" ? { orchestrate: true } : {}),
		...(carried ? { env: carried } : {}),
	};
}

/** The tender's program, beside the host's code. */
const TENDER = fileURLToPath(
	new URL("../../../host/tender/tender.mjs", import.meta.url),
);

/**
 * What node is told as it starts the tender: the tender reads the one
 * typed file that names a socket, and node would say in the hold that
 * the package names no module type for it.
 */
const TENDER_QUIET = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/** Why this process can't become the tender, or nothing when it can. */
function irreplaceable(): string | undefined {
	if (process.execve === undefined) return "this node has no execve";
	if (!runnable(process.execPath))
		return `${process.execPath} can't be run any more`;
	try {
		accessSync(TENDER, constants.R_OK);
	} catch (error) {
		return messageOf(error);
	}
	return undefined;
}

/**
 * The variables the pi a tender becomes starts without: what asked for
 * no screen, the session its first pi named, and what the first start
 * alone was given. This pi hands over before it takes those out of its
 * environment (lib/core/session/env.ts) and its host was told them, so
 * a pi started with them would say the session's first words again.
 */
const LEFT_BY_PLAIN = [
	SCREEN_VARIABLE,
	"PI_SESSION_FILE",
	"PI_SESSION_ID",
	"QUEST_WORKFLOW_AUTOLOAD_ID",
	"QUEST_WORKFLOW_FIRST_WORDS",
	"QUEST_WORKFLOW_FIRST_TEXT",
	"QUEST_WORKFLOW_SPROUT",
	"QUEST_WORKFLOW_ORCHESTRATE",
];

/**
 * The pi a tender becomes once its session leaves its host for plain
 * pi, as node is told it: what node itself was started with, this pi's
 * program, and the flags that say which model it runs. It names no
 * log, since the host names the session's as it leaves: a session may
 * have become another since.
 */
export function plainPi(
	argv: readonly string[] = process.argv,
	execArgv: readonly string[] = process.execArgv,
): string[] {
	const [, script, ...args] = argv;
	if (script === undefined) return [];
	// Past the program, `--session` and the log, which are named anew.
	return [...execArgv, script, ...restartCommand("", args, "").slice(3)];
}

/**
 * What the tender of `sessionId` at the host on `socket` is started
 * with: the host's socket, the session, and the socket this machine's
 * node takes a tender's word at, so the tender tells the node which
 * session its hold tends. That is the worker socket where `env` names
 * one, since a session there reaches its node no other way, and else
 * the node's own where `env` names a realm. With neither the node is
 * told nothing, and names no hold for the session. Where `plain` names
 * the pi to become ({@link plainPi}), it follows a `--`, behind the
 * variables that pi starts without.
 */
export function tenderArguments(
	socket: string,
	sessionId: string,
	env: NodeJS.ProcessEnv = process.env,
	plain: readonly string[] = [],
): string[] {
	const node = workerSocket(env) ?? nodeSocket(env);
	return [
		"--socket",
		socket,
		"--session",
		sessionId,
		...(node === undefined ? [] : ["--node", node]),
		...(plain.length === 0
			? []
			: ["--without", LEFT_BY_PLAIN.join(","), "--", ...plain]),
	];
}

/**
 * End this pi and leave the tender of `sessionId` in its place: the
 * same process where it can be replaced, and otherwise its child, held
 * until the tender ends, so the hold is never without one.
 */
function leaveTender(socket: string, sessionId: string): void {
	process.once("exit", () => {
		const argv = [
			TENDER_QUIET,
			TENDER,
			...tenderArguments(socket, sessionId, process.env, plainPi()),
		];
		const { NODE_OPTIONS: _, ...env } = process.env;
		// Node calls execve experimental and would print so in the hold.
		process.removeAllListeners("warning");
		replaceInPlace(
			process.execve?.bind(process),
			[process.execPath, ...argv],
			env,
		);
		// Not replaced: the tender runs under this process, which waits on it.
		spawnSync(process.execPath, argv, { env, stdio: "inherit" });
	});
	process.exit(0);
}

/**
 * As this pi starts, before it draws: when it was started to run with
 * no screen of pi's, hand its session to its realm's host and `leave`
 * its tender here, which by default ends this pi. Answers what the pi
 * should say once it is up when it kept its screen instead, if anything.
 */
export async function settleNoScreenStart(
	facts?: NoScreenFacts,
	leave: (socket: string, sessionId: string) => void = leaveTender,
): Promise<string | undefined> {
	// A host's conversation is bound by its host, and never reads the
	// process's folder or terminal.
	if (hosted()) return undefined;
	if (!asksNoScreen(process.env) && facts === undefined) return undefined;
	const start = await startWithNoScreen(
		facts ?? {
			argv: process.argv,
			env: process.env,
			cwd: process.cwd(),
			terminal: process.stdin.isTTY === true && process.stdout.isTTY === true,
			irreplaceable,
		},
	);
	if (start.handed) {
		leave(start.socket, start.sessionId);
		return undefined;
	}
	// Kept its screen: what it carries to a restart, and what it starts,
	// must not say otherwise.
	if (start.note !== undefined) sessionEnv().delete(SCREEN_VARIABLE);
	return start.note;
}
