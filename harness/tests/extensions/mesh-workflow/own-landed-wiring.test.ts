/**
 * What starts an ask about a quest's own changes: the clock over the
 * person's looks, at each tick, and a landing of the session's own
 * heard on the bus, at once and out of turn. The same clock is what
 * says a change found merged that nobody said landed.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { onBus } from "../../../extensions/mesh-workflow/peer/bus.ts";
import type { Handing } from "../../../extensions/mesh-workflow/peer/handing.ts";
import { forgetLeftTurns } from "../../../extensions/mesh-workflow/peer/left-quests.ts";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import {
	type Landing,
	onLanded,
	sayLanded,
} from "../../../lib/internal/session/landings.ts";
import { landingKept } from "../../../lib/mesh/landing-history.ts";
import { keepCarried } from "../../../lib/mesh/looks/carried.ts";
import { takeTurnToAsk } from "../../../lib/mesh/looks/github.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import { ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";

const QUEST = "QEST-20261201-ABC123";
const PULL = "https://github.com/acme/widgets/pull/1";

const made: string[] = [];
let dir: string;
let looks: string;
let sessions: string;
beforeEach(() => {
	dir = folder(made, "own-landed-wiring");
	looks = join(dir, "looks");
	sessions = join(dir, "sessions");
	mkdirSync(looks);
	mkdirSync(sessions);
	writeFileSync(join(sessions, "two.json"), JSON.stringify({ quest: QUEST }));
	keepProposed(ownChangesBeside(looks), QUEST, [PULL]);
});
afterEach(() => {
	vi.useRealTimers();
	removeAll(made);
});

/** The session whose mesh this is. */
const peer = {
	session: "two",
	signature: "TWO222",
	landings: [],
	keepsHome: false,
	landed: () => undefined,
} as unknown as Peer;

/** A mesh as far as these two read it, and what it asked GitHub. */
function mesh(state: "OPEN" | "MERGED") {
	const asked: string[] = [];
	const m = {
		pi: {
			events: createEventBus(),
			on: () => undefined,
			sendMessage: () => undefined,
			exec: async (command: string, args: readonly string[]) => {
				if (command !== "gh" || args[1] !== "graphql")
					return { code: 1, stdout: "", stderr: "", killed: false };
				asked.push(args.join(" "));
				return {
					code: 0,
					stdout: JSON.stringify({
						data: {
							p0: {
								defaultBranchRef: { name: "main" },
								pullRequest: {
									state,
									baseRefName: "main",
									headRefName: "someone/a-change",
									mergedAt: "2026-12-08T11:30:00Z",
								},
							},
						},
					}),
					stderr: "",
					killed: false,
				};
			},
		},
		paths: { looks, sessions, quests: join(dir, "quests"), mesh: dir },
		peer,
		transport: { send: () => undefined },
		seen: new Set<string>(),
		presences: { listed: () => [], all: () => [] },
	} as unknown as MeshState;
	return { m, asked };
}

/** How the quest's one change stands, as kept. */
const kept = () => ownChanges(ownChangesBeside(looks), QUEST)[0]?.stands?.state;

describe("the clock over the person's looks", () => {
	it("asks how the quest's own changes stand at each tick", async () => {
		vi.useFakeTimers();
		const { m, asked } = mesh("OPEN");

		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS - 1);

		expect(asked, "not before its tick").toEqual([]);

		await vi.advanceTimersByTimeAsync(1);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await vi.waitFor(() => expect(kept()).toBe("open"));
		expect(asked.length).toBe(1);
	});
});

describe("a change of the quest's found merged that nobody said landed", () => {
	it("is said landed, untold, at the tick after the one that found it", async () => {
		vi.useFakeTimers();
		// A quarter of an hour past the merge GitHub answers with.
		vi.setSystemTime(Date.parse("2026-12-08T11:45:00Z"));
		const { m } = mesh("MERGED");
		const landed: Landing[] = [];
		onLanded(m.pi.events, (one) => landed.push(one));

		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		await vi.waitFor(() => expect(kept()).toBe("merged"));

		expect(landed, "not at the tick that found it").toEqual([]);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await vi.waitFor(() =>
			expect(landed).toMatchObject([
				{ ref: "widgets#1", url: PULL, onto: "main", untold: true },
			]),
		);
	});
});

describe("a change a carry brought into the quest's record, found merged", () => {
	it("is said by nobody here where it merged before it came, and kept as carried", async () => {
		vi.useFakeTimers();
		vi.setSystemTime(Date.parse("2026-12-08T11:45:00Z"));
		const [change] = ownChanges(ownChangesBeside(looks), QUEST);
		if (change === undefined) throw new Error("the quest keeps no change");
		// It came ten minutes after the merge GitHub answers with.
		keepCarried(change.file, Date.parse("2026-12-08T11:40:00Z"));
		const { m } = mesh("MERGED");
		const landed: Landing[] = [];
		onLanded(m.pi.events, (one) => landed.push(one));
		const judged = change.file.replace(/\.json$/, ".told");

		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		await vi.waitFor(() => expect(kept()).toBe("merged"));
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await vi.waitFor(() =>
			expect(JSON.parse(readFileSync(judged, "utf8"))).toMatchObject({
				how: "carried",
			}),
		);
		expect(landed, "nothing is said of it here").toEqual([]);
	});
});

describe("a change of a quest no session is left on, found merged", () => {
	it("is kept as landed by the clock of a session on another quest", async () => {
		vi.useFakeTimers();
		vi.setSystemTime(Date.parse("2026-12-08T11:45:00Z"));
		forgetLeftTurns();
		const left = "QEST-20261101-GONE01";
		const theirs = "https://github.com/acme/widgets/pull/2";
		keepProposed(ownChangesBeside(looks), left, [theirs]);
		const { m } = mesh("MERGED");
		const heard = {
			all: () => [],
			listed: async () => [
				{ session: "two", quest: QUEST, addresses: ["TWO222"] },
			],
		};
		const said: Landing[] = [];
		onLanded(m.pi.events, (one) => said.push(one));

		keepLooksClock({ ...m, presences: heard } as unknown as MeshState, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await vi.waitFor(async () =>
			expect(
				await landingKept(dir, theirs, "widgets#2"),
				"kept in the machine's landings",
			).toBe(true),
		);
		expect(
			said.filter((one) => one.url === theirs),
			"nothing of it on the session's own bus",
		).toEqual([]);
	});
});

describe("a landing heard from the session's own tools", () => {
	it("asks at once, though another session took this turn", async () => {
		const { m, asked } = mesh("MERGED");
		takeTurnToAsk(ownChangesBeside(looks), "one", Date.now());
		onBus(m, {} as Handing);

		sayLanded(m.pi.events, {
			ref: "widgets#1",
			what: "A change of the quest's",
			url: PULL,
		});

		await vi.waitFor(() => expect(kept()).toBe("merged"));
		expect(asked.length).toBe(1);
	});

	it("asks nothing for a landing with no page, such as a plan's item", async () => {
		const { m, asked } = mesh("MERGED");
		onBus(m, {} as Handing);

		sayLanded(m.pi.events, { ref: "PLAN-20261201-ABC123#4", what: "An item" });
		await new Promise((done) => setImmediate(done));

		expect(asked).toEqual([]);
		expect(m.ownAsks, "no ask was begun").toBeUndefined();
	});
});
