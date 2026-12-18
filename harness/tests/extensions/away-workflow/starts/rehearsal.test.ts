/**
 * A session asks its node as it starts whether it was started as a
 * rehearsal; where it was, its log says so once and before any ask,
 * the session is told once, and what its log says of an ask bears
 * the mark.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { askJudge } from "../../../../extensions/away-workflow/earlier-ask.ts";
import {
	learnsRehearsal,
	learnsStart,
} from "../../../../extensions/away-workflow/rehearsal.ts";
import {
	carriedAsk,
	EARLIER_ASK_ENTRY,
	SETTLE_FIRST_ENTRY,
	sentBackSaid,
} from "../../../../extensions/away-workflow/settle-first.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_TOLD,
	rehearsalHere,
} from "../../../../lib/internal/session/rehearsal.ts";
import { unwokenOf } from "../../../../lib/internal/session/wakers.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

type Handler = (event: unknown, ctx: unknown) => unknown;

/** One entry of a session's log, as its manager lists it. */
interface Entry {
	type: "custom";
	customType: string;
	data: unknown;
}

/**
 * A pi that keeps what was registered and fires it, over a log that
 * holds what is appended; `before` is what the log held already.
 */
function loaded(
	ask: (socket: string) => Promise<boolean | undefined>,
	env: NodeJS.ProcessEnv = ROOM,
	before: readonly Entry[] = [],
) {
	const handlers = new Map<string, Handler>();
	const log: Entry[] = [...before];
	const pi = {
		on: (event: string, handler: Handler) => handlers.set(event, handler),
		appendEntry: (customType: string, data: unknown) =>
			log.push({ type: "custom", customType, data }),
	};
	const ctx = {
		sessionManager: { getEntries: () => log },
	} as unknown as ExtensionContext;
	// The fake implements only what the learner calls.
	learnsRehearsal(pi as unknown as ExtensionAPI, env, ask);
	const fire = (event: string) => handlers.get(event)?.({ type: event }, ctx);
	return { fire, log };
}

const SAID: Entry = {
	type: "custom",
	customType: REHEARSAL_ENTRY,
	data: { rehearsal: true },
};

beforeEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

afterEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

describe("a session learning whether it was started as a rehearsal", () => {
	it("says so in its log as it starts, before any run can ask", async () => {
		const { fire, log } = loaded(async () => true);

		await fire("session_start");

		expect(rehearsalHere(), "learnt before anything else starts").toBe(true);
		expect(log).toEqual([SAID]);
	});

	it("ends its start only once its node has answered", async () => {
		let answer: (said: boolean) => void = () => undefined;
		const { fire } = loaded(
			() =>
				new Promise<boolean>((resolve) => {
					answer = resolve;
				}),
		);
		let started = false;
		const start = Promise.resolve(fire("session_start")).then(() => {
			started = true;
		});
		await Promise.resolve();
		await Promise.resolve();

		expect(started, "the start waits on the node").toBe(false);
		answer(true);
		await start;

		expect(rehearsalHere(), "learnt as the start ends").toBe(true);
	});

	it("tells the session with the run that follows, once", async () => {
		const { fire } = loaded(async () => true);
		await fire("session_start");

		const first = await fire("before_agent_start");
		const second = await fire("before_agent_start");

		expect(first).toEqual({
			message: {
				customType: REHEARSAL_ENTRY,
				content: REHEARSAL_TOLD,
				display: true,
			},
		});
		expect(second, "told once").toBeUndefined();
	});

	it("tells it that nothing it asks reaches a person, and where a real need goes", () => {
		expect(REHEARSAL_TOLD).toContain("nothing it asks reaches one");
		expect(REHEARSAL_TOLD).toContain("the cell that asked for it");
	});

	it("says it once a session, however often the session starts", async () => {
		const { fire, log } = loaded(async () => true, ROOM, [SAID]);

		await fire("session_start");
		const told = await fire("before_agent_start");

		expect(log, "its log said so already").toEqual([SAID]);
		expect(told, "and so was the session told").toBeUndefined();
	});

	it("asks again at a run where its node gave no answer as it started, and says it then", async () => {
		const answers: (boolean | undefined)[] = [undefined, true];
		const { fire, log } = loaded(async () => answers.shift());

		await fire("session_start");
		expect(log, "no word yet: a start like any other").toEqual([]);
		const told = await fire("before_agent_start");

		expect(log).toEqual([SAID]);
		expect(told).toMatchObject({ message: { content: REHEARSAL_TOLD } });
	});

	// A start with no person is that and nothing more: its log and its
	// session hear nothing of a rehearsal.
	it("says and tells nothing where its start has no person", async () => {
		await learnNoPerson(ROOM, async () => true);
		const { fire, log } = loaded(async () => true);

		await fire("session_start");
		const told = await fire("before_agent_start");

		expect(log).toEqual([]);
		expect(told).toBeUndefined();
	});

	it.each([
		["its node says it is none", async () => false, ROOM],
		["its machine names no node to ask", async () => true, {}],
	])("says and tells nothing where %s", async (_why, ask, env) => {
		const { fire, log } = loaded(ask, env);

		await fire("session_start");
		const told = await fire("before_agent_start");

		expect(log).toEqual([]);
		expect(told).toBeUndefined();
	});
});

describe("a start learning both of its node's words", () => {
	/**
	 * A pi that fires every handler of its start in the order each was
	 * registered, as pi does, over a log that holds what is appended.
	 */
	const starting = (
		noPerson: (socket: string) => Promise<boolean | undefined>,
		rehearsal: (socket: string) => Promise<boolean | undefined>,
	) => {
		const handlers: Handler[] = [];
		const log: Entry[] = [];
		const pi = {
			on: (event: string, handler: Handler) => {
				if (event === "session_start") handlers.push(handler);
			},
			appendEntry: (customType: string, data: unknown) =>
				log.push({ type: "custom", customType, data }),
		};
		const ctx = { sessionManager: { getEntries: () => log } };
		// The fake implements only what the learners call.
		learnsStart(pi as unknown as ExtensionAPI, ROOM, noPerson, rehearsal);
		const start = async () => {
			for (const handler of handlers) await handler({}, ctx);
		};
		return { start, log };
	};

	// A node keeps a start's line a moment after its program runs, and
	// each asking gives a start with no line yet a few seconds: asked
	// one after the other, a start with none for good waits them twice.
	it("asks whether it is a rehearsal before it has waited out whether it has no person", async () => {
		const went: string[] = [];
		let answer: (said: boolean) => void = () => undefined;
		const { start, log } = starting(
			() => {
				went.push("no person asked");
				return new Promise<boolean>((resolve) => {
					answer = resolve;
				});
			},
			async () => {
				went.push("rehearsal asked");
				return true;
			},
		);

		const started = start();
		await vi.waitFor(() => expect(went).toContain("no person asked"));

		expect(went, "both asked while the first is waited on").toEqual([
			"rehearsal asked",
			"no person asked",
		]);
		answer(false);
		await started;
		expect(log, "said once both were learnt").toEqual([SAID]);
	});

	// A node that says nothing is asked a few times and no more: one
	// start spends one of them.
	it("asks once a start whether it is a rehearsal, of a node that gives no answer", async () => {
		let asked = 0;
		const { start, log } = starting(
			async () => false,
			async () => {
				asked += 1;
				return undefined;
			},
		);

		await start();

		expect(asked).toBe(1);
		expect(log).toEqual([]);
	});
});

describe("what a session's log says of an ask", () => {
	/** A pi that keeps each entry appended. */
	const logging = () => {
		const entries: [string, unknown][] = [];
		const pi = {
			appendEntry: (type: string, data: unknown) => entries.push([type, data]),
			sendMessage: () => undefined,
		};
		return { entries, pi: pi as unknown as ExtensionAPI };
	};
	const carried = carriedAsk(
		{ asked: "may I merge it?", endedAt: 0, stood: false },
		"told",
	);

	it("bears no mark in a session that is no rehearsal", () => {
		const { entries, pi } = logging();

		sentBackSaid(pi, "may I merge it?");
		askJudge(pi, "note").log(carried);
		askJudge(pi, "note").weigh("weigh it", "may I merge it?");

		expect(entries).toEqual([
			[SETTLE_FIRST_ENTRY, { asked: "may I merge it?" }],
			[EARLIER_ASK_ENTRY, carried],
			[SETTLE_FIRST_ENTRY, { asked: "may I merge it?" }],
		]);
		expect(unwokenOf("Blocked: a login", true)).toEqual({
			line: "Blocked: a login",
			sentBack: true,
		});
	});

	it("bears the mark in a rehearsal: sent back, carried and unwoken", async () => {
		await learnRehearsal(ROOM, async () => true);
		const { entries, pi } = logging();

		sentBackSaid(pi, "may I merge it?");
		askJudge(pi, "note").log(carried);
		askJudge(pi, "note").weigh("weigh it", "may I merge it?");

		expect(entries).toEqual([
			[SETTLE_FIRST_ENTRY, { asked: "may I merge it?", rehearsal: true }],
			[EARLIER_ASK_ENTRY, { ...carried, rehearsal: true }],
			[SETTLE_FIRST_ENTRY, { asked: "may I merge it?", rehearsal: true }],
		]);
		expect(unwokenOf("Blocked: a login", false)).toEqual({
			line: "Blocked: a login",
			sentBack: false,
			rehearsal: true,
		});
	});
});
