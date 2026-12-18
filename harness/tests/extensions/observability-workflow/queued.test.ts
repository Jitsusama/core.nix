/**
 * How each line the person typed into a run left pi's queue: handed
 * to a run, drawn back by them, or dropped by a program, one entry a
 * line and never a word of it.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	LEFT_ENTRY,
	queuedLeaves,
	UNHEARD_ENTRY,
} from "../../../extensions/observability-workflow/queued.ts";
import { lineRef } from "../../../lib/internal/firings/line-ref.ts";
import { stopRunAs } from "../../../lib/internal/session/run-stopper.ts";

type Handler = (event: unknown, ctx: unknown) => Promise<unknown>;
type Mode = "steer" | "followUp";

/** The key the lines are named under here. */
const KEY = Buffer.alloc(32, 7);

/** pi's session, as far as its queue goes: what pi 1.5.2's does with one. */
class Session {
	steering: string[] = [];
	followUp: string[] = [];
	private readonly listeners = new Set<(event: unknown) => void>();

	get pendingMessageCount(): number {
		return this.steering.length + this.followUp.length;
	}

	subscribe(listener: (event: unknown) => void): () => void {
		this.listeners.add(listener);
		return () => this.listeners.delete(listener);
	}

	getSteeringMessages(): readonly string[] {
		return this.steering;
	}

	getFollowUpMessages(): readonly string[] {
		return this.followUp;
	}

	/** pi queues a line, typed or an extension's, and says so. */
	queue(text: string, mode: Mode): void {
		(mode === "steer" ? this.steering : this.followUp).push(text);
		this.say();
	}

	/** pi hands a run the queued line in these words, as its message starts. */
	hand(text: string): void {
		const from = this.steering.includes(text) ? this.steering : this.followUp;
		from.splice(from.indexOf(text), 1);
		this.say();
	}

	/** pi empties both queues, for its window to put the lines in the editor. */
	clearQueue(): { steering: string[]; followUp: string[] } {
		const cleared = { steering: this.steering, followUp: this.followUp };
		this.steering = [];
		this.followUp = [];
		this.say();
		return cleared;
	}

	private say(): void {
		const event = {
			type: "queue_update",
			steering: [...this.steering],
			followUp: [...this.followUp],
		};
		for (const listener of this.listeners) listener(event);
	}
}

/**
 * A load of the harness over `session`: pi's events and appendEntry,
 * every entry appended, and a context as pi's window gives one, whose
 * stop empties the queue.
 */
function load(
	session: Session,
	proto: object = Session.prototype,
	log: readonly { type: string; data: unknown }[] = [],
) {
	const handlers = new Map<string, Handler[]>();
	const entries: { type: string; data: unknown }[] = [];
	const pi = {
		on(event: string, handler: Handler) {
			handlers.set(event, [...(handlers.get(event) ?? []), handler]);
		},
		appendEntry(type: string, data: unknown) {
			entries.push({ type, data });
		},
	};
	const ctx = {
		sessionManager: {
			getSessionId: () => "a",
			getEntries: () =>
				log.map(({ type, data }) => ({
					type: "custom",
					customType: type,
					data,
				})),
		},
		hasPendingMessages: () => session.pendingMessageCount > 0,
		abort: () => {
			session.clearQueue();
		},
	};
	const leaves = queuedLeaves(pi as unknown as ExtensionAPI, {
		proto,
		key: async () => KEY,
	});
	const fire = async (event: string, data: unknown = { type: event }) => {
		for (const handler of handlers.get(event) ?? []) await handler(data, ctx);
	};
	/** The person presses Enter on `text`; pi then queues it, unless told not to. */
	const type = (text: string, mode: Mode, queued: string | false = text) => {
		leaves.typed(text, { at: new Date().toISOString(), queued: mode }, ctx);
		if (queued !== false) session.queue(queued, mode);
	};
	const left = async () => {
		await leaves.settled();
		return entries.filter((entry) => entry.type === LEFT_ENTRY);
	};
	return { ctx, entries, fire, left, type };
}

beforeEach(() => {
	vi.useFakeTimers({ now: new Date("2026-12-18T19:00:00.000Z") });
});

afterEach(() => {
	vi.useRealTimers();
});

describe("a typed line that leaves pi's queue", () => {
	it("is in the log the instant it leaves, before pi saves the message a hand-over starts", async () => {
		const session = new Session();
		const { entries, fire, type } = load(session);
		await fire("session_start");

		type("carry on with the second one", "steer");
		session.hand("carry on with the second one");

		// Nothing awaited: a host and a plain pi then log it at one place.
		expect(entries.map((entry) => entry.type)).toEqual([LEFT_ENTRY]);
	});

	it("is handed: one entry, with its keyed sum, its length and both times, and no word of it", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("carry on with the second one", "steer");
		vi.setSystemTime(new Date("2026-12-18T19:00:12.000Z"));
		session.hand("carry on with the second one");

		const entries = await left();
		expect(entries, "one entry, the line handed").toEqual([
			{
				type: LEFT_ENTRY,
				data: {
					v: 1,
					at: "2026-12-18T19:00:12.000Z",
					typedAt: "2026-12-18T19:00:00.000Z",
					ref: lineRef(KEY, "carry on with the second one"),
					chars: 28,
					queued: "steer",
					how: "handed",
				},
			},
		]);
		expect(JSON.stringify(entries), "no word of the line").not.toContain(
			"carry on",
		);
	});

	it("is drawn back when pi's own call empties the queue, as the person's key makes it", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("not that, the other", "followUp");
		session.clearQueue();

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "not that, the other"),
				chars: 19,
				queued: "followUp",
				how: "drawn-back",
			}),
		]);
	});

	it.each([
		["rollover-workflow", "the session was rolled away from"],
		["carried-away-workflow", "the session was carried to another machine"],
		["mesh-workflow", "a pause, stop or close from outside"],
		["mesh-workflow", "a carry of the session to another machine"],
		["mesh-workflow", "a move to another host cut the run"],
		["mesh-workflow", "a need's cell reached its spend bound"],
		["pineapple-workflow", "the safe word was said"],
	])("is dropped when %s stops the run: %s", async (by, why) => {
		const session = new Session();
		const { ctx, fire, left, type } = load(session);
		await fire("session_start");

		type("while you are there, check the log", "steer");
		stopRunAs(ctx, by, why);

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "while you are there, check the log"),
				how: "dropped",
				by,
				why,
			}),
		]);
	});

	it("is drawn back once a program's stop is over, when the person's key empties the queue next", async () => {
		const session = new Session();
		const { ctx, fire, left, type } = load(session);
		await fire("session_start");

		stopRunAs(ctx, "mesh-workflow", "a pause from outside the window");
		type("and now this", "steer");
		session.clearQueue();

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({ how: "drawn-back" }),
		]);
	});

	it("is dropped when its session ends with it still queued, and not when the harness is only loaded again", async () => {
		const session = new Session();
		const first = load(session);
		await first.fire("session_start");
		first.type("one more thing", "followUp");

		await first.fire("session_shutdown", {
			type: "session_shutdown",
			reason: "reload",
		});
		expect(await first.left(), "a reload leaves it queued").toEqual([]);

		const second = load(session);
		await second.fire("session_start");
		await second.fire("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});

		expect((await second.left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "one more thing"),
				how: "dropped",
				by: "session-end",
				why: "the session ended with the line still queued (quit)",
			}),
		]);
	});

	it("is handed after a reload, by the load that hears it", async () => {
		const session = new Session();
		const first = load(session);
		await first.fire("session_start");
		first.type("after the reload", "steer");
		await first.fire("session_shutdown", {
			type: "session_shutdown",
			reason: "reload",
		});

		const second = load(session);
		await second.fire("session_start");
		session.hand("after the reload");

		expect(await first.left(), "the load that went writes none").toEqual([]);
		expect((await second.left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "after the reload"),
				how: "handed",
			}),
		]);
	});
});

describe("a line dropped at its session's end that the next start finds queued", () => {
	it("is taken up as that line: its hand-over bears the same sum and typed time", async () => {
		const session = new Session();
		const first = load(session);
		await first.fire("session_start");
		first.type("carried over the restart", "steer");
		await first.fire("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});
		const dropped = await first.left();

		// A host that carried the line shows it queued before the start.
		const next = new Session();
		next.steering.push("carried over the restart", "a peer's steer");
		vi.setSystemTime(new Date("2026-12-18T19:02:00.000Z"));
		const second = load(next, Session.prototype, dropped);
		await second.fire("session_start");
		next.hand("carried over the restart");
		next.hand("a peer's steer");

		expect(dropped.map((entry) => entry.data)).toEqual([
			expect.objectContaining({ how: "dropped", by: "session-end" }),
		]);
		expect((await second.left()).map((entry) => entry.data)).toEqual([
			{
				v: 1,
				at: "2026-12-18T19:02:00.000Z",
				typedAt: "2026-12-18T19:00:00.000Z",
				ref: lineRef(KEY, "carried over the restart"),
				chars: 24,
				queued: "steer",
				how: "handed",
			},
		]);
	});

	it("is taken up once: the same words queued again are another's", async () => {
		const session = new Session();
		const first = load(session);
		await first.fire("session_start");
		first.type("carried over the restart", "steer");
		await first.fire("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});
		const handed = { v: 1, ref: lineRef(KEY, "carried over the restart") };
		const log = [...(await first.left()), { type: LEFT_ENTRY, data: handed }];

		const next = new Session();
		const second = load(next, Session.prototype, log);
		await second.fire("session_start");
		next.queue("carried over the restart", "steer");
		next.hand("carried over the restart");

		expect(await second.left()).toEqual([]);
	});
});

describe("two typed lines in pi's queue", () => {
	it("each end in one entry: the first handed, the second drawn back", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("first", "steer");
		type("second, a little longer", "followUp");
		session.hand("first");
		session.clearQueue();

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({ ref: lineRef(KEY, "first"), how: "handed" }),
			expect.objectContaining({
				ref: lineRef(KEY, "second, a little longer"),
				how: "drawn-back",
			}),
		]);
	});

	it("are both drawn back by one emptying, an entry each", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("first", "steer");
		type("second", "steer");
		session.clearQueue();
		session.clearQueue();

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "first"),
				how: "drawn-back",
			}),
			expect.objectContaining({
				ref: lineRef(KEY, "second"),
				how: "drawn-back",
			}),
		]);
	});
});

describe("what writes no entry", () => {
	it("a peer's or a program's queued line, handed, drawn back or dropped", async () => {
		const session = new Session();
		const { ctx, fire, left } = load(session);
		await fire("session_start");

		session.queue("a peer's steer", "steer");
		session.hand("a peer's steer");
		session.queue("a program's follow-up", "followUp");
		session.clearQueue();
		session.queue("another", "steer");
		stopRunAs(ctx, "mesh-workflow", "a pause from outside the window");

		expect(await left()).toEqual([]);
	});

	it("a typed line an extension took before pi queued it", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("yes", "steer", false);
		session.queue("a peer's steer", "steer");
		session.clearQueue();
		await fire("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});

		expect(await left()).toEqual([]);
	});

	it("a line queued before this session, in a process that held another", async () => {
		const before = new Session();
		const earlier = load(before);
		await earlier.fire("session_start");
		earlier.type("left in the old session", "steer");

		const session = new Session();
		const { fire, left } = load(session);
		await fire("session_start");
		session.clearQueue();

		expect(await left()).toEqual([]);
	});
});

describe("a typed line pi queues in other words", () => {
	it("is still one entry, named as it was typed, when pi queued a skill's text for it", async () => {
		const session = new Session();
		const { fire, left, type } = load(session);
		await fire("session_start");

		type("/skill:review the change", "steer", "<skill>…</skill>\n\nthe change");
		session.hand("<skill>…</skill>\n\nthe change");

		expect((await left()).map((entry) => entry.data)).toEqual([
			expect.objectContaining({
				ref: lineRef(KEY, "/skill:review the change"),
				chars: 24,
				how: "handed",
			}),
		]);
	});
});

describe("a session whose queue can't be heard", () => {
	it("says so once in its log, and writes no entry of a line's leaving", async () => {
		const session = new Session();
		const { entries, fire, type } = load(session, class Other {}.prototype);
		await fire("session_start");

		type("unheard", "steer");
		type("unheard too", "steer");
		session.clearQueue();

		expect(entries).toEqual([
			{
				type: UNHEARD_ENTRY,
				data: { v: 1, at: "2026-12-18T19:00:00.000Z" },
			},
		]);
	});
});
