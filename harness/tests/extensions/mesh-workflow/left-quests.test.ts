/**
 * A quest with no session left has its changes read, and the merge of
 * one kept as landed, by whichever session takes the machine's turn:
 * in code alone, a few quests a turn, and only where no session of
 * the quest is heard anywhere.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	forgetLeftTurns,
	type Heard,
	type LeftTurn,
	takeLeftQuests,
	takeLeftQuestsFrom,
} from "../../../extensions/mesh-workflow/peer/left-quests.ts";
import {
	keepQueuedIn,
	queuedFile,
	queuedIn,
} from "../../../lib/internal/session/queued-notes.ts";
import {
	type KeptLanding,
	LANDING_HISTORY_FILE,
} from "../../../lib/mesh/landing-history.ts";
import {
	keepLeftAsked,
	LEFT_TURN_MS,
	leftLine,
} from "../../../lib/mesh/looks/left-quests.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const COMMIT = "fedcba9876543210fedcba9876543210fedcba98";

/** The session whose clock takes the turn, on a quest of its own. */
const TAKER = "01b2c350-3a39-75c3-91f3-664723afde2b";
const TAKERS: Heard = { session: TAKER, quest: "QEST-20261210-TAKER1" };
/** A session that was on a left quest, and ended or still runs as a case says. */
const WAS_ON = "01b2c350-3a39-75c3-91f3-000000000009";

const quest = (n: number) => `QEST-2026110${n}-GONE0${n}`;
const pull = (n: number) => `https://github.com/acme/sprockets/pull/${n}`;

let root: string;
let dir: string;
let history: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "left-quests-turn-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	dir = ownChangesBeside(join(root, "mesh", "looks"));
	history = join(root, "mesh");
	forgetLeftTurns();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** Quest `n`'s one change, put up and not yet read. */
function putUp(n: number): void {
	keepProposed(dir, quest(n), [pull(n)]);
}

/** Quest `n`'s one change, read as merged onto trunk `ago` before noon. */
function onTrunk(n: number, ago = 20 * MINUTE): void {
	putUp(n);
	const [change] = ownChanges(dir, quest(n));
	if (change === undefined) throw new Error("the change is not kept");
	keepStands(change, {
		state: "merged",
		readAt: NOON - MINUTE,
		mergedAt: NOON - ago,
		onTrunk: true,
		base: "main",
		title: `Turn Sprocket ${n}`,
		commit: COMMIT,
		mergeCommit: true,
		mergeRead: true,
	});
}

/** A turn at noon, the quests it asked about, and all it touched of its session. */
function turning(heard: readonly Heard[] = [TAKERS], at = NOON) {
	const asked: string[] = [];
	const touched: string[] = [];
	const turn: LeftTurn = {
		pi: new Proxy(
			{},
			{
				get: (_, name) => {
					touched.push(String(name));
					return undefined;
				},
			},
		) as LeftTurn["pi"],
		dir,
		history,
		session: TAKER,
		heard: async () => heard,
		now: at,
		machine: "skiff",
		asking: async (ask) => {
			asked.push(ask.quest);
		},
		labelOf: (url) => `acme/sprockets#${url.slice(url.lastIndexOf("/") + 1)}`,
	};
	return { turn, asked, touched };
}

/** The landings the machine keeps. */
function landings(): KeptLanding[] {
	try {
		return JSON.parse(readFileSync(join(history, LANDING_HISTORY_FILE), "utf8"))
			.landings;
	} catch {
		return [];
	}
}

/** How the net left quest `n`'s change, as kept beside it. */
function judged(n: number): unknown {
	const [change] = ownChanges(dir, quest(n));
	const file = change?.file.replace(/\.json$/, ".told") ?? "";
	try {
		return JSON.parse(readFileSync(file, "utf8"));
	} catch {
		return undefined;
	}
}

/** The note a session kept of queueing quest 1's change. */
const NOTE = {
	change: {
		provider: "github",
		repo: { key: "github:acme/sprockets" },
		id: "1",
		label: "acme/sprockets#1",
	},
	since: "2026-12-16T11:00:00.000Z",
	person: "Try turning one by hand.",
	noticeKind: "interest",
} as const;

describe("a change of a quest with no session left, found on trunk", () => {
	it("is kept as landed under its quest, with no session's name, saying how it is undone", async () => {
		onTrunk(1);
		const { turn } = turning();

		await takeLeftQuests(turn);

		expect(landings()).toEqual([
			{
				key: `${pull(1)}@${COMMIT}`,
				at: new Date(NOON - 20 * MINUTE).toISOString(),
				ref: "sprockets#1",
				what: "Turn Sprocket 1",
				person: leftLine(COMMIT),
				undo: `git revert -m 1 ${COMMIT}`,
				url: pull(1),
				commit: COMMIT,
				onto: "main",
				session: "",
				quest: quest(1),
				proposedBy: quest(1),
				repo: "acme/sprockets",
				machine: "skiff",
				noSession: true,
			},
		]);
	});

	it("touches nothing of the session whose clock took the turn", async () => {
		onTrunk(1);
		const { turn, touched } = turning();

		await takeLeftQuests(turn);

		expect(landings()).toHaveLength(1);
		expect(touched, "no bus, no message, no command of its own").toEqual([]);
	});

	it("is kept once, however many turns follow", async () => {
		onTrunk(1);
		await takeLeftQuests(turning().turn);

		await takeLeftQuests(turning([TAKERS], NOON + LEFT_TURN_MS).turn);

		expect(landings()).toHaveLength(1);
		expect(judged(1)).toEqual({ v: 1, how: "untold", at: NOON, left: true });
	});

	it("is left until ten minutes have passed since it merged", async () => {
		onTrunk(1, 9 * MINUTE);

		await takeLeftQuests(turning().turn);
		expect(landings(), "nine minutes past the merge").toEqual([]);
		await takeLeftQuests(turning([TAKERS], NOON + LEFT_TURN_MS).turn);

		expect(landings().map((one) => one.ref)).toEqual(["sprockets#1"]);
	});

	it("says the line a session that ended kept of it, and lets its note go", async () => {
		onTrunk(1);
		keepQueuedIn(queuedFile(WAS_ON), [NOTE]);

		await takeLeftQuests(turning().turn);

		const [landing] = landings();
		expect(landing?.person).toBe("Try turning one by hand.");
		expect(landing?.noticeKind).toBe("interest");
		expect(landing?.noSession, "kept with no session left").toBe(true);
		expect(queuedIn(queuedFile(WAS_ON))).toEqual([]);
	});

	it("is left to a session of another quest that still keeps a note of it", async () => {
		onTrunk(1);
		keepQueuedIn(queuedFile(WAS_ON), [NOTE]);
		const gate: Heard = { session: WAS_ON, quest: "QEST-20261210-GATE01" };

		await takeLeftQuests(turning([TAKERS, gate]).turn);

		expect(landings()).toEqual([]);
		expect(judged(1), "not judged, so a later turn reads it").toBeUndefined();
	});

	it("is not said past its day, and is kept as found old by this read", async () => {
		onTrunk(1, 25 * HOUR);

		await takeLeftQuests(turning().turn);

		expect(landings()).toEqual([]);
		expect(judged(1)).toEqual({ v: 1, how: "old", at: NOON, left: true });
	});
});

describe("which quests the machine's turn takes", () => {
	it("passes over a quest a session is heard on, on this machine or another", async () => {
		onTrunk(1);
		const far: Heard = { session: WAS_ON, quest: quest(1) };
		const { turn, asked } = turning([TAKERS, far]);

		await takeLeftQuests(turn);

		expect(asked).toEqual([]);
		expect(landings()).toEqual([]);
	});

	it("takes a quest whose only session is parked, or has ended", async () => {
		onTrunk(1);
		onTrunk(2);
		const parked: Heard = { session: WAS_ON, quest: quest(1), state: "parked" };
		const ended: Heard = {
			session: "01b2c350-3a39-75c3-91f3-00000000000a",
			quest: quest(2),
			ended: "2026-12-16T09:00:00.000Z",
		};

		await takeLeftQuests(turning([TAKERS, parked, ended]).turn);

		expect(
			landings()
				.map((one) => one.quest)
				.sort(),
		).toEqual([quest(1), quest(2)]);
	});

	it("takes nothing where the listing doesn't hold the session that asks", async () => {
		onTrunk(1);
		const { turn, asked } = turning([]);

		await takeLeftQuests(turn);

		expect(asked).toEqual([]);
		expect(landings()).toEqual([]);
	});

	it("asks the hosts of five a turn, the one asked longest ago first", async () => {
		for (const n of [1, 2, 3, 4, 5, 6, 7]) putUp(n);
		keepLeftAsked(dir, quest(1), NOON - MINUTE);
		keepLeftAsked(dir, quest(2), NOON - 2 * MINUTE);
		const first = turning();
		const second = turning([TAKERS], NOON + LEFT_TURN_MS);

		await takeLeftQuests(first.turn);
		await takeLeftQuests(second.turn);

		expect(first.asked).toEqual([3, 4, 5, 6, 7].map(quest));
		expect(second.asked).toEqual([2, 1, 3, 4, 5].map(quest));
	});

	it("judges every left quest each turn, though it asks only five", async () => {
		for (const n of [1, 2, 3, 4, 5, 6, 7]) onTrunk(n);

		await takeLeftQuests(turning().turn);

		expect(landings()).toHaveLength(7);
	});

	it("takes one turn a machine in ten minutes, whichever session looks", async () => {
		putUp(1);
		const first = turning();
		const soon = turning([TAKERS], NOON + LEFT_TURN_MS - 1);

		await takeLeftQuests(first.turn);
		await takeLeftQuests(soon.turn);

		expect(first.asked).toEqual([quest(1)]);
		expect(soon.asked, "a second session, inside the ten minutes").toEqual([]);
	});
});

describe("a session's looks clock", () => {
	const mesh = () => ({
		pi: {},
		paths: { looks: join(root, "mesh", "looks"), mesh: history },
		presences: { listed: async () => [TAKERS] },
	});
	type Mesh = Parameters<typeof takeLeftQuestsFrom>[0];

	it("takes the turn with this machine's record, landings and listing", async () => {
		const turns: LeftTurn[] = [];

		takeLeftQuestsFrom(
			mesh() as unknown as Mesh,
			TAKER,
			async (turn) => {
				turns.push(turn);
			},
			NOON,
		);

		expect(
			turns.map(({ dir, history, session, now }) => [
				dir,
				history,
				session,
				now,
			]),
		).toEqual([[dir, history, TAKER, NOON]]);
		expect(await turns[0]?.heard()).toEqual([TAKERS]);
	});

	it("looks once a minute for all the sessions of one host", async () => {
		let looked = 0;
		const look = (at: number) =>
			takeLeftQuestsFrom(
				mesh() as unknown as Mesh,
				TAKER,
				async () => {
					looked++;
				},
				at,
			);

		look(NOON);
		await Promise.resolve();
		look(NOON + 1_000);
		await Promise.resolve();
		expect(looked, "a second session of the host, a second later").toBe(1);
		look(NOON + MINUTE);

		expect(looked, "a minute on").toBe(2);
	});

	it("does nothing on a machine that keeps no looks", () => {
		let looked = 0;

		takeLeftQuestsFrom(
			{ ...mesh(), paths: {} } as unknown as Mesh,
			TAKER,
			async () => {
				looked++;
			},
			NOON,
		);

		expect(looked).toBe(0);
	});
});
