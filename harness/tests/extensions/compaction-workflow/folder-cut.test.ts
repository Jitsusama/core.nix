/**
 * A session's requests keep the shape its first went in: one whose
 * first went with its standing text cut before the folder is cut on
 * every later turn, in a new process and after a compaction as before
 * them, and one whose answers were made under one block is never cut.
 * The provider binds an answer's thinking to the blocks that led it,
 * and drops thinking sent under another shape.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { registerAsItGoes } from "../../../extensions/compaction-workflow/as-it-goes.ts";
import { BORN_CUT_ENTRY } from "../../../lib/compaction/folder-breakpoint.ts";
import { MOST_MARKERS, markersIn } from "../../../lib/compaction/last-end.ts";
import {
	type Entry,
	rollOver,
} from "../../../lib/internal/session/rollover.ts";

const MARK = { type: "ephemeral", ttl: "1h" };
const BEFORE = "Every session's words.";
const FROM_FOLDER = "\n\n<cwd>\n/work/kestrel\n</cwd>\n\nMore.";

type Handler = (event: unknown, ctx: unknown) => unknown;
type Block = { type: string; text: string; cache_control?: unknown };
type Request = { system: Block[]; messages: unknown[] };

/** What a person or a tool said, as one message. */
const said = (text: string) => ({
	role: "user",
	content: [{ type: "text", text }],
});

/** An answer whose thinking the provider bound to what led it. */
const answer = (text: string) => ({
	role: "assistant",
	content: [
		{ type: "thinking", thinking: `how to say ${text}`, signature: "s" },
		{ type: "text", text },
	],
});

/** A request as pi sends it: its tools, standing text and last block marked. */
function request(messages: { role: string; content: unknown[] }[]): Request {
	const last = messages.at(-1);
	const led = messages.slice(0, -1);
	const end = last?.content.map((block, at) =>
		at === last.content.length - 1 && typeof block === "object"
			? { ...block, cache_control: MARK }
			: block,
	);
	return {
		tools: [{ name: "bash" }, { name: "read", cache_control: MARK }],
		system: [{ type: "text", text: BEFORE + FROM_FOLDER, cache_control: MARK }],
		messages: [...led, { ...last, content: end }],
	} as Request;
}

/** Add an entry holding `held` to `log`, led by the one it ended on. */
function logged(
	log: Entry[],
	held: { type: string; [field: string]: unknown },
) {
	log.push({
		...held,
		id: `entry-${log.length}`,
		parentId: log.at(-1)?.id ?? null,
	});
}

/** A log that holds what `messages` said and nothing else. */
function logOf(messages: unknown[]): Entry[] {
	const log: Entry[] = [];
	for (const message of messages) logged(log, { type: "message", message });
	return log;
}

/**
 * A process running the session whose log is `log`: the workflow's
 * changes to a request registered anew, as a start of pi registers
 * them, over the entries the log holds.
 */
function processOn(log: Entry[], session: string) {
	const heard = new Map<string, Handler[]>();
	const pi = {
		on: (name: string, fn: Handler) => {
			heard.set(name, [...(heard.get(name) ?? []), fn]);
		},
		appendEntry: (customType: string, data: unknown) => {
			logged(log, { type: "custom", customType, data });
		},
	} as unknown as ExtensionAPI;
	registerAsItGoes(pi);
	const ctx = {
		sessionManager: {
			getSessionId: () => session,
			getLeafId: () => log.at(-1)?.id,
			getEntry: (id: string) => log.find((entry) => entry.id === id),
		},
		model: { api: "anthropic-messages" },
	};
	const tell = (name: string, event: unknown) => {
		for (const fn of heard.get(name) ?? []) fn(event, ctx);
	};
	/** `payload` as it leaves, each change made to what the one before left. */
	const sent = (payload: Request): Request => {
		let going = payload;
		for (const fn of heard.get("before_provider_request") ?? []) {
			going = (fn({ payload: going }, ctx) as Request | undefined) ?? going;
		}
		tell("after_provider_response", { status: 200 });
		return going;
	};
	return {
		/** A request of the session's own turn, answered well. */
		turn(payload: Request): Request {
			tell("context", {});
			return sent(payload);
		},
		/** A request that is no turn of the session's: a warm, a summary. */
		side: sent,
	};
}

const shapeOf = (sent: Request) => sent.system.map((one) => one.text);
const marksOf = (sent: Request) => sent.system.map((one) => one.cache_control);
const CUT = [BEFORE, FROM_FOLDER];
const WHOLE = [BEFORE + FROM_FOLDER];

const first = () => request([said("begin")]);
const second = () => request([said("begin"), answer("begun"), said("go on")]);
const third = () =>
	request([
		said("begin"),
		answer("begun"),
		said("go on"),
		answer("gone on"),
		said("and on"),
	]);

describe("a session whose first request went cut", () => {
	it("is cut on every later turn, so its first answer's thinking stays bound", () => {
		const running = processOn([], "born-cut");

		const went = [first(), second(), third()].map(running.turn);

		expect(went.map(shapeOf)).toEqual([CUT, CUT, CUT]);
	});

	it("marks the first part on its first request alone, and never passes four markers", () => {
		const running = processOn([], "born-cut-markers");

		const went = [first(), second(), third()].map(running.turn);

		expect(went.map(marksOf)).toEqual([
			[MARK, MARK],
			[undefined, MARK],
			[undefined, MARK],
		]);
		expect(went.map(markersIn)).toEqual([4, 4, 4]);
		expect(Math.max(...went.map(markersIn))).toBeLessThanOrEqual(MOST_MARKERS);
	});

	it("says so once in its own log, which is all that is kept of it", () => {
		const log: Entry[] = [];
		const running = processOn(log, "born-cut-log");

		[first(), second(), third()].map(running.turn);

		expect(log).toEqual([
			expect.objectContaining({ type: "custom", customType: BORN_CUT_ENTRY }),
		]);
	});

	it("says nothing in it that two runs of one conversation would differ in, such as the time", () => {
		const log: Entry[] = [];

		processOn(log, "born-cut-says-no-time").turn(first());

		expect(log.map((entry) => entry.data)).toEqual([undefined]);
	});

	it("is cut in a new process that reads its log: after a restart, a park or a carry to another machine", () => {
		const log: Entry[] = [];
		processOn(log, "born-cut-restarts").turn(first());

		const woken = processOn([...log], "born-cut-restarts-elsewhere");

		expect(shapeOf(woken.turn(second()))).toEqual(CUT);
		expect(shapeOf(woken.turn(third()))).toEqual(CUT);
	});

	it("is cut after a compaction, whose request leads with a summary", () => {
		const log: Entry[] = [];
		const running = processOn(log, "born-cut-compacts");
		running.turn(first());
		logged(log, { type: "compaction", summary: "so far" });

		const after = running.turn(
			request([said("so far"), answer("gone on"), said("and on")]),
		);

		expect(shapeOf(after)).toEqual(CUT);
		expect(markersIn(after)).toBeLessThanOrEqual(MOST_MARKERS);
	});

	it("is cut in the fresh log a compaction rolls it over to", () => {
		const log: Entry[] = [];
		processOn(log, "born-cut-rolls").turn(first());
		const entry = (id: string, more: object): Entry => ({
			type: "message",
			id,
			parentId: null,
			...more,
		});
		const branch = [
			entry("a", {}),
			...log,
			entry("b", {}),
			entry("c", {}),
			entry("d", { type: "compaction", firstKeptEntryId: "c" }),
		];

		const rolled = rollOver(branch, { parentSession: "p", cwd: "/work" });
		const fresh = processOn([...(rolled?.entries ?? [])], "born-cut-rolled");

		expect(rolled?.record.dropped).toBeGreaterThan(0);
		expect(shapeOf(fresh.turn(second()))).toEqual(CUT);
	});

	it("is cut again on a first request sent a second time, and says so no more", () => {
		const log: Entry[] = [];
		const running = processOn(log, "born-cut-again");

		const went = [first(), first()].map(running.turn);

		expect(went.map(shapeOf)).toEqual([CUT, CUT]);
		expect(log).toHaveLength(1);
	});
});

describe("a session whose answers were made under one block", () => {
	it("is never cut, though this harness is laid under it: its thinking binds to the one block", () => {
		const log = logOf([said("begin"), answer("begun"), said("go on")]);
		const laid = processOn(log, "born-whole");

		const went = [second(), third()].map(laid.turn);
		const restarted = processOn(log, "born-whole-restarted").turn(third());

		expect([...went, restarted].map(shapeOf)).toEqual([WHOLE, WHOLE, WHOLE]);
		expect(log.map((entry) => entry.type)).toEqual([
			"message",
			"message",
			"message",
		]);
	});

	it("is one whose first request had no room for the cut's marker, and stays whole", () => {
		const log: Entry[] = [];
		const running = processOn(log, "born-full");
		const full = request([said("a"), said("begin")]);
		const [led] = full.messages as { content: Block[] }[];
		if (led?.content[0]) led.content[0].cache_control = MARK;

		const went = [full, second()].map(running.turn);

		expect(markersIn(full)).toBe(MOST_MARKERS);
		expect(went.map(shapeOf)).toEqual([WHOLE, WHOLE]);
		expect(log).toEqual([]);
	});
});

describe("a request that is no turn of the session's", () => {
	it("goes as it is where it holds an answer, whatever the session's own shape: a warm of another session's request", () => {
		const log: Entry[] = [];
		const running = processOn(log, "warms-others");
		running.turn(first());

		const warmed = running.side(second());

		expect(shapeOf(warmed)).toEqual(WHOLE);
	});

	it("is cut where it holds no answer, and marks no session as cut", () => {
		const log: Entry[] = [];
		const running = processOn(log, "side-first");

		const went = running.side(first());

		expect(shapeOf(went)).toEqual(CUT);
		expect(marksOf(went)).toEqual([MARK, MARK]);
		expect(log).toEqual([]);
	});
});
