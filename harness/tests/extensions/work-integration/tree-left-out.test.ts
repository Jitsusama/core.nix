/**
 * Which tree a call means when it names none: the one worktree this
 * session asked for itself, however many trees the machine's records
 * hold beside it. A machine many sessions share holds other sessions'
 * worktrees, snapshots and trees a carry made, and none of those is
 * acted on unnamed, nor named in the refusal that asks which.
 */

import {
	cpSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { forgetTreeBroker } from "../../../extensions/work-integration/broker.ts";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import type { HeldTree } from "../../../lib/core/work/broker.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { CARRIED, treeRecordDir } from "../../../lib/internal/work-records.ts";
import { git } from "../../support/git-fixture.ts";
import { HEADLESS } from "../support/review-extension.ts";
import { checkout, cut, REPO, scratchDir, work } from "./worked.ts";

/** A process that is not this one: its number, started at another time. */
const ANOTHER = { pid: process.pid, startedAt: 1 };

/** The session the tool is called in. */
const session = (): string => HEADLESS.sessionManager.getSessionId();

/**
 * File a tree this session never asked for, its folder standing, at a
 * folder of its own unless the record says another.
 */
function filed(key: string, said: Partial<HeldTree>): string {
	const path = said.path ?? join(scratchDir(), "others", key);
	mkdirSync(path, { recursive: true });
	createTreeMemory(treeRecordDir()).remember({
		identity: { key, shareable: false },
		path,
		providerId: "copying",
		...said,
	});
	return path;
}

/**
 * What a machine many sessions share holds beside this session's own:
 * two worktrees of another session's, a snapshot of another's, and a
 * tree a carry made that names this session.
 */
function sharedMachine(): string[] {
	const snapshot = `snapshot-others-${"a".repeat(40)}`;
	filed("worktree-others-first", { owners: [ANOTHER] });
	filed("worktree-others-second", { owners: [ANOTHER], sessions: ["other"] });
	filed(snapshot, {
		identity: { key: snapshot, shareable: true },
		owners: [ANOTHER],
	});
	filed("carried-here", { providerId: CARRIED, sessions: [session()] });
	return [
		"worktree-others-first",
		"worktree-others-second",
		snapshot,
		"carried-here",
	];
}

/**
 * Have the one record there is say more of its tree, keeping the
 * process that cut it as its holder, and forget the broker, so the
 * record alone says whose the tree is.
 */
function recordSays(more: (owners: object[]) => object): void {
	const names = readdirSync(treeRecordDir());
	expect(names, "not one tree record, so this case tests nothing").toHaveLength(
		1,
	);
	const file = join(treeRecordDir(), names[0] ?? "");
	const record = JSON.parse(readFileSync(file, "utf8")) as {
		owners?: { pid: number }[];
	};
	expect(
		record.owners?.map((one) => one.pid),
		"the record names another process, so this case tests nothing",
	).toEqual([process.pid]);
	writeFileSync(
		file,
		JSON.stringify({ ...record, ...more(record.owners ?? []) }),
	);
	forgetTreeBroker();
}

/**
 * Have each record there is name an earlier process in place of this
 * one, its row saying `row` of the conversation it ran and the record
 * saying `more`, and forget the broker: what a session finds of its
 * trees once it has started again in a new process.
 */
function startedAgain(row: object, more: object = {}): void {
	const names = readdirSync(treeRecordDir());
	expect(names, "no tree record, so this case tests nothing").not.toEqual([]);
	for (const name of names) {
		const file = join(treeRecordDir(), name);
		const record = JSON.parse(readFileSync(file, "utf8")) as object;
		writeFileSync(
			file,
			JSON.stringify({ ...record, ...more, owners: [{ ...ANOTHER, ...row }] }),
		);
	}
	forgetTreeBroker();
}

/** What a call that names no tree is told where none is its session's. */
const NONE_OWN = `${GLYPH.refused} Say which tree, by its key or its path: no worktree here is this session's own, and a snapshot, a carried tree, a hypha's tree or another session's is never acted on unnamed. Work's trees action lists what is held; work tree cuts one, naming the repo, the branch and what it is for.`;

describe("a call that names no tree, on a machine holding many", () => {
	it("reads the one worktree this session cut", async () => {
		const { key } = await cut();
		sharedMachine();

		const answer = await work({ action: "status" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain(key);
	});

	it("branches in the one worktree this session cut", async () => {
		const { path } = await cut();
		sharedMachine();

		const answer = await work({ action: "branch", name: "next" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(await git(path, "branch", "--show-current")).toBe("next");
	});

	it("uses the one whose record names this session, though this process cut none", async () => {
		const { key } = await cut();
		sharedMachine();
		// A broker that cut nothing, as a session in a new process has.
		forgetTreeBroker();

		const answer = await work({ action: "status" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain(key);
	});

	it("uses the one worktree beside a snapshot this session pinned", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");
		await work({ action: "snapshot", repo: REPO, purpose: "read", commit });
		const { key } = await cut();
		sharedMachine();

		const answer = await work({ action: "status" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain(key);
	});

	it("asks which of the session's own, naming only those", async () => {
		const first = await cut("first");
		const second = await cut("second");
		sharedMachine();

		const answer = await work({ action: "status" });

		expect(answer.text).toBe(
			`${GLYPH.refused} Say which tree, by its key or its path. This session asked for 2 worktrees: ${first.key}, ${second.key}.`,
		);
	});

	it("names none of the machine's trees where the session cut none", async () => {
		const others = sharedMachine();

		const answer = await work({ action: "status" });

		expect(answer.text).toBe(NONE_OWN);
		for (const key of others) expect(answer.text).not.toContain(key);
	});

	it("never acts unnamed on a snapshot, though it is all this session pinned", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");
		await work({ action: "snapshot", repo: REPO, purpose: "read", commit });

		expect((await work({ action: "status" })).text).toBe(NONE_OWN);
	});

	it("never acts unnamed on a carry's folder, though this session asked for its branch", async () => {
		// Asked for the branch a carried tree stands on, the tool hands the
		// folder over and files it under its own key beside the carry's.
		const { path } = await cut();
		filed("carried-beside", { path, providerId: CARRIED });

		expect((await work({ action: "status" })).text).toBe(NONE_OWN);
	});

	it.each<[string, (owners: object[]) => object]>([
		["is filed as a carry's own", () => ({ providerId: CARRIED })],
		["says how it arrived", () => ({ arrived: { stood: "a-folder" } })],
		[
			"says this process ran there for another conversation",
			(owners) => ({
				owners: owners.map((row) => ({ ...row, ran: "another-conversation" })),
			}),
		],
	])(
		"never acts unnamed on one this process holds whose record %s",
		async (_what, more) => {
			await cut();
			recordSays(more);

			expect((await work({ action: "status" })).text).toBe(NONE_OWN);
		},
	);

	it("uses the one its record says this process ran for this conversation", async () => {
		const { key } = await cut();
		recordSays((owners) => ({
			owners: owners.map((row) => ({ ...row, ran: session() })),
		}));

		const answer = await work({ action: "status" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain(key);
	});

	it("still acts on another session's tree that is named", async () => {
		const own = await cut();
		const theirs = join(scratchDir(), "theirs");
		cpSync(checkout(), theirs, { recursive: true });
		filed("worktree-others-named", { path: theirs, owners: [ANOTHER] });

		const answer = await work({
			action: "status",
			tree: "worktree-others-named",
		});

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain("worktree-others-named");
		expect(answer.text).not.toContain(own.key);
	});
});

// A cloud room's session is a plain pi, whose row names its process
// and the conversation it ran. Started again, as onto a newly laid
// harness, it is a new process, and the record still says whose the
// tree is. One such session, with one worktree, was told on 17
// December that none was its own.
describe("a call that names no tree, from a session that started again", () => {
	it.each<[string, () => object]>([
		["ran for this conversation", () => ({ ran: session() })],
		["held as this conversation in a host", () => ({ session: session() })],
	])("uses the one worktree an earlier process %s", async (_what, row) => {
		const { key } = await cut();
		startedAgain(row());
		// Filed after, so only the session's own record names it.
		sharedMachine();

		const answer = await work({ action: "status" });

		expect(answer.text).not.toContain(GLYPH.refused);
		expect(answer.text).toContain(key);
	});

	it("asks which of two an earlier process ran for this conversation", async () => {
		const first = await cut("first");
		const second = await cut("second");
		startedAgain({ ran: session() });

		const answer = await work({ action: "status" });

		expect(answer.text).toBe(
			`${GLYPH.refused} Say which tree, by its key or its path. This session asked for 2 worktrees: ${first.key}, ${second.key}.`,
		);
	});

	it.each<[string, object, object]>([
		["ran for another conversation", { ran: "another-conversation" }, {}],
		[
			"ran for a lane this conversation started",
			{ ran: "a-lane" },
			{ sessions: ["a-lane", HEADLESS.sessionManager.getSessionId()] },
		],
		[
			"ran for this conversation, whose record a carry filed",
			{ ran: HEADLESS.sessionManager.getSessionId() },
			{ providerId: CARRIED },
		],
		[
			"ran for this conversation, whose record says how it arrived",
			{ ran: HEADLESS.sessionManager.getSessionId() },
			{ arrived: { stood: "a-folder" } },
		],
	])(
		"never acts unnamed on one an earlier process %s",
		async (_what, row, more) => {
			await cut();
			startedAgain(row, more);

			expect((await work({ action: "status" })).text).toBe(NONE_OWN);
		},
	);

	it("never acts unnamed on a snapshot an earlier process pinned for this conversation", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");
		await work({ action: "snapshot", repo: REPO, purpose: "read", commit });
		startedAgain({ ran: session() });

		expect((await work({ action: "status" })).text).toBe(NONE_OWN);
	});
});
