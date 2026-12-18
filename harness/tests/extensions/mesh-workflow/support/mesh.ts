/**
 * What every test of the mesh as a session meets it runs in: a fresh
 * mesh under a temporary folder, with a session whose record names its
 * quest, and the sessions a test starts shut down after it. Importing
 * this sets that up around every test in the file.
 *
 * Beside it, the pieces several of those tests share: a session started
 * on the extension with just enough of pi, another peer's message,
 * presence and lease as it would write them, a classifier's answer, and
 * the fixture's quest.
 */

import {
	appendFileSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, expect, vi } from "vitest";
import {
	type MeshPaths,
	meshWorkflow,
} from "../../../../extensions/mesh-workflow/index.ts";
import type { ExecResult } from "../../../../lib/core/exec/exec.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import {
	type Authored,
	answerAuthored,
} from "../../../../lib/internal/session/authored.ts";
import { PARK_ASK } from "../../../../lib/internal/session/park.ts";
import { letIn } from "../../../../lib/internal/session/turned-away.ts";
import { ALL } from "../../../../lib/mesh/group.ts";
import { createBoard, type Lease } from "../../../../lib/mesh/lease.ts";
import type { Draft, Message } from "../../../../lib/mesh/message.ts";
import {
	createPresences,
	type Presence,
} from "../../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../../lib/mesh/transport.ts";
import { verdictsFile } from "../../../../lib/mesh/waiting.ts";
import { alongside } from "../../../support/turn-end.ts";

/** The session every test starts, by its id. */
export const session = "01a15f3a-2255-7463-9909-afa624b025fe";

/**
 * The test's temporary folder and the mesh's folders under it, made
 * fresh before each test. A test that needs another folder, such as
 * what waits on the person, adds it to `paths` before it starts a session.
 */
export const fixture: {
	root: string;
	paths: MeshPaths;
	// What a command the extension runs through pi answers, for a test
	// that fakes one; with none, running a command fails as it would
	// with no such program.
	exec?: (command: string, args: readonly string[]) => Promise<ExecResult>;
	// Which messages pi refuses to send, throwing, as a runtime gone
	// stale does; with none, every message is sent.
	unsent?: (message: Sent["message"]) => boolean;
	// The header of the session's log, for a test that reads which log
	// it was made from; with none, the log says no header.
	header?: { readonly parentSession?: string };
	// Whether a start's extensions are starting still as the session is
	// answered: its start then ends when the case fires pi's
	// `resources_discover`; with none, every start ends as it is made.
	starting?: boolean;
} = {
	root: "",
	paths: { mesh: "", sessions: "", quests: "" },
};

/** How to shut down each session the test started. */
let stops: (() => Promise<void>)[] = [];

beforeEach(() => {
	fixture.root = mkdtempSync(join(tmpdir(), "mesh-workflow-"));
	fixture.paths = {
		mesh: join(fixture.root, "mesh"),
		sessions: join(fixture.root, "sessions"),
		quests: join(fixture.root, "quests"),
	};
	fixture.exec = undefined;
	fixture.unsent = undefined;
	fixture.header = undefined;
	fixture.starting = undefined;
	mkdirSync(fixture.paths.sessions, { recursive: true });
	writeFileSync(
		join(fixture.paths.sessions, `${session}.json`),
		JSON.stringify({ quest: "QEST-20261021-7M6JKG" }),
		"utf8",
	);
	stops = [];
});

afterEach(async () => {
	for (const stop of stops) await stop();
	// A carry that carried marks its session as taking nothing for as long
	// as the process holds it, and every test here starts the one id.
	letIn(session);
	rmSync(fixture.root, { recursive: true, force: true });
});

/** What the extension handed pi to send, with the options it asked for. */
export type Sent = {
	message: {
		customType: string;
		content: string;
		display?: boolean;
		details?: unknown;
	};
	options: unknown;
};
type Handler = (event: unknown, ctx: unknown) => unknown;
type Command = {
	handler: (args: string, ctx: unknown) => Promise<void>;
};
/** A message renderer the extension registered with pi. */
export type Renderer = (
	message: Sent["message"],
	options: { expanded: boolean },
	theme: unknown,
) => { render: (width: number) => string[] };

/**
 * A session's environment naming a realm whose node isn't there, for a
 * test that means no node to answer: an empty one would fall back to the
 * machine's own realm file and, on a Mac, its temporary folder, and so
 * reach a real node.
 */
export function noNode(): NodeJS.ProcessEnv {
	return {
		MYCELIUM_REALM: "work",
		XDG_RUNTIME_DIR: join(fixture.root, "no-node"),
	};
}

/** How a standing context's ledger entry is named, after its context. */
const LEDGER = "-ledger";

/** The event each prompt opens with, which every handler of it hears. */
const PROMPT = "before_agent_start";

/**
 * A prompt's handlers each run, as pi runs them, on one event that
 * carries the prompt's sections; the answer is the last one given, as
 * the mesh's own handler comes after the advisory's standing context.
 */
function everyPrompt(before: Handler | undefined, handler: Handler): Handler {
	return async (payload, ctx) => {
		const event = {
			systemPromptOptions: { sections: {} },
			...(payload as object),
		};
		const earlier = await before?.(event, ctx);
		return (await handler(event, ctx)) ?? earlier;
	};
}

/** Start a session on the extension, with just enough of pi to run it. */
export async function startSession(
	env: NodeJS.ProcessEnv = {},
	ctx: Record<string, unknown> = {},
	branch: unknown[] = [],
	settling = { settleMs: 40, spreadMs: 0 },
	waitCheckMs = 60_000,
	// Said on the bus once the extension loads, before the session starts,
	// and heard there from then, as another extension's answers are.
	early: (
		emit: (channel: string, data: unknown) => void,
		on: (channel: string, handler: (data: unknown) => void) => void,
	) => void = () => {},
	lookAgainMs = 60_000,
) {
	// No machine's owners file: a test reads only the one it writes.
	env.PI_OWNERS_FILE ??= join(fixture.root, "no-owners.txt");
	// No machine's stops of the person's: a test reads only one it writes.
	env.PINEAPPLE_STOPS_DIR ??= join(fixture.root, "stops");
	mkdirSync(env.PINEAPPLE_STOPS_DIR, { recursive: true });
	// No machine's quest workspaces: a test reads only the arrival it records.
	env.PI_QUEST_WORKSPACES ??= join(fixture.root, "no-workspaces");
	// No machine's runtime folder either: one left unnamed falls back, on a
	// Mac, to its cache folder, where the machine's own node answers.
	if (!env.XDG_RUNTIME_DIR && !env.AGENTS_RUNTIME_DIR) {
		env.XDG_RUNTIME_DIR = join(fixture.root, "no-node");
	}
	const sent: Sent[] = [];
	// What the extension said to the session as its user's own message.
	const said: string[] = [];
	const emitted: [string, unknown][] = [];
	const bus = new Map<string, ((data: unknown) => void)[]>();
	const entries: { type: string; data: unknown }[] = [];
	// A standing context's ledger, kept apart from the entries tests count.
	const ledgers: { type: "custom"; customType: string; data: unknown }[] = [];
	const lifecycle = new Map<string, Handler>();
	const commands = new Map<string, Command>();
	const renderers = new Map<string, Renderer>();
	const tools = new Map<
		string,
		{
			/** What the tool says of itself, as a conversation reads it. */
			description: string;
			/** Its line in a conversation's opening words, where it has one. */
			promptSnippet?: string;
			execute: (...args: unknown[]) => Promise<{ content: { text: string }[] }>;
		}
	>();
	const pi = {
		on: (event: string, handler: Handler) =>
			lifecycle.set(
				event,
				event === PROMPT
					? everyPrompt(lifecycle.get(event), handler)
					: alongside(lifecycle, event, handler),
			),
		registerTool: (tool: { name: string }) =>
			tools.set(tool.name, tool as never),
		sendMessage: (message: Sent["message"], options?: unknown) => {
			if (fixture.unsent?.(message)) throw new Error("this runtime is stale");
			sent.push({ message, options });
		},
		sendUserMessage: (text: string) => said.push(text),
		appendEntry: (type: string, data: unknown) => {
			if (type.endsWith(LEDGER)) {
				ledgers.push({ type: "custom", customType: type, data });
				return;
			}
			entries.push({ type, data });
			// As pi writes an entry to the session's log once it has one,
			// which only a test that wrote the file does.
			const log = join(fixture.root, `${session}.jsonl`);
			if (!existsSync(log)) return;
			const entry = { type: "custom", customType: type, data };
			appendFileSync(log, `${JSON.stringify(entry)}\n`);
		},
		exec: (command: string, args: readonly string[]) =>
			fixture.exec
				? fixture.exec(command, args)
				: Promise.reject(new Error(`no ${command} in this test`)),
		registerEntryRenderer: () => {},
		registerMessageRenderer: (type: string, renderer: Renderer) =>
			renderers.set(type, renderer),
		registerCommand: (name: string, command: Command) =>
			commands.set(name, command),
		events: {
			// Answers how to stop listening, as pi's bus does.
			on: (channel: string, handler: (data: unknown) => void) => {
				bus.set(channel, [...(bus.get(channel) ?? []), handler]);
				return () => {
					bus.set(
						channel,
						(bus.get(channel) ?? []).filter((one) => one !== handler),
					);
				};
			},
			emit: (channel: string, data: unknown) => {
				emitted.push([channel, data]);
				for (const handler of bus.get(channel) ?? []) handler(data);
			},
		},
	};
	// The review integration's side, which says who wrote a change: no
	// host claims a URL until a test says otherwise.
	let authorship: (url: string) => Authored = () => ({ by: "no-change" });
	answerAuthored(pi.events as never, async (url) => authorship(url));
	meshWorkflow(
		fixture.paths,
		env,
		settling,
		waitCheckMs,
		lookAgainMs,
	)(pi as never);
	early(pi.events.emit, pi.events.on);
	const started = {
		hasUI: false,
		cwd: fixture.root,
		sessionManager: {
			getSessionId: () => session,
			getSessionFile: () => join(fixture.root, `${session}.jsonl`),
			getBranch: () => branch,
			getHeader: () => fixture.header ?? null,
			getEntries: () => [...branch, ...ledgers],
			// The branch read back from its last entry, as pi's walk reads it.
			getLeafId: () => idOf(branch.at(-1)),
			getEntry: (id: string) => branch.find((entry) => idOf(entry) === id),
			getSessionName: () => undefined,
			getCwd: () => fixture.root,
		},
		...ctx,
	};
	// pi asks for resources once every extension's start has finished,
	// which is what says a start is over.
	const begin = async (reason: "startup" | "reload") => {
		await lifecycle.get("session_start")?.({ reason }, started);
		if (fixture.starting) return;
		await lifecycle.get("resources_discover")?.({ reason }, started);
	};
	await begin("startup");
	stops.push(async () => {
		await lifecycle.get("session_shutdown")?.({}, {});
	});
	const fire = (event: string, payload: unknown = {}, at: unknown = {}) =>
		lifecycle.get(event)?.(payload, at);
	// The same session starting again in this runtime, as after it ends.
	const restart = () => begin("startup");
	// The same session reloading: its shutdown, then its start as one.
	const reload = async () => {
		await lifecycle.get("session_shutdown")?.({ reason: "reload" }, {});
		await begin("reload");
	};
	return {
		sent,
		said,
		tools,
		entries,
		fire,
		restart,
		reload,
		emit: pi.events.emit,
		on: pi.events.on,
		emitted,
		/** Say from now on what a change's host answers of who wrote it. */
		whoWrote: (judge: (url: string) => Authored) => {
			authorship = judge;
		},
		commands,
		renderers,
	};
}

/**
 * A model registry holding one classifier that answers `about` so, and
 * a routing question's `to` so when given.
 */
/**
 * Settles once a session just started has read what it missed. Until
 * then it refuses a park, as for any message heard and not yet handed
 * over, so a case that asks what else holds a park waits for this.
 */
export async function caughtUp(
	emit: (channel: string, data: unknown) => void,
): Promise<void> {
	await vi.waitFor(() => {
		const ask = { session, refusals: [] as string[] };
		emit(PARK_ASK, ask);
		expect(ask.refusals).not.toContain(
			"a message it heard is not handed over yet",
		);
	});
}

export function judging(about: unknown, calls: unknown[] = [], to?: unknown) {
	return {
		modelRegistry: {
			getAvailableOfType: async () => [
				{ provider: "typesafe", id: "jev-latest" },
			],
			classify: async (_model: unknown, context: unknown) => {
				calls.push(context);
				if (about instanceof Error) throw about;
				return {
					stopReason: "stop",
					answers: { about, ...(to === undefined ? {} : { to }) },
				};
			},
		},
	};
}

/** A classifier's answer that a message is about another peer's work. */
export const notYours = {
	type: "choice",
	choice: "other",
	probabilities: { other: 0.93, receiver: 0.05, machine: 0.02 },
};

/** A message from another peer, sent the way it sends one. */
export function fromElsewhere(over: Partial<Draft> = {}): Message {
	return folderTransport(join(fixture.paths.mesh, "messages")).send({
		from: "WCJQSG",
		to: [ALL],
		intent: "fyi",
		text: "hold heavy builds until I say done",
		pid: process.pid + 1,
		...over,
	});
}

/**
 * The node's record that the session going by `address` on `link` went
 * at `at`, in ms, as its claims folder keeps it; the folder is made and
 * named in the fixture's paths, for a session started after. With
 * `carry`, its last presence says that of its carry.
 */
export function goneFrom(
	link: string,
	address: string,
	at: number,
	carry?: object,
) {
	wentFrom(link, address, at, carry === undefined ? {} : { carry });
}

/**
 * As {@link goneFrom}, of a session whose last presence said that it
 * ended at `at`: the one going a send by address is refused for.
 */
export function endedFrom(link: string, address: string, at: number) {
	wentFrom(link, address, at, { ended: new Date(at).toISOString() });
}

/** The node's record of a going, with what the last presence `said`. */
function wentFrom(
	link: string,
	address: string,
	at: number,
	said: Record<string, unknown>,
) {
	const claims = join(fixture.root, "claims");
	fixture.paths = { ...fixture.paths, claims };
	mkdirSync(claims, { recursive: true });
	writeFileSync(
		join(claims, `${link}.gone`),
		JSON.stringify({
			s1: {
				at,
				presence: {
					addresses: [address],
					machine: link,
					...said,
				},
			},
		}),
	);
}

/** Send through the tool, and hand back what it answered. */
export async function send(
	tools: Awaited<ReturnType<typeof startSession>>["tools"],
	to: string,
	intent: string,
	text: string,
): Promise<string> {
	const answer = await tools
		.get("mesh_send")
		?.execute("call-1", { to, intent, text });
	return answer?.content[0]?.text ?? "";
}

/**
 * Another peer's presence, as it would have published it. One that has
 * ended names this process with a start time it never had, which is
 * how the machine sees a pid that a new process came to wear.
 */
export function peer(
	session: string,
	addresses: string[],
	groups: string[],
	ended = false,
	stewardedBy?: string,
) {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session,
		addresses,
		groups,
		...(stewardedBy ? { stewardedBy } : {}),
		worksOn: "",
		owns: [],
		busy: false,
		...(ended ? { owner: { pid: process.pid, startedAt: 1 } } : {}),
		at: new Date().toISOString(),
	});
}

/**
 * A peer whose work puts it in these groups, as a presence written
 * today says it: none of them joined to hear. `over` says what else
 * its presence holds, as that it is parked, or its process gone
 * (`gone`, as {@link peer} says an ended one).
 */
export function cellIn(
	session: string,
	address: string,
	groups: string[],
	over: { state?: "parked" | "paused"; gone?: boolean; joined?: string[] } = {},
) {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session,
		addresses: [address],
		groups,
		joined: over.joined ?? [],
		...(over.state ? { state: over.state } : {}),
		worksOn: "",
		owns: [],
		busy: false,
		...(over.gone ? { owner: { pid: process.pid, startedAt: 1 } } : {}),
		at: new Date().toISOString(),
	});
}

/**
 * The fixture's quest, under 5GV2AH, with this worktree's checkout.
 * Neither record names an asker, so the fixture's quest is read as
 * 5GV2AH's work, which leads it; with `led` false no quest leads it,
 * and it is read as the person's, as one that names nobody is.
 */
export function onQuest(led = true) {
	const readme = (id: string, parent: string) =>
		`---\nid: ${id}\nkind: quest\nparent: ${parent}\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n---\n# ${id}\n`;
	for (const [id, parent] of [
		["QEST-20261021-7M6JKG", led ? "QEST-20261021-5GV2AH" : "null"],
		["QEST-20261021-5GV2AH", "null"],
	] as const) {
		mkdirSync(join(fixture.paths.quests, id), { recursive: true });
		writeFileSync(
			join(fixture.paths.quests, id, "README.md"),
			readme(id, parent),
		);
	}
}

/** The fixture's quest under a steward's, whose session is there. */
export function stewarded() {
	onQuest();
	writeFileSync(
		join(fixture.paths.quests, "QEST-20261021-5GV2AH", "README.md"),
		"---\nid: QEST-20261021-5GV2AH\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\nsteward: true\n---\n# QEST-20261021-5GV2AH\n",
	);
	peer("session-s", ["5GV2AH"], []);
}

/** Set or lift a stop through the tool, and hand back what it answered. */
export async function stopping(
	tools: Awaited<ReturnType<typeof startSession>>["tools"],
	params: { peer: string; why?: string; lift?: boolean },
): Promise<string> {
	const answer = await tools.get("mesh_stop")?.execute("call-s", params);
	return answer?.content[0]?.text ?? "";
}

/** Another peer's lease, written to the board as that peer would. */
export function leased(owner: string, over: Partial<Lease>) {
	const now = Date.now();
	createBoard(join(fixture.paths.mesh, "leases")).hold({
		session: owner,
		leases: [
			{
				kind: "change",
				subject: join(fixture.root, "a.ts"),
				since: new Date(now - 60_000).toISOString(),
				until: new Date(now + 600_000).toISOString(),
				...over,
			},
		],
	});
}

/** This peer's leases on the board. */
export function ownBoard(): readonly Lease[] {
	return (
		createBoard(join(fixture.paths.mesh, "leases")).of(session)?.leases ?? []
	);
}

/** What this test's session publishes of itself on the mesh. */
export function ownPresence(): Presence | undefined {
	return createPresences(join(fixture.paths.mesh, "presence")).of(session);
}

/** The newest message this test's session has marked read as `address`. */
export function markedRead(address: string): string | undefined {
	return folderTransport(join(fixture.paths.mesh, "messages")).lastRead([
		address,
	]);
}

/** What the mesh sent other peers, as they would read it. */
export function sentOut(): Message[] {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	return transport
		.ids()
		.map((id) => transport.read(id))
		.filter((one): one is Message => one?.pid === process.pid);
}

/** A branch entry's id, when it carries one. */
function idOf(entry: unknown): string | undefined {
	return isRecord(entry) && typeof entry.id === "string" ? entry.id : undefined;
}

/** This peer, paused by its person. */
export function pausedByItsPerson(): ReturnType<typeof createPresences> {
	const presences = createPresences(join(fixture.paths.mesh, "presence"));
	presences.publish({
		session,
		addresses: [],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		state: "paused",
		at: new Date().toISOString(),
	});
	return presences;
}

/** A message carried in from another realm, written as the node writes one. */
export function crossedIn(over: Record<string, unknown>): string {
	const id = `${Date.now()}-2AF2DH-1-0000cafe`;
	const dir = join(fixture.paths.mesh, "messages");
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, `${id}.json`),
		JSON.stringify({
			v: 1,
			id,
			at: new Date().toISOString(),
			from: "2AF2DH",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "main is 4f1e2d3c",
			pid: 1,
			...over,
		}),
	);
	return id;
}

/**
 * Write a daemon's own verdicts for the waiting `folder`, of nothing
 * yet: with the file there, a daemon judges.
 */
export function daemonJudges(folder: string): void {
	mkdirSync(dirname(verdictsFile(folder)), { recursive: true });
	writeFileSync(verdictsFile(folder), JSON.stringify({ v: 1, items: {} }));
}
