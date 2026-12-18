/**
 * A line the person types in a rehearsal's window lifts the word for
 * that session, at once and for good: its log says so once, before
 * the line's own mark, each ask that stands is said again as any
 * session's, and every later start of that log reads the lift there.
 */

import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { learnsStart } from "../../../../extensions/away-workflow/rehearsal.ts";
import {
	START_PROMPT_ENTRY,
	TYPED_ENTRY,
	timeCalls,
} from "../../../../extensions/observability-workflow/timing.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
	REHEARSAL_LIFTED_TOLD,
	REHEARSAL_TOLD,
	rehearsalHere,
	rehearsed,
	unreachedRefusal,
} from "../../../../lib/internal/session/rehearsal.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

type Handler = (event: unknown, ctx: unknown) => unknown;

/** One entry of a session's log, as its manager lists it. */
interface Entry {
	type: "custom";
	customType: string;
	data: unknown;
}

const SAID: Entry = {
	type: "custom",
	customType: REHEARSAL_ENTRY,
	data: { rehearsal: true },
};

const LIFTED: Entry = {
	type: "custom",
	customType: REHEARSAL_LIFTED_ENTRY,
	data: { lifted: true },
};

/** What a session's node says of its start, asked how many times. */
interface Node {
	rehearsal: boolean | undefined;
	asked: number;
}

/**
 * A pi that keeps what was registered and fires it in order, over a
 * log that holds what is appended: what a start learns of itself
 * loaded first, then the log's own mark of each typed line, as pi
 * loads the two. `argv` is what its process was started with, and
 * `before` what the log held already.
 */
function loaded(
	node: Node = { rehearsal: true, asked: 0 },
	argv: readonly string[] = [],
	before: readonly Entry[] = [],
) {
	const handlers = new Map<string, Handler[]>();
	const log: Entry[] = [...before];
	const events = createEventBus();
	const heard: WantEvent[] = [];
	onWants(events, (want) => heard.push(want));
	const pi = {
		events,
		on: (event: string, handler: Handler) => {
			handlers.set(event, [...(handlers.get(event) ?? []), handler]);
		},
		appendEntry: (customType: string, data: unknown) =>
			log.push({ type: "custom", customType, data }),
	};
	// No `ui`: a lift that asked its person anything would throw here.
	const ctx = {
		hasUI: true,
		sessionManager: { getEntries: () => log, getSessionId: () => "live" },
	} as unknown as ExtensionContext;
	// The fake implements only what the two call.
	learnsStart(
		pi as unknown as ExtensionAPI,
		ROOM,
		async () => false,
		async () => {
			node.asked += 1;
			return node.rehearsal;
		},
		argv,
	);
	timeCalls(pi as unknown as ExtensionAPI, argv);
	const fire = async (event: string, more: object = {}) => {
		const answers: unknown[] = [];
		for (const handler of handlers.get(event) ?? []) {
			answers.push(await handler({ type: event, ...more }, ctx));
		}
		return answers.filter((answer) => answer !== undefined);
	};
	/** A line pi read from `source`, idle unless `queued`. */
	const line = (text: string, source = "interactive", queued?: "steer") =>
		fire("input", {
			text,
			source,
			...(queued ? { streamingBehavior: queued } : {}),
		});
	/** The custom types the log holds, in order. */
	const types = () => log.map((entry) => entry.customType);
	/** What the session is told with the run that follows. */
	const told = async () =>
		(await fire("before_agent_start")).flatMap((answer) => {
			const message = (answer as { message?: { content?: string } }).message;
			return message?.content === undefined ? [] : [message.content];
		});
	return { fire, line, log, types, told, heard, events, node };
}

/** A process just started: nothing learnt, no want, no start's prompt read. */
function fresh(): void {
	forgetRehearsal();
	forgetNoPerson();
	forgetWants();
	for (const kept of [
		"agentic-harness.pi/first-prompt",
		"agentic-harness.pi/start-prompts-left",
		"agentic-harness.pi/start-prompts-left-to-lift",
	]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
}

beforeEach(fresh);
afterEach(fresh);

describe("the first line typed in a rehearsal's window", () => {
	it("is said in the log once, before the line's own mark", async () => {
		const room = loaded();
		await room.fire("session_start");
		expect(room.types(), "a rehearsal, as its node said").toEqual([
			REHEARSAL_ENTRY,
		]);

		await room.line("stop, this one is mine");

		expect(room.log.slice(1, 2)).toEqual([LIFTED]);
		expect(room.types()).toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);

		await room.line("and another");

		expect(room.types(), "one entry, however many lines").toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
			TYPED_ENTRY,
		]);
	});

	it("is said of a line typed while a run goes on", async () => {
		const room = loaded();
		await room.fire("session_start");

		await room.line("wait", "interactive", "steer");

		expect(room.types()).toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);
	});

	it("leaves the session no rehearsal from that moment", async () => {
		const room = loaded();
		await room.fire("session_start");
		expect(rehearsalHere(), "a rehearsal as it starts").toBe(true);

		await room.line("mine now");

		expect(rehearsalHere(), "none once the line is read").toBe(false);
	});

	it("ends every refusal a rehearsal is given, and the mark on its log's entries", async () => {
		const room = loaded();
		await room.fire("session_start");
		expect(unreachedRefusal("showing a look"), "refused before").toBeDefined();
		expect(rehearsed({})).toEqual({ rehearsal: true });

		await room.line("mine now");

		expect(unreachedRefusal("showing a look")).toBeUndefined();
		expect(rehearsed({})).toEqual({});
	});

	// His laptop serves an unmarked want as his: the same ask, under the
	// name it had, so it is raised once and rings once.
	it("says each ask that stands again at once, unmarked, and every later one unmarked", async () => {
		const room = loaded();
		await room.fire("session_start");
		sessionWants().bind(room.events);
		sessionWants().raise("question", "Which scope?");
		const [marked] = room.heard;
		expect(marked).toMatchObject({ kind: "question", rehearsal: true });

		await room.line("mine now");

		const { rehearsal: _mark, ...bare } = marked as WantEvent & {
			rehearsal?: true;
		};
		expect(room.heard.slice(1), "the ask it was, with no mark").toEqual([bare]);

		sessionWants().raise("blocked", "Needs a login");

		expect(room.heard[2]).toMatchObject({ kind: "blocked" });
		expect(room.heard[2]).not.toHaveProperty("rehearsal");
	});

	// Whoever's hand it was: a wrong lift only shows a row.
	it("asks no proof of who typed, whatever the line's words", async () => {
		const room = loaded();
		await room.fire("session_start");

		await room.line(automatedText("a program wrote this", "Carry on."));

		expect(room.types()).toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);
		expect(room.node.asked, "its node is asked nothing more").toBe(1);
	});

	it("tells the session once, with the run that follows", async () => {
		const room = loaded();
		await room.fire("session_start");
		expect(await room.told()).toEqual([REHEARSAL_TOLD]);

		await room.line("mine now");

		expect(await room.told()).toEqual([REHEARSAL_LIFTED_TOLD]);
		expect(await room.told(), "once").toEqual([]);
	});

	it("tells a session nothing of a word lifted before it was told of it", async () => {
		const room = loaded();
		await room.fire("session_start");

		await room.line("mine from the first");

		expect(await room.told()).toEqual([]);
	});
});

describe("a line that is not typed in the window", () => {
	it("lifts nothing where it was given as the session started", async () => {
		const room = loaded({ rehearsal: true, asked: 0 }, ["prove the road"]);
		await room.fire("session_start");

		await room.line("prove the road");

		expect(room.types()).toEqual([REHEARSAL_ENTRY, START_PROMPT_ENTRY]);
		expect(rehearsalHere(), "a rehearsal still").toBe(true);

		await room.line("mine now");

		expect(room.types(), "the next line is typed").toEqual([
			REHEARSAL_ENTRY,
			START_PROMPT_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);
	});

	it.each(["extension", "rpc"])(
		"lifts nothing where it came from %s",
		async (source) => {
			const room = loaded();
			await room.fire("session_start");

			await room.line("an answer from away", source);

			expect(room.types()).not.toContain(REHEARSAL_LIFTED_ENTRY);
			expect(rehearsalHere(), "a rehearsal still").toBe(true);
		},
	);

	it("writes nothing in a session that is no rehearsal", async () => {
		const room = loaded({ rehearsal: false, asked: 0 });
		await room.fire("session_start");

		await room.line("hello");

		expect(room.types()).toEqual([TYPED_ENTRY]);
	});
});

describe("a later start of a log that says the lift", () => {
	it.each(["startup", "reload", "resume", "fork"])(
		"is no rehearsal on a %s, whatever its node says",
		async (reason) => {
			const room = loaded(undefined, [], [SAID, LIFTED]);

			await room.fire("session_start", { reason });

			expect(room.node.asked, "its node said it is one").toBe(1);
			expect(rehearsalHere(), "the log's entry wins").toBe(false);
			expect(room.log, "and the log says nothing more").toEqual([SAID, LIFTED]);
			expect(await room.told()).toEqual([]);
		},
	);

	it("stays lifted through a reload in the process that lifted it", async () => {
		const room = loaded();
		await room.fire("session_start", { reason: "startup" });
		await room.line("mine now");

		await room.fire("session_start", { reason: "reload" });

		expect(rehearsalHere(), "lifted still").toBe(false);
		expect(room.types()).toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);
	});

	// The lift is the log's: another log opened in the same process has
	// the node's word until a line is typed in it too.
	it.each(["new", "resume", "fork"])(
		"leaves a log that says none a rehearsal, opened by a %s where another was lifted",
		async (reason) => {
			const first = loaded();
			await first.fire("session_start", { reason: "startup" });
			await first.line("mine now");
			const next = loaded(first.node);

			await next.fire("session_start", { reason });

			expect(rehearsalHere(), "its node's word, no lift").toBe(true);
			expect(next.types()).toEqual([REHEARSAL_ENTRY]);
		},
	);
});

describe("a line typed before the node has said the start is a rehearsal", () => {
	it("lifts the word as the node says it, and the log says only the lift", async () => {
		const room = loaded({ rehearsal: undefined, asked: 0 });
		await room.fire("session_start", { reason: "startup" });
		await room.line("hello");
		expect(room.types(), "no rehearsal known, none lifted").toEqual([
			TYPED_ENTRY,
		]);
		room.node.rehearsal = true;

		const told = await room.told();

		expect(rehearsalHere(), "typed in already").toBe(false);
		expect(room.types()).toEqual([TYPED_ENTRY, REHEARSAL_LIFTED_ENTRY]);
		expect(told, "never told it was one").toEqual([]);
	});

	it("keeps the lift through a reload, though no log says it yet", async () => {
		const room = loaded({ rehearsal: undefined, asked: 0 });
		await room.fire("session_start", { reason: "startup" });
		await room.line("hello");
		room.node.rehearsal = true;

		await room.fire("session_start", { reason: "reload" });

		expect(rehearsalHere(), "lifted before its node spoke").toBe(false);
		expect(room.types()).toEqual([TYPED_ENTRY, REHEARSAL_LIFTED_ENTRY]);
	});
});
