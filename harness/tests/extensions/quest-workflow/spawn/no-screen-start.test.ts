/**
 * A pi started to run with no screen of pi's: what it asks its realm's
 * background host, which starts it leaves alone, and why one that can't
 * be handed over keeps its screen.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type NoScreenFacts,
	plainPi,
	settleNoScreenStart,
	startWithNoScreen,
	tenderArguments,
} from "../../../../extensions/quest-workflow/starts/no-screen-start.ts";
import {
	type ControlCall,
	OPEN_PATIENCE_MS,
} from "../../../../extensions/quest-workflow/verbs/spawn-host.ts";
import type { ControlRequest } from "../../../../host/service/protocol.ts";
import { startsOwn } from "../../../../lib/internal/automated.ts";
import { SCREEN_VARIABLE } from "../../../../lib/internal/session/screen-variable.ts";

const OPENED = "0a000000-0000-4000-8000-000000000001";
const HELD = "0b000000-0000-4000-8000-000000000002";
const HOST = { key: "work-background", owner: { pid: 1, startedAt: 1 } };

let runtime: string;
let sent: ControlRequest[];
let patience: Array<number | undefined>;
beforeEach(() => {
	// Short, since a host's socket path has to fit a Unix socket's limit.
	runtime = mkdtempSync(join(tmpdir(), "ns-"));
	sent = [];
	patience = [];
});
afterEach(() => {
	rmSync(runtime, { recursive: true, force: true });
	delete process.env[SCREEN_VARIABLE];
});

function identity(sessionId: string, file: string) {
	return {
		sessionId,
		file,
		cwd: "/w",
		state: "busy",
		since: new Date().toISOString(),
	};
}

/** A host holding `held`, a log each, that opens or adopts as OPENED. */
function hostHolding(...held: string[]): ControlCall {
	return async (_socket, request, timeoutMs) => {
		sent.push(request);
		patience.push(timeoutMs);
		const result =
			request.op === "list"
				? { sessions: held.map((file) => identity(HELD, file)), host: HOST }
				: identity(OPENED, "/logs/opened.jsonl");
		return { v: 1, id: request.id, ok: true, result };
	};
}

/** A pi a hold started with no screen, in the work realm, on a terminal. */
function facts(more: Partial<NoScreenFacts> = {}): NoScreenFacts {
	return {
		argv: ["node", "pi"],
		env: {
			[SCREEN_VARIABLE]: "none",
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: runtime,
		},
		cwd: "/w",
		terminal: true,
		irreplaceable: () => undefined,
		call: hostHolding(),
		...more,
	};
}

describe("a start with no screen of pi's", () => {
	it("opens its session in the realm's background host as it was started", async () => {
		const start = await startWithNoScreen(
			facts({
				argv: ["node", "pi", "--model", "anthropic/claude:high"],
				env: {
					...facts().env,
					QUEST_WORKFLOW_FIRST_TEXT: "Mend the harbour.",
					QUEST_WORKFLOW_SPROUT: '{"v":1}',
					QUEST_WORKFLOW_AUTOLOAD_ID: "QEST-20261216-ABCDEF",
					PI_SANDBOX: "agent",
				},
			}),
		);

		expect(start).toEqual({
			handed: true,
			socket: join(runtime, "pi-host/work-background.sock"),
			sessionId: OPENED,
		});
		expect(sent).toEqual([
			{
				v: 1,
				id: expect.any(String),
				op: "open",
				cwd: "/w",
				attended: false,
				quest: "QEST-20261216-ABCDEF",
				model: { provider: "anthropic", id: "claude" },
				thinkingLevel: "high",
				// A start's own, under its header, though the node handed them bare.
				first: startsOwn("Mend the harbour."),
				sprout: '{"v":1}',
				env: { PI_SANDBOX: "agent", [SCREEN_VARIABLE]: "none" },
			},
		]);
		expect(
			startsOwn("Mend the harbour."),
			"never bare, as typed words are",
		).not.toBe("Mend the harbour.");
		expect(patience).toEqual([OPEN_PATIENCE_MS]);
	});

	// A conversation in a host reads no command line, so it can't see
	// that its start named a model, and would be moved off it onto what
	// its kind's role runs on.
	it.each([
		[
			"saying no kind where it names its own model, which it keeps",
			["--model", "anthropic/claude:high"],
			'{"v":1,"words":"tea"}',
			{ provider: "anthropic", id: "claude" },
		],
		[
			// A word that names no provider is told no host, so its open
			// says no model: its kind is all that is left to choose one.
			"as it came where it names a model by its id alone, which no host is told",
			["--model", "fable_5.2:high"],
			'{"v":1,"words":"tea","kind":"find"}',
			undefined,
		],
		[
			"as it came where it names no model, so its kind chooses one",
			[],
			'{"v":1,"words":"tea","kind":"find"}',
			undefined,
		],
	])(
		"hands on the seed of a start that says a kind of work, %s",
		async (_how, named, sprout, model) => {
			await startWithNoScreen(
				facts({
					argv: ["node", "pi", ...named],
					env: {
						...facts().env,
						QUEST_WORKFLOW_SPROUT: '{"v":1,"words":"tea","kind":"find"}',
					},
				}),
			);

			expect(sent[0]).toMatchObject({ op: "open", sprout });
			expect((sent[0] as { model?: unknown }).model).toEqual(model);
		},
	);

	it("tends the conversation its host already holds on its log, and has the host adopt one it doesn't", async () => {
		// As a holder's restart starts it, its model's flags given again.
		const argv = [
			"node",
			"pi",
			"--session",
			"/logs/held.jsonl",
			"--provider",
			"anthropic",
			"--models=a,b",
		];

		const held = await startWithNoScreen(
			facts({ argv, call: hostHolding("/logs/held.jsonl") }),
		);
		const adopted = await startWithNoScreen(facts({ argv }));

		expect(held).toMatchObject({ handed: true, sessionId: HELD });
		expect(adopted).toMatchObject({ handed: true, sessionId: OPENED });
		expect(sent.map((request) => request.op)).toEqual([
			"list",
			"list",
			"adopt",
		]);
		expect(sent[2]).toMatchObject({
			sessionFile: "/logs/held.jsonl",
			attended: false,
			env: { [SCREEN_VARIABLE]: "none" },
		});
	});

	it("leaves alone a pi not asked for it, one with no terminal and one told to print", async () => {
		const starts = await Promise.all([
			startWithNoScreen(facts({ env: { MYCELIUM_REALM: "work" } })),
			startWithNoScreen(facts({ terminal: false })),
			startWithNoScreen(facts({ argv: ["node", "pi", "-p", "say hello"] })),
			startWithNoScreen(facts({ argv: ["node", "pi", "--mode=json"] })),
		]);

		expect(starts).toEqual(starts.map(() => ({ handed: false })));
		expect(sent, "no host is asked anything").toEqual([]);
	});

	it.each([
		[
			"a start on a session it can't name to a host",
			{ argv: ["node", "pi", "--continue"] },
			"it was started with --continue, which its host can't be told",
		],
		[
			"a flag only a start on a log may carry",
			{ argv: ["node", "pi", "--model", "a/b", "--provider=a"] },
			"it was started with --provider, which its host can't be told",
		],
		[
			"words to say first",
			{ argv: ["node", "pi", "--thinking", "high", "Mend the harbour."] },
			"it was started with words to say first, which its host can't be told",
		],
		[
			"a log named by no whole path",
			{ argv: ["node", "pi", "--session", "held.jsonl"] },
			"named by no whole path",
		],
		[
			"a process that can't become its tender",
			{ irreplaceable: () => "this node has no execve" },
			"can't leave a tender in its place (this node has no execve)",
		],
		[
			"a fence's setting its host would never be handed",
			{ env: { ...facts().env, PI_SANDBOX: "agent; rm -rf /" } },
			"its PI_SANDBOX is set to more than a plain word, which its host is never handed",
		],
		[
			"a realm no host is named for",
			{ env: { [SCREEN_VARIABLE]: "none" } },
			"no host can be named for it",
		],
		[
			"no host listening",
			{
				call: (async () => {
					throw Object.assign(new Error("connect ENOENT"), { code: "ENOENT" });
				}) as ControlCall,
			},
			"no work-background host is listening",
		],
		[
			"a host that refuses it",
			{
				call: (async (_socket, request) => ({
					v: 1,
					id: request.id,
					ok: false,
					error: { code: "draining", message: "The host is restarting" },
				})) as ControlCall,
			},
			"the work-background host refused it: draining, The host is restarting",
		],
		[
			"a host whose answer never came",
			{
				call: (async () => {
					throw new Error("Host control request timed out; outcome unknown");
				}) as ControlCall,
			},
			"it may hold a session of this start's all the same",
		],
	])("keeps pi's screen, saying why, for %s", async (_what, more, why) => {
		const start = await startWithNoScreen(facts(more));

		expect(start).toEqual({
			handed: false,
			note: expect.stringContaining("kept pi's screen"),
		});
		expect(start).toMatchObject({ note: expect.stringContaining(why) });
	});

	it("keeps pi's screen for a start its node says has no person, or says nothing of, and asks its host nothing", async () => {
		// Under a host a session is read as one with a person, so what
		// such a start asked there would wait on nobody.
		const env = {
			...facts().env,
			MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock",
		};
		const asked: string[] = [];
		const says = (word: boolean | undefined) => async (socket: string) => {
			asked.push(socket);
			return word;
		};

		const none = await startWithNoScreen(facts({ env, noPerson: says(true) }));
		const silent = await startWithNoScreen(
			facts({ env, noPerson: says(undefined) }),
		);

		expect(none).toEqual({
			handed: false,
			note: expect.stringContaining(
				"its node says it was started with no person, and its host would run it as a session with one",
			),
		});
		expect(silent).toEqual({
			handed: false,
			note: expect.stringContaining(
				"its node gave no answer on whether it was started with no person",
			),
		});
		expect(sent, "no host is asked anything").toEqual([]);
		expect(asked, "the worker socket its machine names").toEqual([
			"/run/mycelium/worker.sock",
			"/run/mycelium/worker.sock",
		]);
	});

	it("hands over a start its node says has a person, and asks no node where no worker socket is named", async () => {
		const env = {
			...facts().env,
			MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock",
		};
		const unasked = async () => {
			throw new Error("no node is asked");
		};

		const starts = await Promise.all([
			startWithNoScreen(facts({ env, noPerson: async () => false })),
			startWithNoScreen(facts({ noPerson: unasked })),
		]);

		expect(starts).toEqual(
			starts.map(() => expect.objectContaining({ handed: true })),
		);
	});

	it("leaves its tender where it was handed over, and says nothing", async () => {
		const left: string[][] = [];

		const note = await settleNoScreenStart(facts(), (socket, sessionId) =>
			left.push([socket, sessionId]),
		);

		expect(note).toBeUndefined();
		expect(left).toEqual([
			[join(runtime, "pi-host/work-background.sock"), OPENED],
		]);
	});

	it("starts its tender told of its machine's node, by the worker socket where one is named", () => {
		const socket = join(runtime, "pi-host/work-background.sock");
		const nodeOf = (said: readonly string[]) => said.slice(4);

		const named = tenderArguments(socket, OPENED, {
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: runtime,
		});
		const unnamed = tenderArguments(socket, OPENED, {
			MYCELIUM_REALM: "not a realm's name",
			XDG_RUNTIME_DIR: runtime,
		});

		expect(named).toEqual([
			"--socket",
			socket,
			"--session",
			OPENED,
			"--node",
			join(runtime, "mycelium/work.sock"),
		]);
		expect(unnamed).toEqual(["--socket", socket, "--session", OPENED]);
		expect(
			nodeOf(
				tenderArguments(socket, OPENED, {
					MYCELIUM_REALM: "work",
					XDG_RUNTIME_DIR: runtime,
					MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock",
				}),
			),
			"a session there reaches its node no other way",
		).toEqual(["--node", "/run/mycelium/worker.sock"]);
	});

	it("hands its tender the pi to become once its session leaves its host for plain pi, and what that pi leaves behind", () => {
		const socket = join(runtime, "pi-host/work-background.sock");
		const plain = plainPi(
			[
				"/bin/node",
				"/package/pi.js",
				"--model",
				"a/model",
				"--session",
				"/logs/a.jsonl",
				"--thinking",
				"high",
			],
			["--max-old-space-size=4096"],
		);

		const said = tenderArguments(
			socket,
			OPENED,
			{ MYCELIUM_REALM: "not a realm's name", XDG_RUNTIME_DIR: runtime },
			plain,
		);

		// Its log is named by the host as the session leaves, never here:
		// a session may have become another since.
		expect(plain).toEqual([
			"--max-old-space-size=4096",
			"/package/pi.js",
			"--model",
			"a/model",
			"--thinking",
			"high",
		]);
		expect(said).toEqual([
			"--socket",
			socket,
			"--session",
			OPENED,
			// What asked for no screen, and what its first start alone was
			// given, which its host was told: said again, a session would
			// hear its first words twice.
			"--without",
			"PI_SCREEN,PI_SESSION_FILE,PI_SESSION_ID,QUEST_WORKFLOW_AUTOLOAD_ID,QUEST_WORKFLOW_FIRST_WORDS,QUEST_WORKFLOW_FIRST_TEXT,QUEST_WORKFLOW_SPROUT,QUEST_WORKFLOW_ORCHESTRATE",
			"--",
			...plain,
		]);
	});

	it("drops the variable from a pi that kept its screen, so nothing it starts asks again", async () => {
		process.env[SCREEN_VARIABLE] = "none";

		const note = await settleNoScreenStart(
			facts({ irreplaceable: () => "this node has no execve" }),
			() => {
				throw new Error("nothing is left");
			},
		);

		expect(note).toContain("kept pi's screen");
		expect(process.env[SCREEN_VARIABLE]).toBeUndefined();
	});
});
