/**
 * What delivery does with a hypha of the person's whose conclude was
 * held, by what a row said of it. One no row was raised for is
 * concluded, though its conclude said why. One it concludes leaves
 * no row of its conclude or its retire behind in any session's kept
 * rows, so no start raises one over a hypha that is closed. One
 * whose row they answered "Keep It Open" is passed over, for as long
 * as that is their newest word on it.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { closeDelivered } from "../../../../extensions/mesh-workflow/peer/delivery-closes.ts";
import { sessionKeyOf } from "../../../../lib/core/session/index.ts";
import {
	keptRowsDir,
	readKeptRows,
	writeKeptRows,
} from "../../../../lib/guardian/kept-rows.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import type { BuiltFrom } from "../../../../lib/mesh/built-from.ts";
import { leftOpen } from "../../../../lib/mesh/looks/delivered.ts";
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
const OTHER = "https://github.com/acme/widgets/pull/70";

aHomeEachCase("delivery-and-row-");

let root: string;
let sockets: string;
let node: Server | undefined;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "delivery-and-row-quests-"));
	sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "dar-"));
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

/**
 * A hypha of the person's whose one change is merged and not yet on
 * kestrel, made in a session whose rows they are shown: the session,
 * the hypha's id, its conclude, which says why, another change it
 * proposed as its host last read it, the keys of the rows its
 * session keeps, and whether the hypha is open. Its log holds the
 * lines they `wrote` after the words its start handed it, and `becomesACells` has its record name a cell
 * as the one that asked for it.
 */
async function theirHypha(wrote: string[] = ["make it so"]) {
	await kestrelIsBehind();
	const lines = ["You are started for calm water.", ...wrote];
	const session = theirSession(root, lines, true);
	const { state, ctx, act } = session;
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const changes = ownChangesBeside(stateDir("looks"));
	keepStanding(changes, id, PULL, {
		state: "merged",
		mergedAt: NOON - MINUTE,
		onTrunk: true,
		base: "main",
		commit: MERGED_AS,
		readAt: NOON,
	});
	const concludes = () =>
		act({ action: "conclude", id, reason: "its merge is all that is left" });
	const proposed = (stood: "open" | "closed") =>
		keepStanding(changes, id, OTHER, { state: stood, readAt: NOON });
	const kept = () => readKeptRows(sessionKeyOf(ctx)).map(({ key }) => key);
	const open = () =>
		/^status: active$/m.test(
			readFileSync(join(state.questDir ?? "", "README.md"), "utf8"),
		);
	const becomesACells = () => {
		const readme = join(state.questDir ?? "", "README.md");
		const record = readFileSync(readme, "utf8").replace(/^asker: .*\n/mu, "");
		writeFileSync(readme, record.replace(/^id: /mu, "asker: K7RNQD\nid: "));
	};
	return {
		...session,
		id,
		changes,
		concludes,
		proposed,
		kept,
		open,
		becomesACells,
	};
}

/**
 * Such a hypha with its conclude held on a row for their word, since
 * another change it proposed was open beside its merge. `settles`
 * has that change closed and the conclude asked again, which is then
 * held by the merge alone: the conclude delivery may give.
 */
async function heldOnARow() {
	const theirs = await theirHypha();
	theirs.proposed("open");
	expect(await theirs.concludes()).toMatchObject({ ok: false });
	expect(theirs.row(), "the held conclude stands on a row").toBeDefined();
	expect(theirs.kept()).toEqual([`seal:conclude:${theirs.id}`]);
	const settles = async () => {
		theirs.proposed("closed");
		expect(await theirs.concludes()).toMatchObject({ ok: false });
	};
	return { ...theirs, settles };
}

describe("a hypha of theirs whose conclude was held by its merge alone", () => {
	it("is concluded by delivery where the conclude said why and no row was raised", async () => {
		const { state, id, concludes, row } = await theirHypha();
		expect(await concludes()).toMatchObject({ ok: false });
		expect(row(), "a row was raised over a merge alone").toBeUndefined();
		processEnds();

		expect(await deliveryComes(state.questsRoot)).toEqual([id]);
	});

	it("is concluded where a row that stood unanswered was lowered by the seal", async () => {
		const { state, id, settles, kept } = await heldOnARow();
		await settles();
		expect(kept(), "the seal left its row standing").toEqual([]);
		processEnds();

		expect(await deliveryComes(state.questsRoot)).toEqual([id]);
	});

	it("leaves no row of it in the kept rows of a session that ended holding one", async () => {
		const { state, id, settles, row } = await heldOnARow();
		const stood = row();
		const gone = (key: string) => ({
			key,
			what: stood?.said ?? "concluding it",
			at: NOON,
			typed: false,
			yes: "Autolyse It",
		});
		writeKeptRows("gone", [
			gone(`seal:conclude:${id}`),
			gone(`seal:retire:${id}`),
		]);
		await settles();
		processEnds();

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([id]);
		expect(readKeptRows("gone"), "a start of it raises a row").toEqual([]);
	});
});

// Delivery's turn has no session to read, so it holds a cell's hypha
// they wrote in only by what a conclude of it was asked and answered.
describe("a cell's hypha whose session they wrote in", () => {
	const theyWroteIn = async () => {
		const made = await theirHypha(["and mind the tide"]);
		made.becomesACells();
		return made;
	};

	it("is concluded by delivery where its conclude was held as theirs by the merge alone", async () => {
		const { state, id, concludes, row } = await theyWroteIn();
		expect(await concludes(), "it went on as a cell's").toMatchObject({
			ok: false,
		});
		expect(row(), "a row was raised over a merge alone").toBeUndefined();
		processEnds();

		expect(await deliveryComes(state.questsRoot)).toEqual([id]);
	});

	it("stays open where its conclude is held on a row with another change open", async () => {
		const { state, concludes, proposed, row, open } = await theyWroteIn();
		proposed("open");
		expect(await concludes(), "it went on as a cell's").toMatchObject({
			ok: false,
		});
		expect(row(), "they were asked nothing").toBeDefined();
		processEnds();

		expect(await deliveryComes(state.questsRoot)).toEqual([]);
		expect(open(), "it was concluded without their word").toBe(true);
	});
});

describe("a hypha of theirs whose held conclude they answered Keep It Open", () => {
	it("is passed over by delivery, and their answer is kept", async () => {
		const { state, id, picks, settles, kept, open } = await heldOnARow();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		await settles();
		processEnds();

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([]);
		expect(open(), "it was concluded against their word").toBe(true);
		expect(kept(), "their answer is kept").toEqual([`seal:conclude:${id}`]);
	});

	it("stays passed over once the file that kept their answer is swept", async () => {
		const { state, picks, settles, open } = await heldOnARow();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		await settles();
		processEnds();
		await deliveryComes(state.questsRoot);
		rmSync(keptRowsDir(), { recursive: true, force: true });

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([]);
		expect(open(), "it was concluded against their word").toBe(true);
	});

	it("stays passed over where its conclude was asked anew after their answer and not answered", async () => {
		const { state, picks, concludes, settles, row, open } = await heldOnARow();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		vi.spyOn(Date, "now").mockReturnValue(Date.now() + 13 * 60 * MINUTE);
		expect(await concludes()).toMatchObject({ ok: false });
		expect(row(), "half a day on, it is asked anew").toBeDefined();
		await settles();
		processEnds();

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([]);
		expect(open(), "it was concluded against their word").toBe(true);
	});

	it("stays passed over where their answer went with its row, as after a line they typed", async () => {
		const { state, picks, settles, open, startsAgain } = await heldOnARow();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		rmSync(keptRowsDir(), { recursive: true, force: true });
		startsAgain();
		await settles();
		processEnds();

		const concluded = await deliveryComes(state.questsRoot);

		expect(concluded).toEqual([]);
		expect(open(), "it was concluded against their word").toBe(true);
	});

	it("is forgotten once the hypha is concluded on their yes", async () => {
		const { id, changes, picks, concludes } = await heldOnARow();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		vi.spyOn(Date, "now").mockReturnValue(Date.now() + 13 * 60 * MINUTE);
		await concludes();
		const left = leftOpen(changes, id);
		expect(picks("Autolyse It"), "the pick was taken").toBe(true);

		expect(await concludes()).toMatchObject({ ok: true });

		expect(left, "their answer was not kept past the asking anew").toBe(true);
		expect(
			leftOpen(changes, id),
			"a word from before its sealing still holds it",
		).toBe(false);
	});
});
