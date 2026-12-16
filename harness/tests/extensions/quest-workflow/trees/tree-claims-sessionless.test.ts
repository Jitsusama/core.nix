/**
 * A quest holder naming, for the working layer, the trees whose hyphae
 * have had no living session for a week, over the bus the sweep asks
 * on: such a claim keeps no clean snapshot from the idle rules.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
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
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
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

beforeEach(() => {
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
 * list, this machine holding the records `seen`.
 */
function asked(
	seen: readonly RecordSeen[] = [],
	claims: TreeClaims = { paths: [], untilSpent: [], idleMayTakePinned: [] },
): TreeClaims {
	const events = createEventBus();
	answerTreeClaims({ events } as never, root);
	answerSessionlessClaims({ events } as never, root, {
		records: () => seen,
		now: () => NOW,
	});
	events.emit(WORK_TREE_CLAIMS, claims);
	return claims;
}

describe("the trees a hypha a week with no living session keeps no snapshot by", () => {
	it("are those of one whose every session started over a week ago, with no record here, whatever its status reads", () => {
		hypha(
			BENCHED,
			[
				{ id: "far-1", started: LONG_AGO, status: "active" },
				{ id: "far-2", started: OVER_A_WEEK_AGO },
			],
			["/trees/snapshot-a", "/trees/snapshot-b"],
		);

		const claims = asked();

		expect(claims.idleMayTakePinned).toEqual([
			"/trees/snapshot-a",
			"/trees/snapshot-b",
		]);
		expect(
			claims.untilSpent,
			"and it claims them until spent all the same",
		).toEqual(["/trees/snapshot-a", "/trees/snapshot-b"]);
	});

	it("are none of one with a session that started inside the week", () => {
		hypha(
			WORKED,
			[
				{ id: "far-1", started: LONG_AGO },
				{ id: "far-2", started: INSIDE_THE_WEEK },
			],
			["/trees/snapshot-a"],
		);

		expect(asked().idleMayTakePinned).toEqual([]);
	});

	it("go by this machine's record of a session: its close, not when it started", () => {
		hypha(WORKED, [{ id: "here", started: LONG_AGO }], ["/trees/snapshot-a"]);
		const record = recordOf("here", WORKED);
		const closed = (at: string): RecordSeen[] => [
			{ record: closeRecord(record, "quit", new Date(at)) },
		];

		expect(asked(closed(INSIDE_THE_WEEK)).idleMayTakePinned).toEqual([]);
		expect(asked(closed(OVER_A_WEEK_AGO)).idleMayTakePinned).toEqual([
			"/trees/snapshot-a",
		]);
	});

	it("are none while a session's record stands open and beats, and all once a crash left it open a week", () => {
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

		expect(asked(beating).idleMayTakePinned).toEqual([]);
		expect(asked(stopped).idleMayTakePinned).toEqual(["/trees/snapshot-a"]);
	});

	it("are never a tree a hypha with a living session lists too", () => {
		hypha(
			BENCHED,
			[{ id: "far", started: LONG_AGO }],
			["/trees/shared", "/trees/own"],
		);
		hypha(WORKED, [{ id: "new", started: INSIDE_THE_WEEK }], ["/trees/shared"]);

		expect(asked().idleMayTakePinned).toEqual(["/trees/own"]);
	});

	it("are none of a sealed hypha's, which claims nothing", () => {
		hypha(
			BENCHED,
			[{ id: "far", started: LONG_AGO }],
			["/trees/own"],
			"concluded",
		);

		const claims = asked();

		expect(claims.untilSpent).toEqual([]);
		expect(claims.idleMayTakePinned).toEqual([]);
	});

	it("are none where a hypha was left out of the reading, which may list any of them", () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		mkdirSync(join(root, WORKED));
		writeFileSync(join(root, WORKED, "README.md"), `---\nid: ${WORKED}\n`);

		expect(asked().idleMayTakePinned).toEqual([]);
	});

	it("are said to no asker that offers no list for them", () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);

		const claims = asked([], { paths: [], untilSpent: [] });

		expect(claims.untilSpent).toEqual(["/trees/own"]);
		expect(Object.keys(claims).sort()).toEqual(["paths", "untilSpent"]);
	});

	it("read the records this machine keeps, by each one's file for its heartbeat", () => {
		hypha(
			WORKED,
			[{ id: "here", started: LONG_AGO, status: "active" }],
			["/trees/snapshot-a"],
		);
		mkdirSync(sessionRegistryDir(), { recursive: true });
		const file = join(sessionRegistryDir(), "here.json");
		writeFileSync(file, JSON.stringify(recordOf("here", WORKED)));
		const events = createEventBus();
		answerSessionlessClaims({ events } as never, root);
		const ask = (): string[] | undefined => {
			const claims: TreeClaims = { paths: [], idleMayTakePinned: [] };
			events.emit(WORK_TREE_CLAIMS, claims);
			return claims.idleMayTakePinned;
		};

		try {
			expect(ask(), "its record written a moment ago").toEqual([]);
			const stopped = new Date(Date.now() - WEEK - 60_000);
			utimesSync(file, stopped, stopped);
			expect(ask(), "its record untouched over a week").toEqual([
				"/trees/snapshot-a",
			]);
		} finally {
			rmSync(file, { force: true });
		}
	});

	it("are read from the hyphae on disk for a sweep in a process of its own", () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		hypha(WORKED, [{ id: "new", started: INSIDE_THE_WEEK }], ["/trees/kept"]);

		expect(
			sessionlessHyphaTrees(root, { records: () => [], now: () => NOW }),
		).toEqual(["/trees/own"]);
	});
});

describe("on a host, the trees a sessionless hypha keeps no snapshot by", () => {
	it("are said from each store signed afresh to an asker that waits, and at once only from stores walked", async () => {
		hypha(BENCHED, [{ id: "far", started: LONG_AGO }], ["/trees/own"]);
		const host = installTestHost();

		try {
			expect(
				asked().idleMayTakePinned,
				"a store this host never walked",
			).toEqual([]);
			const waits = asked([], {
				paths: [],
				untilSpent: [],
				idleMayTakePinned: [],
				answering: [],
			});
			await Promise.all(waits.answering ?? []);
			expect(waits.idleMayTakePinned, "an asker that waits").toEqual([
				"/trees/own",
			]);
			discoverQuests(root);
			expect(asked().idleMayTakePinned, "once it is walked").toEqual([
				"/trees/own",
			]);
		} finally {
			host.dispose();
		}
	});
});
