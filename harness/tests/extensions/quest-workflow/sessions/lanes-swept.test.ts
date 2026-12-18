/**
 * Which sessions this machine's records name as having begun in a
 * folder under a room's trees, for the sweep's pass over them: by a
 * hypha's README, by a session's own record, and by the end of its
 * id; read whole, or said why not. Which arguments ask the sweeper
 * for that pass alone, and which runs keep apart from the room's
 * folders for keeping their state apart from their account's.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	lanesAsked,
	sessionsNamed,
	stateApart,
} from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { RecordSeen } from "../../../../lib/internal/quest/sessions/last-living.ts";
import type { SessionRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { writeHypha } from "../support/listed-hypha.ts";

const STARTED = "2026-12-05T08:28:22.516Z";
const LISTED = "01a24551-25de-7528-af05-ab00eba482f1";
const RECORDED = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const SEALED = "QEST-20261101-AAAAAA";
const LIVE = "QEST-20261101-BBBBBB";
const FOLDER = "/room/trees/aaaaaa-1205082752-3b885b54";
const NAMED = "/room/trees/aaaaaa-1210011829-92a86aed";

let root: string;

beforeEach(() => {
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "lanes-swept-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
});

/** A session's own record, begun in `cwd`. */
const record = (
	sessionId: string,
	cwd: string,
	over: Partial<SessionRecord> = {},
): RecordSeen => ({
	record: { sessionId, instanceId: "i", cwd, openedAt: STARTED, ...over },
});

/** The reading over the hyphae written under the root and the records `seen`. */
function read(
	folders: readonly string[],
	seen: readonly RecordSeen[] = [],
	unreadAt = Number.NEGATIVE_INFINITY,
) {
	return sessionsNamed(folders, {
		unlisted: () => undefined,
		records: () => ({ seen: [...seen], unreadAt }),
		questsRoot: async () => root,
	});
}

describe("the sessions a machine's records name for a folder under its trees", () => {
	it("names the session a hypha's README lists with the folder, with each hypha that names it and whether it is sealed", async () => {
		const listed = [{ id: LISTED, started: STARTED, cwd: FOLDER }];
		writeHypha(root, SEALED, listed, [], "concluded");
		writeHypha(root, LIVE, [{ id: LISTED, started: STARTED }], []);

		const named = await read([FOLDER]);

		expect(typeof named).toBe("object");
		if (typeof named === "string") return;
		const [session] = named.beganIn.get(FOLDER) ?? [];
		expect(session?.id).toBe(LISTED);
		expect(
			[...(session?.harness.hyphae ?? [])].sort((a, b) =>
				a.id.localeCompare(b.id),
			),
		).toEqual([
			{ id: SEALED, sealed: true },
			{ id: LIVE, sealed: false },
		]);
		expect(named.records.get(SEALED)).toBe(join(root, SEALED));
	});

	it.each([
		["open", {}],
		["parked", { closedAt: STARTED, endReason: "parked" }],
		["closed", { closedAt: STARTED, endReason: "quit" }],
	] as const)(
		"names the session whose own record began in the folder, that record %s",
		async (stands, over) => {
			const named = await read([FOLDER], [record(RECORDED, FOLDER, over)]);

			expect(
				typeof named === "string" ? named : named.beganIn.get(FOLDER),
			).toEqual([{ id: RECORDED, harness: { hyphae: [], record: stands } }]);
		},
	);

	it("names a session whose id ends as the folder's name does, whatever folder its record names", async () => {
		const named = await read([NAMED], [record(RECORDED, "/elsewhere")]);

		expect(
			typeof named === "string" ? named : named.beganIn.get(NAMED)?.[0]?.id,
		).toBe(RECORDED);
	});

	it("names no session for a folder no record names", async () => {
		writeHypha(root, LIVE, [{ id: LISTED, started: STARTED }], []);

		const named = await read([FOLDER], [record(RECORDED, "/elsewhere")]);

		expect(typeof named === "string" ? named : named.beganIn.size).toBe(0);
	});

	it("says why, naming no session, where a session's record wouldn't read", async () => {
		expect(await read([FOLDER], [], 0)).toContain(
			"a session's record on this machine couldn't be read",
		);
	});
});

describe("a run that keeps its state apart from its account's own home", () => {
	const ACCOUNT = "/home/skiff";

	it("is none where neither a home nor a state folder is named apart", () => {
		expect(stateApart({}, ACCOUNT)).toBeUndefined();
		expect(stateApart({ HOME: ACCOUNT }, ACCOUNT)).toBeUndefined();
		expect(
			stateApart({ XDG_STATE_HOME: "/home/skiff/.local/state/" }, ACCOUNT),
		).toBeUndefined();
	});

	it("is a run with a home of its own, which would read every folder as nobody's", () => {
		expect(stateApart({ HOME: "/tmp/a-test" }, ACCOUNT)).toBe(
			"/tmp/a-test/.local/state",
		);
	});

	it("is a run with a state folder of its own, though its home is the account's", () => {
		expect(
			stateApart(
				{ HOME: ACCOUNT, XDG_STATE_HOME: "/tmp/a-test/state" },
				ACCOUNT,
			),
		).toBe("/tmp/a-test/state");
	});
});

describe("the arguments that ask the sweeper for the pass over session folders alone", () => {
	it("ask for the pass, or for it only to list, and otherwise for a sweep", () => {
		expect(lanesAsked(["--session-folders"])).toEqual({ listOnly: false });
		expect(lanesAsked(["--session-folders=list"])).toEqual({ listOnly: true });
		expect(lanesAsked([])).toBeUndefined();
		expect(lanesAsked(["--folders"])).toBeUndefined();
	});
});
