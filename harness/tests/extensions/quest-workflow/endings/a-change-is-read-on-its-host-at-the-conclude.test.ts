/**
 * A conclude is held on a change the quest proposed only where that
 * change's host, asked as the quest concludes, says it is open or
 * gives no answer.
 *
 * On 16 December a session's third change merged at 10:39:13Z. Two
 * minutes on, having read all three merged itself, it concluded its
 * quest and was held for the person's word: «it has 1 change it
 * proposed that may be open». A row asking them to close it or keep
 * it open stood on their list an hour. The count was what the
 * session's clock had last kept of each change, read before the
 * merge: one session a quest asks at most every five minutes, and a
 * change a queue merges says no landing that would ask sooner. A row
 * for their word is the dearest thing a session lays, so the seal
 * asks each such change's host at the conclude, and names what it
 * holds on.
 */

import { chmodSync, mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	keepProposed,
	ownChangesBeside,
	ownerFolder,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { ownChanges } from "../../../../lib/mesh/looks/own-landed.ts";
import {
	keepOfCommit,
	trunkHeldDir,
} from "../../../../lib/mesh/looks/trunk-held.ts";
import {
	PULLS_MERGED_AT,
	type PullState,
	pullsHost,
} from "../../../lib/mesh/support/pulls-host.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { type Asked, theirSession } from "../support/their-session.ts";

const MINUTE = 60_000;
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";

/** Why a session asks for their word. */
const WHY = "its change waits on another's review";

/**
 * A row's line that opens with `words`: the reason follows them, and
 * the line is cut to its width.
 */
const opening = (words: string) =>
	expect.stringMatching(
		new RegExp(`^${words.replace(/[()]/gu, "\\$&")}[;…]`, "u"),
	);

/** A pull request's page in a made-up repository. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

aHomeEachCase("quest-read-afresh-");

let root: string;
let sockets: string;
let node: Server | undefined;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-read-afresh-quests-"));
	sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "raf-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
	// No node of the machine's own is asked: a case names the one it has.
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
 * build holds the widgets' trunk as of `made`.
 */
async function kestrelHolds(made: number): Promise<void> {
	const answer = JSON.stringify({
		Ok: {
			Machines: [{ name: "kestrel", built_from: { commit: COMMIT, since: 1 } }],
		},
	});
	const server = createServer((client) => {
		client.on("error", () => client.destroy());
		client.on("data", () => client.end(`${answer}\n`));
	});
	node = server;
	const path = join(sockets, "node.sock");
	await new Promise<void>((listening) => server.listen(path, listening));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", path);
	keepOfCommit(
		trunkHeldDir(),
		COMMIT,
		"github.com/acme/widgets",
		made,
		Date.now(),
	);
}

/**
 * A quest the person asked for, made and loaded in a session that
 * reaches GitHub as `gh` answers: `pulls` by number, or failing to
 * run at all where it is down. Only the ask of how pull requests
 * stand is answered.
 */
const quest = async (pulls: Readonly<Record<number, PullState>> | "down") => {
	const host = pullsHost(pulls === "down" ? {} : pulls);
	const ran: { timeout?: number }[] = [];
	const pi = fakePi({
		exec: async (_command, args, options) => {
			const asksOfPulls = args.some((one) => one.includes("pullRequest("));
			if (pulls === "down" || !asksOfPulls) {
				throw new Error("gh: connection refused");
			}
			ran.push({ ...(options?.timeout ? { timeout: options.timeout } : {}) });
			return host.run(args);
		},
	});
	const { state, act, row } = theirSession(root, ["make it so"], true, pi);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const kept = ownChangesBeside(stateDir("looks"));
	/** Keep that the quest proposed `url`, never read on its host. */
	const proposes = (url: string) => keepProposed(kept, id, [url]);
	/** Keep that the quest proposed `url`, read as open five minutes ago. */
	const readOpen = (url: string) =>
		keepStanding(kept, id, url, {
			state: "open",
			readAt: Date.now() - 5 * MINUTE,
		});
	const concludes = (over: Partial<Asked> = {}) =>
		// It says why, which is what raises its row.
		act({ action: "conclude", id, reason: WHY, ...over });
	const standing = (url: string) =>
		ownChanges(kept, id).find((one) => one.url === url)?.stands?.state;
	return {
		state,
		act,
		concludes,
		row,
		host,
		ran,
		proposes,
		readOpen,
		standing,
		folder: ownerFolder(kept, id),
	};
};

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: { ok: boolean; guidance?: string }) =>
	result.ok ? "" : (result.guidance ?? "");

describe("concluding a quest of theirs whose change merged since it was last read", () => {
	it("concludes on no word of theirs, and raises no row", async () => {
		const { state, concludes, row, readOpen, standing } = await quest({
			51: "MERGED",
		});
		readOpen(pull(51));

		const sealed = await concludes();

		expect(sealed).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised over a merged change").toBeUndefined();
		expect(standing(pull(51)), "what its host said was not kept").toBe(
			"merged",
		);
	});

	it("concludes the same where the change was never read on its host", async () => {
		const { state, concludes, row, proposes } = await quest({ 51: "MERGED" });
		proposes(pull(51));

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised over a merged change").toBeUndefined();
	});

	it("concludes where its host says the change was closed", async () => {
		const { state, concludes, row, readOpen } = await quest({ 51: "CLOSED" });
		readOpen(pull(51));

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised over a closed change").toBeUndefined();
	});

	// The host is asked before their machines are: asked after, the
	// merge would be read too late to be held against what they run.
	it("is held as merged and not delivered where their machine's build is behind the merge", async () => {
		await kestrelHolds(Date.parse(PULLS_MERGED_AT) - 5 * MINUTE);
		const { state, concludes, row, readOpen } = await quest({ 51: "MERGED" });
		readOpen(pull(51));

		expect(await concludes()).toMatchObject({ ok: false });

		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: concluding the quest Calm Water, with 1 change merged and not yet on kestrel (widgets#51)",
			),
		});
	});
});

describe("concluding a quest of theirs with a change that holds it", () => {
	it("is held where its host says the change is open, which is named", async () => {
		const { state, concludes, row, proposes } = await quest({ 51: "OPEN" });
		proposes(pull(51));

		const held = await concludes();

		expect(held).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: concluding the quest Calm Water, with 1 open change it proposed (widgets#51)",
			),
		});
	});

	it("is held where its host gives no answer, said as that and named", async () => {
		const { state, concludes, row, readOpen } = await quest("down");
		readOpen(pull(51));

		const held = await concludes();

		expect(held).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: concluding the quest Calm Water, with 1 change it proposed whose host gave no answer (widgets#51)",
			),
		});
	});

	it("names the open apart from the unanswered, and counts no merged one", async () => {
		const { concludes, row, proposes, readOpen } = await quest({
			51: "OPEN",
			53: "MERGED",
		});
		proposes(pull(51));
		proposes(pull(52));
		readOpen(pull(53));

		const held = await concludes();

		// The row is cut to its width, so the whole is read where it is said.
		expect(refusal(held)).toContain(
			"it has 1 open change it proposed (widgets#51) and 1 change it proposed whose host gave no answer (widgets#52), so this session's word alone doesn't conclude it.",
		);
		expect(row()?.said).toContain(
			"with 1 open change it proposed (widgets#51)",
		);
	});

	it("concludes on no word once the change it was held on has merged", async () => {
		const pulls: Record<number, PullState> = { 51: "OPEN" };
		const { state, concludes, row, proposes } = await quest(pulls);
		proposes(pull(51));
		await concludes();
		expect(row(), "no row was raised").toBeDefined();
		pulls[51] = "MERGED";

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "the row stood on over a merged change").toBeUndefined();
	});

	// One who may read anything lists it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"is held where what it proposed can't be read, said as that, and no host is asked",
		async () => {
			const { state, concludes, host, proposes, folder } = await quest({
				51: "MERGED",
			});
			proposes(pull(51));
			chmodSync(folder, 0o000);
			try {
				expect(refusal(await concludes())).toContain(
					"it has a record of what it proposed that can't be read",
				);
			} finally {
				chmodSync(folder, 0o700);
			}

			expect(state.questStatus).toBe("active");
			expect(host.asked).toEqual([]);
		},
	);
});

describe("which calls ask a change's host", () => {
	it("asks GitHub once at a conclude, bounded in time", async () => {
		const { concludes, host, ran, proposes } = await quest({ 51: "OPEN" });
		proposes(pull(51));

		await concludes();

		expect(host.asked.length).toBe(1);
		expect(ran).toEqual([{ timeout: 15_000 }]);
	});

	it("asks nobody of a change kept as merged or closed", async () => {
		const { state, concludes, host } = await quest({ 51: "OPEN", 52: "OPEN" });
		const kept = ownChangesBeside(stateDir("looks"));
		keepStanding(kept, state.questId ?? "", pull(51), {
			state: "closed",
			readAt: Date.now() - MINUTE,
		});
		keepStanding(kept, state.questId ?? "", pull(52), {
			state: "merged",
			mergedAt: Date.now() - MINUTE,
			onTrunk: true,
			base: "main",
			readAt: Date.now() - MINUTE,
		});

		expect(await concludes()).toMatchObject({ ok: true });

		expect(host.asked, "a host was asked of a settled change").toEqual([]);
	});

	it("asks nobody at a conclude that only says what it would do", async () => {
		const { concludes, host, proposes } = await quest({ 51: "OPEN" });
		proposes(pull(51));

		await concludes({ dryRun: true });

		expect(host.asked).toEqual([]);
	});

	it("asks nobody at a retire", async () => {
		const { state, act, host, proposes } = await quest({ 51: "OPEN" });
		proposes(pull(51));

		await act({
			action: "retire",
			id: state.questId ?? "",
			reason: "no longer wanted",
		});

		expect(host.asked).toEqual([]);
	});
});
