/**
 * What waits on a session, as its mesh state reads it for a carry that
 * would land it parked (peer/leaves-at-rest.ts): a word queued, heard
 * or lying in an inbox, a turn held or put off, a command of its own
 * out, or a sense it holds, any of which lands it awake; and what it
 * can't read, which it takes as waiting.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	restOfPeer,
	steersWait,
	whatWaits,
} from "../../../extensions/mesh-workflow/peer/leaves-at-rest.ts";
import { WARM_TAKE_ASK } from "../../../lib/internal/cache/taken-carry.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import { giveSteer } from "../../../lib/mesh/steer.ts";
import { presence } from "../../support/worker-node.ts";

/** A session nothing waits on. */
const QUIET = {
	queued: false,
	hearing: false,
	held: false,
	steers: false,
	senses: 0,
	out: 0,
};

/** What this process was started with, put back after each test. */
const STARTED_WITH = process.argv;

let root: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "leaves-at-rest-"));
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	delete reloadSlot().turnOwed;
	process.argv = STARTED_WITH;
});

describe("what waits on a session that would land parked", () => {
	it("is nothing for one with no word, no command and no sense", () => {
		expect(whatWaits(QUIET), "why it isn't at rest").toBeUndefined();
	});

	it.each([
		[{ queued: true }, "a message is queued for its next turn"],
		[{ hearing: true }, "a word it heard isn't handed over yet"],
		[{ held: true }, "a turn a word asked of it is held or put off"],
		[{ steers: true }, "a steer waits in its inbox"],
		[{ out: 1 }, "a background command of its own is out"],
		[{ senses: 2 }, "it holds a sense that would wake it by no word"],
	])("is said for %j", (over, why) => {
		expect(whatWaits({ ...QUIET, ...over }), "why it isn't at rest").toBe(why);
	});
});

describe("whether a steer waits in a session's inboxes", () => {
	it("is so where one lies unread under any of its addresses", () => {
		giveSteer(root, "S0REST", { text: "are you there?" });

		expect(steersWait(root, ["ATREST", "S0REST"]), "a steer waits").toBe(true);
	});

	it("is not so for another address's steer, an inbox never made or no root", () => {
		giveSteer(root, "0THERS", { text: "not for it" });

		expect(steersWait(root, ["ATREST"]), "another's steer").toBe(false);
		expect(steersWait(join(root, "none"), ["ATREST"]), "no inbox").toBe(false);
		expect(steersWait(undefined, ["ATREST"]), "no root").toBe(false);
	});

	it("can't be said of an inbox that is there and can't be listed, which may hold one", () => {
		// No file system lists a name this long, whatever lies under it.
		const unlistable = "A".repeat(300);

		expect(
			() => steersWait(root, ["ATREST", unlistable]),
			"an inbox that can't be read is no empty inbox",
		).toThrow(/ENAMETOOLONG/);
	});
});

describe("a session's leaving at rest, read from its mesh state", () => {
	/** A peer's state with nothing waiting, and what was appended and asked. */
	function state(over: Record<string, unknown> = {}) {
		const appended: [string, unknown][] = [];
		const asked: string[] = [];
		const told: string[] = [];
		const peer = {
			session: "s-rest-state",
			addresses: ["ATREST", "S0REST"],
			senses: [] as unknown[],
			tellHeld: () => told.push("held words told"),
		};
		const m = {
			ctx: {
				hasPendingMessages: () => false,
				sessionManager: { getSessionFile: () => join(root, "log.jsonl") },
			},
			peer,
			presences: { of: (session: string) => presence(session) },
			acts: undefined,
			hearing: () => false,
			turnHeld: false,
			steerRoot: root,
			env: {},
			...over,
		};
		const pi = {
			appendEntry: (type: string, data: unknown) => {
				appended.push([type, data]);
			},
			events: { emit: (channel: string) => asked.push(channel) },
		};
		const of = restOfPeer(
			m as unknown as Parameters<typeof restOfPeer>[0],
			pi as unknown as Pick<ExtensionAPI, "appendEntry" | "events">,
			{
				to: "skiff",
				rested: () => true,
				out: () => 0,
				tell: (line) => told.push(line),
			},
		);
		return { of, peer, appended, asked, told };
	}

	it("names the session, where it goes and this machine as its node names it", () => {
		const { of } = state();

		expect(of?.session, "the session").toBe("s-rest-state");
		expect(of?.to, "where it goes").toBe("skiff");
		expect(of?.here, "the machine left").toBe(thisMachine({}));
		expect(of?.rested(), "what its order sees").toBe(true);
	});

	it("says what came of its rest to whoever its carry named", () => {
		const one = state();

		one.of?.tell?.("It lands parked on skiff.");

		expect(one.told, "what was said").toEqual(["It lands parked on skiff."]);
	});

	it("has a log to keep its presence in only once pi has written one", () => {
		const one = state();
		expect(one.of?.logged(), "before its first exchange").toBe(false);

		writeFileSync(join(root, "log.jsonl"), "");

		expect(one.of?.logged(), "once its log is on disk").toBe(true);
		expect(
			state({
				ctx: {
					hasPendingMessages: () => false,
					sessionManager: { getSessionFile: () => undefined },
				},
			}).of?.logged(),
			"a session pi keeps no log of",
		).toBe(false);
	});

	it("reads nothing waiting on a quiet session", () => {
		expect(state().of?.waits(), "why it isn't at rest").toBeUndefined();
	});

	it("reads a message queued, and a context that is gone as one", () => {
		const queued = state({ ctx: { hasPendingMessages: () => true } });
		const gone = state({ ctx: undefined });

		expect(queued.of?.waits(), "a queued message").toBe(
			"a message is queued for its next turn",
		);
		expect(gone.of?.waits(), "no context to ask").toBe(
			"a message is queued for its next turn",
		);
	});

	it("reads a word heard and not handed over, and a hearing never wired as one", () => {
		const hearing = state({ hearing: () => true });
		const unwired = state({ hearing: undefined });

		expect(hearing.of?.waits(), "a word on its way").toBe(
			"a word it heard isn't handed over yet",
		);
		expect(unwired.of?.waits(), "nothing to ask whether it hears").toBe(
			"a word it heard isn't handed over yet",
		);
	});

	it("reads a turn a pause holds, and one put off for a reload that waits", () => {
		expect(state({ turnHeld: true }).of?.waits(), "a turn it owes").toBe(
			"a turn a word asked of it is held or put off",
		);

		const one = state();
		reloadSlot().turnOwed = true;

		expect(one.of?.waits(), "a turn its landing would have started").toBe(
			"a turn a word asked of it is held or put off",
		);
	});

	it("can't say what waits where an inbox of its own can't be listed", () => {
		const one = state();
		one.peer.addresses.push("A".repeat(300));

		expect(
			() => one.of?.waits(),
			"its carry reads a look that throws as not at rest",
		).toThrow(/ENAMETOOLONG/);
	});

	it("reads a steer lying in an inbox of its addresses", () => {
		const one = state();
		giveSteer(root, "ATREST", { text: "a word" });

		expect(one.of?.waits(), "a steer unread").toBe(
			"a steer waits in its inbox",
		);
	});

	it("reads a sense it holds, and a command of its own out", () => {
		const one = state();
		one.peer.senses.push({ id: "pr-1" });
		const appended: [string, unknown][] = [];
		const out = restOfPeer(
			{
				ctx: { hasPendingMessages: () => false },
				peer: one.peer,
				presences: { of: (session: string) => presence(session) },
				acts: undefined,
				hearing: () => false,
				turnHeld: false,
				steerRoot: root,
				env: {},
			} as unknown as Parameters<typeof restOfPeer>[0],
			{
				appendEntry: (type: string, data: unknown) => {
					appended.push([type, data]);
				},
			} as unknown as Pick<ExtensionAPI, "appendEntry" | "events">,
			{ to: "skiff", rested: () => true, out: () => 1 },
		);

		expect(out?.waits(), "a command out is named before a sense").toBe(
			"a background command of its own is out",
		);
		expect(one.of?.waits(), "a sense alone").toBe(
			"it holds a sense that would wake it by no word",
		);
	});

	it("says the presence it last said, its held words told first", () => {
		const one = state();

		expect(one.of?.said()?.session, "whose presence").toBe("s-rest-state");
		expect(one.told, "told before the presence is read").toEqual([
			"held words told",
		]);
	});

	it("appends to its log through pi, and asks its warming on its bus", () => {
		const one = state();

		one.of?.append("kept", { a: 1 });
		const warming = one.of?.warm(() => true);

		expect(one.appended, "what pi was given").toEqual([["kept", { a: 1 }]]);
		expect(one.asked, "the ask on its bus").toEqual([WARM_TAKE_ASK]);
		expect(warming, "nothing answered, so none is held").toBeUndefined();
	});

	it("says the model flags its pi was started with, each once and the last said winning", () => {
		process.argv = [
			"node",
			"pi",
			"--model=a/m-1",
			"--thinking",
			"high",
			"--model",
			"a/m-2",
		];

		expect(
			state().of?.flags,
			"as a start where it lands is given them",
		).toEqual(["--model", "a/m-2", "--thinking", "high"]);
	});

	it("is nothing for a session not on the mesh", () => {
		expect(state({ peer: undefined }).of, "no peer").toBeUndefined();
	});
});
