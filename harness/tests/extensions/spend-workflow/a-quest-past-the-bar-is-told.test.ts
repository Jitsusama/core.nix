/**
 * A session whose quest has spent past a bar with nothing of it on a
 * machine the person works at hears so once as it next works, and the
 * quest's own web is told once with it.
 *
 * Joel, 16 December: «every time i try we make tiny progress and then
 * burn tokens on not delivering anything». Until then a session read
 * what its quest landed only in the answer to a landing, so a quest
 * that spent and landed nothing was never told what it had spent.
 * Driven through the extension's own wiring: a real ledger, the
 * quest's own record of what it proposed, a run that ends and the
 * run that starts after it.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { tellQuestWeb } from "../../../extensions/mesh-workflow/bar-notes.ts";
import {
	type BarPlaces,
	barRead,
	registerBar,
} from "../../../extensions/spend-workflow/bar.ts";
import {
	type LedgerReader,
	openLedgerReader,
	openTurnStore,
	type TurnRecord,
} from "../../../lib/core/observability/index.ts";
import {
	type PastBar,
	SESSION_PAST_BAR,
} from "../../../lib/internal/session/past-bar.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import { barKeptIn } from "../../../lib/mesh/past-the-bar.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";

const QUEST = "QEST-20261201-ABC123";
const SESSION = "session-one";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const PULL = "https://github.com/acme/widgets/pull/51";

const NO_COST = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };

let dir: string;
let made = 0;
let readers: LedgerReader[] = [];

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "past-the-bar-told-"));
	readers = [];
});

afterEach(async () => {
	await Promise.all(readers.map((reader) => reader.close()));
	rmSync(dir, { recursive: true, force: true });
});

/** One billed turn of a session on the quest, a minute before noon. */
function turn(dollars: number): TurnRecord {
	made += 1;
	return {
		entryId: `entry-${made}`,
		sessionId: SESSION,
		timestamp: new Date(NOON - MINUTE).toISOString(),
		kind: "assistant",
		model: "claude-fable-5-2",
		thinkingLevel: "high",
		quest: QUEST,
		tokens: { input: 1, output: 1, cacheRead: 0, cacheWrite: 0, total: 2 },
		cost: { ...NO_COST, output: dollars, total: dollars },
		cacheWrite1h: 0,
		droppedBefore: null,
		firstKeptEntryId: null,
		digest: `digest-${made}`,
	};
}

/**
 * Where a machine keeps the quest's bar, with a ledger in which the
 * quest spent `dollars` in the hour, and the machine kestrel built
 * from a commit that holds the widgets' trunk as of `made`.
 */
async function places(dollars: number, heldAt = NOON): Promise<BarPlaces> {
	const path = join(mkdtempSync(join(dir, "ledger-")), "ledger.db");
	const store = await openTurnStore(path);
	await store.recordTurns([turn(dollars)]);
	await store.close();
	keepOfCommit(
		join(dir, "trunk-held"),
		COMMIT,
		"github.com/acme/widgets",
		heldAt,
		NOON,
	);
	return {
		bars: join(dir, "bars"),
		ownChanges: join(dir, "looks"),
		questOf: async (session) => (session === SESSION ? QUEST : undefined),
		ledger: async () => {
			const reader = await openLedgerReader(path);
			readers.push(reader);
			return reader;
		},
		reach: (now) => ({
			trunkHeld: join(dir, "trunk-held"),
			built: async () => [{ machine: "kestrel", commit: COMMIT, since: 1 }],
			gh: async () => undefined,
			now,
		}),
		now: () => NOON,
	};
}

/** Keep a change of the quest's as merged onto main at `mergedAt`. */
function merged(mergedAt: number): void {
	keepProposed(join(dir, "looks"), QUEST, [PULL]);
	const change = ownChanges(join(dir, "looks"), QUEST).find(
		(one) => one.url === PULL,
	);
	if (change === undefined) throw new Error("the change is not kept");
	keepStands(change, {
		state: "merged",
		mergedAt,
		onTrunk: true,
		base: "main",
		readAt: NOON,
	});
}

/** A session on the quest with the extension's bar wired into it. */
function session(at: BarPlaces) {
	const branch: object[] = [];
	const pi: FakePi = fakePi();
	const ctx = {
		sessionManager: {
			getSessionId: () => SESSION,
			getEntries: () => branch,
			getBranch: () => branch,
		},
	};
	registerBar(pi, at);
	const fire = async (event: string, payload: object = {}) => {
		let last: unknown;
		for (const handler of pi.recorded.handlers.get(event) ?? []) {
			last = (await handler(payload, ctx)) ?? last;
		}
		return last;
	};
	const told = (): PastBar[] =>
		pi.recorded.emitted
			.filter(([channel]) => channel === SESSION_PAST_BAR)
			.map(([, data]) => data as PastBar);
	return {
		told,
		start: () => fire("session_start"),
		/** A run of one turn, ended; waits until the reading it began is told. */
		async runs(): Promise<void> {
			await fire("agent_start");
			await fire("message_end", { message: { role: "assistant" } });
			await fire("agent_end");
			await vi.waitFor(() => expect(told()).not.toEqual([]));
		},
		/** What the session hears as its next run starts, if anything. */
		async hears(): Promise<string | undefined> {
			const turn = (await fire("before_agent_start", {
				messageType: "user",
				systemPromptOptions: { sections: {} },
			})) as { message?: { content: string } } | undefined;
			return turn?.message?.content;
		},
	};
}

describe("a session whose quest spent past the bar with nothing live", () => {
	it("hears the line once as its next run starts, and its web is told once", async () => {
		const one = session(await places(150));
		await one.start();
		expect(await one.hears()).toBeUndefined();

		await one.runs();

		const line = `${QUEST} has spent $150.00 in seven days, and by this machine's record it merged nothing in them.`;
		expect(one.told()).toEqual([
			{ session: SESSION, quest: QUEST, said: line },
		]);
		expect(await one.hears()).toBe(
			`[Quest spend] Now: ${line} A reading of the ledger and the machine's node that nobody wrote; it asks nothing. This supersedes what was said of the quest's spend earlier.`,
		);
		expect(await one.hears(), "the line was said twice").toBeUndefined();
	});

	it("names what it merged that is not on their machine", async () => {
		merged(NOON - MINUTE);

		const read = await barRead(await places(150, NOON - 5 * MINUTE), SESSION);

		expect(read?.said).toBe(
			`${QUEST} has spent $150.00 in seven days, and by this machine's record nothing it merged in them is on a machine of the person's: 1 change merged and not yet on kestrel (widgets#51).`,
		);
	});
});

describe("a session that is told nothing", () => {
	it("is one whose quest has something on their machine", async () => {
		merged(NOON - MINUTE);
		const at = await places(150);

		expect(await barRead(at, SESSION)).toBeUndefined();
		expect(barKeptIn(at.bars, QUEST)).toBeUndefined();
	});

	it("is one whose quest spent under the first bar", async () => {
		const at = await places(99);

		expect(await barRead(at, SESSION)).toBeUndefined();
		expect(barKeptIn(at.bars, QUEST)).toBeUndefined();
	});

	it("is one on no quest", async () => {
		expect(await barRead(await places(150), "another-session")).toBeUndefined();
	});
});

describe("the quest's web", () => {
	const past: PastBar = { session: SESSION, quest: QUEST, said: "The line." };
	const sent: object[] = [];
	const transport = {
		send: (message: object) => {
			sent.push(message);
			return { ...message, id: "m1", at: NOON } as never;
		},
	};
	const peer = (scopes: string[], session = SESSION) => ({
		signature: "ABC123",
		session,
		scopes,
	});

	beforeEach(() => {
		sent.length = 0;
	});

	it("is told as an fyi to the quest's own group, and nowhere wider", () => {
		tellQuestWeb(peer(["#quest/abc123", "#repo/widgets"]), transport, past);

		expect(sent).toMatchObject([
			{
				from: "ABC123",
				to: ["#quest/abc123"],
				intent: "fyi",
				text: "The line. Read by the mesh from the ledger and the node, not written by ABC123; it asks nothing.",
			},
		]);
	});

	it("is told nothing by a peer on no quest, or of another session's line", () => {
		tellQuestWeb(peer(["#repo/widgets"]), transport, past);
		tellQuestWeb(peer(["#quest/abc123"], "another-session"), transport, past);

		expect(sent).toEqual([]);
	});
});
