/**
 * Which tree a call means when it names none: the one worktree this
 * session asked for itself, however many trees the machine's records
 * hold beside it. A machine many sessions share holds other sessions'
 * worktrees, snapshots and trees a carry made, and none of those is
 * acted on unnamed, nor named in the refusal that asks which.
 */

import { mkdirSync } from "node:fs";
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

/** What a call that names no tree is told where none is its session's. */
const NONE_OWN = `${GLYPH.refused} Say which tree, by its key or its path: this session asked for no worktree of its own, and a snapshot, a carried tree, a hypha's tree or another session's is never acted on unnamed. Work's trees action lists what is held; work tree cuts one, naming the repo, the branch and what it is for.`;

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

	it("still acts on another session's tree that is named", async () => {
		await cut();
		sharedMachine();

		const answer = await work({
			action: "status",
			tree: "worktree-others-first",
		});

		// Git's own word of a folder that is no repository: the tree named
		// was the one asked, not the session's own.
		expect(answer.text).not.toContain("Say which tree");
		expect(answer.text).not.toContain("No held tree called");
	});
});
