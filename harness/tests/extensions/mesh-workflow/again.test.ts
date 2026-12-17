/**
 * An ask from outside that a session begin again, in the mesh's hands:
 * handed to its seat's follower, answered here where none is there to,
 * and each answer sent to the cell that asked.
 */

import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	hearAgainSaid,
	takeAgain,
	tellBegunAgain,
} from "../../../extensions/mesh-workflow/peer/again.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	BEGIN_AGAIN_ENTRY,
	type BeginAgainAsk,
	beginAgainNote,
	offerBeginAgain,
	processBegan,
	sayBeginAgain,
	withdrawBeginAgain,
} from "../../../lib/internal/reload/begin-again.ts";
import { giveSteer, inboxOf, type Steer } from "../../../lib/mesh/steer.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const FOLDER = "/trees/a-tree";
const OWN = "1OGSE7";
const ASKER = "85PKB2";

/** A message as the test's transport was asked to send it. */
interface Sent {
	to: string[];
	intent: string;
	text: string;
}

/** A session on the mesh, as far as an ask to begin again reaches it. */
function session({ peer = true }: { peer?: boolean } = {}) {
	const sent: Sent[] = [];
	const entries: Record<string, unknown>[] = [];
	const noticed: [string, string][] = [];
	const seen = new Set<string>();
	const ctx = {
		cwd: FOLDER,
		hasUI: true,
		ui: {
			notify: (text: string, level: string) => noticed.push([text, level]),
		},
		sessionManager: { getSessionId: () => SESSION },
	};
	const state = {
		peer: peer
			? { signature: OWN, session: SESSION, addresses: [OWN] }
			: undefined,
		ctx,
		transport: {
			send: (draft: Sent) => {
				sent.push(draft);
				return { id: `m${sent.length}`, ...draft };
			},
		},
		presences: { all: () => [] },
		seen,
		pi: {
			events: createEventBus(),
			appendEntry: (type: string, data: Record<string, unknown>) => {
				if (type === BEGIN_AGAIN_ENTRY) entries.push(data);
			},
		},
	};
	// The peer state is wired whole; these are the parts an ask reaches.
	const m = state as unknown as MeshState;
	const becomePeer = () => {
		state.peer = { signature: OWN, session: SESSION, addresses: [OWN] };
	};
	return { m, ctx, sent, entries, noticed, seen, becomePeer };
}

/** An `again` steer signed by `from`, written `ago` before now. */
const steer = (from: string | undefined, ago = 0): Steer => ({
	text: "",
	act: "again",
	at: new Date(Date.now() - ago).toISOString(),
	...(from === undefined ? {} : { from }),
	file: "f",
});

/** A log entry for `ask` as the process begun at `runs` left it. */
const noted = (
	ask: BeginAgainAsk,
	is: "asked" | "waits" | "leaving",
	runs: number,
	when: number,
) => ({
	type: "custom",
	customType: BEGIN_AGAIN_ENTRY,
	data: beginAgainNote(ask, is, runs, when),
});

afterEach(() => withdrawBeginAgain());

describe("an ask to begin again, taken from a session's inbox", () => {
	it("is handed to its seat's follower, as it was signed and timed", () => {
		const one = session();
		const asks: BeginAgainAsk[] = [];
		offerBeginAgain({ ask: (ask) => asks.push(ask) });
		const asked = steer(ASKER);

		takeAgain(one.m, asked);

		expect(asks).toEqual([{ by: ASKER, at: asked.at }]);
		expect(one.sent, "the follower answers it").toEqual([]);
	});

	it("is the person's where nobody signed it", () => {
		const one = session();
		const asks: BeginAgainAsk[] = [];
		offerBeginAgain({ ask: (ask) => asks.push(ask) });

		takeAgain(one.m, steer(undefined));

		expect(asks.map((ask) => ask.by)).toEqual(["person"]);
	});

	it("is answered as a finding where nothing follows the session, with what begins such a one again", () => {
		const one = session();

		takeAgain(one.m, steer(ASKER));

		expect(one.sent).toEqual([
			expect.objectContaining({ to: [`@${ASKER}`], intent: "finding" }),
		]);
		expect(one.sent[0]?.text).toContain(
			"stays as it was, and the ask is dropped: nothing in it can ask its node to start it again",
		);
		expect(one.sent[0]?.text).toContain(
			"What would satisfy it: the ask reaches a room's seat alone",
		);
		expect(one.entries.map((entry) => entry.is)).toEqual(["stays"]);
		expect(one.seen, "its own message isn't read back to it").toEqual(
			new Set(["m1"]),
		);
	});

	// A parked session reads its inbox as it starts: the start that
	// woke it is the one the ask wanted, and quitting again would only
	// cost its asker another wait.
	it("is answered that the session has begun again since, where its pi started after the ask, and the follower hears nothing", () => {
		const one = session();
		const asks: BeginAgainAsk[] = [];
		offerBeginAgain({ ask: (ask) => asks.push(ask) });
		const before = Date.now() - processBegan() + 60_000;

		takeAgain(one.m, steer(ASKER, before));

		expect(asks).toEqual([]);
		expect(one.sent).toEqual([
			expect.objectContaining({ to: [`@${ASKER}`], intent: "fyi" }),
		]);
		expect(one.sent[0]?.text).toContain(
			`has begun again since, on its own conversation (${SESSION}) in ${FOLDER}: its pi started at`,
		);
		expect(one.entries.map((entry) => entry.is)).toEqual(["began"]);
	});

	it("does nothing in a session with no context yet", () => {
		const one = session();
		(one.m as { ctx?: unknown }).ctx = undefined;

		takeAgain(one.m, steer(ASKER));

		expect(one.sent).toEqual([]);
	});
});

describe("an ask to begin again left in a session's steer inbox", () => {
	let root: string | undefined;
	afterEach(() => {
		if (root !== undefined) rmSync(root, { recursive: true, force: true });
		root = undefined;
	});

	it("reaches its seat's follower as a cell signed it, holds nothing and counts as nobody at the desk", async () => {
		const one = session();
		const acted: string[] = [];
		const lives: (() => void)[] = [];
		// What the steerer reaches beside the parts an ask does.
		Object.assign(one.m, {
			paths: {},
			pausing: {
				act: (act: string) => acted.push(act),
				talked: () => acted.push("talked"),
				ahead: () => undefined,
				paused: false,
			},
			steering: undefined,
			steerRoot: undefined,
		});
		Object.assign(one.m.pi, {
			on: (name: string, handler: () => void) => {
				if (name === "session_start") lives.push(handler);
			},
		});
		const asks: BeginAgainAsk[] = [];
		offerBeginAgain({ ask: (ask) => asks.push(ask) });
		root = mkdtempSync(join(tmpdir(), "steerer-again-"));
		const at = new Date().toISOString();
		giveSteer(root, OWN, { text: "", act: "again", from: ASKER, at });

		createSteerer(one.m).steer(root);
		for (const start of lives) start();
		await one.m.steering?.look();
		one.m.steering?.stop();

		expect(asks).toEqual([{ by: ASKER, at }]);
		expect(acted, "no pause, resume or talk").toEqual([]);
		expect(
			readdirSync(inboxOf(root, OWN)).filter((name) => name.endsWith(".json")),
			"it is taken once",
		).toEqual([]);
	});
});

describe("what a seat's follower answers", () => {
	const ask: BeginAgainAsk = { by: ASKER, at: "2026-12-16T06:00:00.000Z" };

	it("is sent to the cell that asked: an fyi as it waits or leaves, a finding where it refuses", () => {
		const one = session();
		hearAgainSaid(one.m);

		sayBeginAgain(one.m.pi.events, ask, { is: "waits", why: "a run" });
		sayBeginAgain(one.m.pi.events, ask, {
			is: "stays",
			why: "its tree moved",
			mends: "What would satisfy it: its tree where it was",
		});

		expect(one.sent.map(({ to, intent }) => [to, intent])).toEqual([
			[[`@${ASKER}`], "fyi"],
			[[`@${ASKER}`], "finding"],
		]);
		expect(one.sent[0]?.text).toBe(
			`${OWN}, said by the mesh: this session, which you asked at 2026-12-16T06:00:00Z to begin again, begins again by itself, on its own conversation, once nothing would be lost, and stays for now: a run. Nothing more is needed from you: it says so as it goes.`,
		);
		expect(one.entries, "the follower wrote its own log").toEqual([]);
	});

	it("is sent to an asker signed in small letters by its address", () => {
		const one = session();
		hearAgainSaid(one.m);

		sayBeginAgain(
			one.m.pi.events,
			{ ...ask, by: "85pkb2" },
			{ is: "waits", why: "a run" },
		);

		expect(one.sent.map(({ to }) => to)).toEqual([[`@${ASKER}`]]);
	});

	it("is said in its window, and to no cell, where the person asked", () => {
		const one = session();
		hearAgainSaid(one.m);

		sayBeginAgain(
			one.m.pi.events,
			{ ...ask, by: "joel" },
			{ is: "stays", why: "its tree moved" },
		);

		expect(one.sent).toEqual([]);
		expect(one.noticed).toEqual([
			[expect.stringContaining("Asked to begin again: "), "warning"],
		]);
	});

	// A follower a reload made answers what it took up as it is made,
	// which may be before the mesh has made this session a peer.
	it("is kept until the session is a peer, and sent as its start ends", () => {
		const one = session({ peer: false });
		hearAgainSaid(one.m);

		sayBeginAgain(one.m.pi.events, ask, { is: "waits", why: "a run" });
		expect(one.sent, "with no peer to send it").toEqual([]);
		one.becomePeer();
		tellBegunAgain(one.m, one.ctx as never, []);
		tellBegunAgain(one.m, one.ctx as never, []);

		expect(one.sent.map(({ to, intent }) => [to, intent])).toEqual([
			[[`@${ASKER}`], "fyi"],
		]);
	});
});

describe("a start that follows an ask", () => {
	const ask: BeginAgainAsk = { by: ASKER, at: "2026-12-16T06:00:00.000Z" };
	/** The process before this one. */
	const before = processBegan() - 600_000;

	it("tells the asker it is back, with the seconds since the process before left", () => {
		const one = session();
		const left = Date.now() - 7000;

		tellBegunAgain(one.m, one.ctx as never, [
			noted(ask, "asked", before, left - 50),
			noted(ask, "leaving", before, left),
		]);

		expect(one.sent).toEqual([
			expect.objectContaining({ to: [`@${ASKER}`], intent: "fyi" }),
		]);
		expect(one.sent[0]?.text).toBe(
			`${OWN}, said by the mesh: this session, which you asked at 2026-12-16T06:00:00Z to begin again, began again on its own conversation (${SESSION}) in ${FOLDER} and is on the mesh again, 7 s after it left.`,
		);
		expect(one.entries).toEqual([
			expect.objectContaining({ by: ASKER, is: "began", runs: processBegan() }),
		]);
	});

	it("tells an asker whose ask still stood as the process before ended that it has begun again since", () => {
		const one = session();

		tellBegunAgain(one.m, one.ctx as never, [
			noted(ask, "waits", before, Date.now() - 7000),
		]);

		expect(one.sent[0]?.text).toContain("has begun again since");
	});

	it("tells nobody at a reload, whose process took the asks itself", () => {
		const one = session();

		tellBegunAgain(one.m, one.ctx as never, [
			noted(ask, "leaving", processBegan(), Date.now() - 7000),
		]);

		expect(one.sent).toEqual([]);
	});
});
