/**
 * A quest holder naming, for the working layer, the trees whose hyphae
 * have had no living session for a week, over the bus the sweep asks
 * on: such a claim keeps no clean snapshot from the idle rules.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { symlink, utimes } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { answerTreeClaims } from "../../../../extensions/quest-workflow/claims.ts";
import {
	answerSessionlessClaims,
	sessionlessHyphaTrees,
} from "../../../../extensions/quest-workflow/sessions/sessionless-claims.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../../lib/core/work/index.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { RecordSeen } from "../../../../lib/internal/quest/sessions/last-living.ts";
import { sessionRegistryDir } from "../../../../lib/internal/quest/sessions/loaded.ts";
import {
	closeRecord,
	openRecord,
} from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { installTestHost } from "../../../support/session-host.ts";

const DAY = 24 * 60 * 60 * 1000;
const NOW = Date.parse("2026-12-16T12:00:00.000Z");

/** The bound, and a moment each side of it. */
const WEEK = SWEEP_NUMBERS.sessionlessHyphaDays * DAY;
const OVER_A_WEEK_AGO = new Date(NOW - WEEK - 60_000).toISOString();
const INSIDE_THE_WEEK = new Date(NOW - WEEK + 60_000).toISOString();
const LONG_AGO = new Date(NOW - 40 * DAY).toISOString();

const BENCHED = "QEST-20261101-AAAAAA";
const WORKED = "QEST-20261101-BBBBBB";

let root: string;

/** Why a holder named no tree, as it said it to the journal. */
let said: string[];

beforeEach(() => {
	said = [];
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "claims-sessionless-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
});

/** A session as a hypha's README lists it. */
interface Listed {
	id: string;
	started: string;
	status?: "active" | "detached";
}

/** Write hypha `id`, begun 1 November, listing `sessions` and `trees`. */
function hypha(
	id: string,
	sessions: readonly Listed[],
	trees: readonly string[],
	status = "active",
): void {
	mkdirSync(join(root, id), { recursive: true });
	const said = sessions
		.map(
			(one) =>
				`  - id: ${one.id}\n    started: ${one.started}\n` +
				`    status: ${one.status ?? "detached"}\n`,
		)
		.join("");
	const listed = trees
		.map(
			(path) =>
				`  - path: ${path}\n    providerId: git-worktree\n` +
				`    repoRoot: ${path}\n    origin: adopted\n`,
		)
		.join("");
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: quest\nstatus: ${status}\npriority: active\n` +
			"rank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n" +
			(said === "" ? "sessions: []\n" : `sessions:\n${said}`) +
			(listed === "" ? "" : `trees:\n${listed}`) +
			"---\n\n# A hypha\n\n## Summary\n\nA hypha with trees.\n",
	);
}

/** Where this machine keeps a realm's own folders, beside the home realm's. */
function realmsDir(): string {
	return join(dirname(dirname(sessionRegistryDir())), "realms");
}

/** A record of session `id` on `quest`, opened long ago. */
function recordOf(id: string, quest: string) {
	return openRecord({
		sessionId: id,
		instanceId: "inst-1",
		cwd: "/work",
		questId: quest,
		now: new Date(LONG_AGO),
	});
}

/**
 * What a holder under the quests root answers an asker that offers the
 * list and waits, this machine holding the records `seen`, the latest
 * of those it couldn't read touched at `unreadAt`.
 */
async function asked(
	seen: readonly RecordSeen[] = [],
	claims: TreeClaims = {
		paths: [],
		untilSpent: [],
		idleMayTakePinned: [],
		answering: [],
	},
	unreadAt = Number.NEGATIVE_INFINITY,
): Promise<TreeClaims> {
	const events = createEventBus();
	answerTreeClaims({ events } as never, root);
	answerSessionlessClaims({ events } as never, root, {
		records: () => ({ seen, unreadAt }),
		now: () => NOW,
		say: (why) => said.push(why),
	});
	events.emit(WORK_TREE_CLAIMS, claims);
	await Promise.all(claims.answering ?? []);
	return claims;
}

/** The trees a holder names, as {@link asked} hears them. */
async function named(
	...given: Parameters<typeof asked>
): Promise<string[] | undefined> {
	return (await asked(...given)).idleMayTakePinned;
}

describe("the trees a hypha a week with no living session keeps no snapshot by", () => {
	it("are those of one whose every session started over a week ago, with no record here, whatever its status reads", async () => {
		hypha(
			BENCHED,
			[
				{ id: "far-1", started: LONG_AGO, status: "active" },
				{ id: "far-2", started: OVER_A_WEEK_AGO },
			],
			["/trees/snapshot-a", "/trees/snapshot-b"],
		);

		const claims = await asked();

		expect(claims.idleMayTakePinned).toEqual([
			"/trees/snapshot-a",
			"/trees/snapshot-b",
		]);
		expect(
			claims.untilSpent,
			"and it claims them until spent all the same",
		).toEqual(["/trees/snapshot-a", "/trees/snapshot-b"]);
		expect(said, "a reading that was whole says nothing").toEqual([]);
	});

	it("are none of one with a session that started inside the week", async () => {
		hypha(
			WORKED,
			[
				{ id: "far-1", started: LONG_AGO },
				{ id: "far-2", started: INSIDE_THE_WEEK },
			],
			["/trees/snapshot-a"],
		);

		expect(await named()).toEqual([]);
	});

	it("go by this machine's record of a session: its close, not when it started", async () => {
		hypha(WORKED, [{ id: "here", started: LONG_AGO }], ["/trees/snapshot-a"]);
		const record = recordOf("here", WORKED);
		const closed = (at: string): RecordSeen[] => [
			{ record: closeRecord(record, "quit", new Date(at)) },
		];

		expect(await named(closed(INSIDE_THE_WEEK))).toEqual([]);
		expect(await named(closed(OVER_A_WEEK_AGO))).toEqual(["/trees/snapshot-a"]);
	});

	it("are none while a session's record stands open and beats, and all once a crash left it open a week", async () => {
		hypha(
			WORKED,
			[{ id: "here", started: LONG_AGO, status: "active" }],
			["/trees/snapshot-a"],
		);
		const record = recordOf("here", WORKED);
		const beating = [
			{ record, heartbeatAt: new Date(NOW - 30_000).toISOString() },
		];
		const stopped = [{ record, heartbeatAt: OVER_A_WEEK_AGO }];

		expect(await named(beating)).toEqual([]);
		expect(await named(stopped)).toEqual(["/trees/snapshot-a"]);
	});

	it("are none where a record that wouldn't read was touched inside the week, since its session may be any hypha's, and the journal says why", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);

		expect(await named([], undefined, Date.parse(INSIDE_THE_WEEK))).toEqual([]);
		expect(
			await named([], undefined, Number.POSITIVE_INFINITY),
			"a registry that couldn't be listed",
		).toEqual([]);
		expect(said).toEqual([
			`a session record that wouldn't read was touched at ${INSIDE_THE_WEEK}, inside the week`,
			"a registry of session records couldn't be listed or looked at",
		]);
		expect(
			await named([], undefined, Date.parse(OVER_A_WEEK_AGO)),
			"one untouched for over a week tells of no session since",
		).toEqual(["/trees/own"]);
		expect(said, "which is no reason to say").toHaveLength(2);
	});

	it("are never a tree a hypha with a living session lists too", async () => {
		hypha(
			BENCHED,
			[{ id: "far", started: LONG_AGO }],
			["/trees/shared", "/trees/own"],
		);
		hypha(WORKED, [{ id: "new", started: INSIDE_THE_WEEK }], ["/trees/shared"]);

		expect(await named()).toEqual(["/trees/own"]);
	});

	it("are none of a sealed hypha's, which claims nothing", async () => {
		hypha(
			BENCHED,
			[{ id: "far", started: LONG_AGO }],
			["/trees/own"],
			"concluded",
		);

		const claims = await asked();

		expect(claims.untilSpent).toEqual([]);
		expect(claims.idleMayTakePinned).toEqual([]);
	});

	it("are none where a hypha was left out of the reading, which may list any of them", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		mkdirSync(join(root, WORKED));
		writeFileSync(join(root, WORKED, "README.md"), `---\nid: ${WORKED}\n`);

		expect(await named()).toEqual([]);
		expect(said).toEqual(["a hypha was left out of the reading of the hyphae"]);
	});

	it("are none where a realm is reached through a link, which no reading of the realms follows", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		mkdirSync(realmsDir(), { recursive: true });
		await symlink(root, join(realmsDir(), "linked"));

		try {
			expect(await named()).toEqual([]);
			expect(said).toEqual([
				`${join(realmsDir(), "linked")} is a link, which no realm's reading follows`,
			]);
		} finally {
			rmSync(realmsDir(), { recursive: true, force: true });
		}
	});

	it("are said to no asker that offers no list for them, or that doesn't wait for the records to be read", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);

		const listless = await asked([], { paths: [], untilSpent: [] });
		const hasty = await asked([], {
			paths: [],
			untilSpent: [],
			idleMayTakePinned: [],
		});

		expect(listless.untilSpent).toEqual(["/trees/own"]);
		expect(Object.keys(listless).sort()).toEqual(["paths", "untilSpent"]);
		expect(hasty.idleMayTakePinned).toEqual([]);
	});

	it("read the records every realm on this machine keeps, by each one's file for its heartbeat", async () => {
		hypha(
			WORKED,
			[{ id: "here", started: LONG_AGO, status: "active" }],
			["/trees/snapshot-a"],
		);
		// The session ran in another realm, whose registry holds its record.
		const registry = join(realmsDir(), "work", "quest-workflow", "sessions");
		mkdirSync(registry, { recursive: true });
		const file = join(registry, "here.json");
		writeFileSync(file, JSON.stringify(recordOf("here", WORKED)));
		const events = createEventBus();
		answerSessionlessClaims({ events } as never, root);
		const ask = async (): Promise<string[] | undefined> => {
			const claims: TreeClaims = {
				paths: [],
				idleMayTakePinned: [],
				answering: [],
			};
			events.emit(WORK_TREE_CLAIMS, claims);
			await Promise.all(claims.answering ?? []);
			return claims.idleMayTakePinned;
		};

		try {
			expect(await ask(), "its record written a moment ago").toEqual([]);
			const stopped = new Date(Date.now() - WEEK - 60_000);
			await utimes(file, stopped, stopped);
			expect(await ask(), "its record untouched over a week").toEqual([
				"/trees/snapshot-a",
			]);
			writeFileSync(join(registry, "torn.json"), '{"sessionId": "to');
			expect(await ask(), "a record torn a moment ago beside it").toEqual([]);
		} finally {
			rmSync(realmsDir(), { recursive: true, force: true });
		}
	});

	it("are read from the hyphae on disk for a sweep in a process of its own", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		hypha(WORKED, [{ id: "new", started: INSIDE_THE_WEEK }], ["/trees/kept"]);

		expect(
			await sessionlessHyphaTrees(root, {
				records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
				now: () => NOW,
			}),
		).toEqual(["/trees/own"]);
	});
});

describe("on a host, the trees a sessionless hypha keeps no snapshot by", () => {
	it("are said from each store signed afresh, a store this host never walked among them", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		const host = installTestHost();

		try {
			expect(await named()).toEqual(["/trees/own"]);
		} finally {
			host.dispose();
		}
	});
});
