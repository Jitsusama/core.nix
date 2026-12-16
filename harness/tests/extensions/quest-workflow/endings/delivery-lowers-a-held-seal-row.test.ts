/**
 * A hypha concluded by delivery leaves no row of its conclude or its
 * retire behind: the session that held one for the person's word has
 * ended, so nothing lowers it, and its next start would raise a row
 * over a hypha that is closed.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { closeDelivered } from "../../../../extensions/mesh-workflow/peer/delivery-closes.ts";
import { sessionKeyOf } from "../../../../lib/core/session/index.ts";
import { readKeptRows } from "../../../../lib/guardian/kept-rows.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import type { BuiltFrom } from "../../../../lib/mesh/built-from.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepOfCommit,
	trunkHeldDir,
} from "../../../../lib/mesh/looks/trunk-held.ts";
import { waitingFolder } from "../../../../lib/mesh/waiting.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase, processEnds } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const OLD_BUILD = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const NEW_BUILD = "0123456789abcdef0123456789abcdef01234567";
const MERGED_AS = "fedcba9876543210fedcba9876543210fedcba98";
const WIDGETS = "github.com/acme/widgets";
const PULL = "https://github.com/acme/widgets/pull/51";

aHomeEachCase("delivery-lowers-row-");

let root: string;
let sockets: string;
let node: Server | undefined;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "delivery-lowers-row-quests-"));
	sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "dlr-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
	// No node of the machine's own is asked: each case names the one it has.
	vi.stubEnv("XDG_RUNTIME_DIR", join(sockets, "none"));
});

afterEach(async () => {
	await new Promise<void>((closed) =>
		node ? node.close(() => closed()) : closed(),
	);
	node = undefined;
	rmSync(root, { recursive: true, force: true });
	rmSync(sockets, { recursive: true, force: true });
	vi.restoreAllMocks();
});

/**
 * A node that says the machine kestrel is built from a commit whose
 * build is older than the merge, reached as a worker machine reaches
 * its node: what the seal asks as the session concludes.
 */
async function kestrelIsBehind(): Promise<void> {
	const built = { commit: OLD_BUILD, since: 1 };
	const answer = JSON.stringify({
		Ok: { Machines: [{ name: "kestrel", built_from: built }] },
	});
	const server = createServer((client) => {
		client.on("error", () => client.destroy());
		client.on("data", () => client.end(`${answer}\n`));
	});
	node = server;
	const path = join(sockets, "node.sock");
	await new Promise<void>((listening) => server.listen(path, listening));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", path);
	keepOfCommit(trunkHeldDir(), OLD_BUILD, WIDGETS, NOON - 5 * MINUTE, NOON);
}

/**
 * The machine's turn at hyphae nobody is on, once kestrel is built
 * from a commit that holds the merge and no session is heard: the
 * hyphae it concluded.
 */
function deliveryComes(questsRoot: string): Promise<string[]> {
	keepOfCommit(trunkHeldDir(), NEW_BUILD, WIDGETS, NOON, NOON);
	const built: BuiltFrom[] = [
		{ machine: "kestrel", commit: NEW_BUILD, since: NOON },
	];
	const itself = { sha: MERGED_AS, message: "Merge it" };
	return closeDelivered(
		{
			questsRoot,
			waiting: waitingFolder(),
			trunkHeld: trunkHeldDir(),
			built: async () => built,
			gh: async () => JSON.stringify({ count: 1, cut: false, said: [itself] }),
			tell: () => {},
		},
		ownChangesBeside(stateDir("looks")),
		async () => ({ hyphae: new Set<string>(), sessions: new Set<string>() }),
		Date.now(),
	);
}

describe("a hypha of theirs whose conclude was held on a row for their word", () => {
	it("leaves no row to raise once delivery concludes it after its session ended", async () => {
		await kestrelIsBehind();
		const { state, ctx, act, row, startsAgain } = theirSession(
			root,
			["make it so"],
			true,
		);
		succeeded(await act({ action: "create", title: "Calm Water" }));
		const id = state.questId ?? "";
		keepStanding(ownChangesBeside(stateDir("looks")), id, PULL, {
			state: "merged",
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
			readAt: NOON,
		});
		const held = await act({
			action: "conclude",
			id,
			reason: "what it merged is all that is left",
		});
		const kept = () => readKeptRows(sessionKeyOf(ctx)).map(({ key }) => key);
		expect(held).toMatchObject({ ok: false });
		expect(row(), "the held conclude stands on a row").toBeDefined();
		expect(kept()).toEqual([`seal:conclude:${id}`]);
		processEnds();

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([id]);
		expect(kept(), "its session's file names neither act").toEqual([]);
		expect(startsAgain().row(), "and a start raises nothing").toBeUndefined();
	});
});
