/**
 * What the work tool does with a tree a hypha added. The hypha files
 * a record of it for the session that asked, so that session's carry
 * takes the tree along, and the tool reads every record: it lists
 * the tree as that session's, never takes it for the one worktree a
 * call that names none means, works in the checkout its folder holds
 * as it does by the hypha's claim, and leaves giving it back to the
 * hypha.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { forgetTreeBroker } from "../../../extensions/work-integration/broker.ts";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { holdAddedTree } from "../../../lib/internal/quest/workspace/added-tree.ts";
import { ADDED, treeRecordDir } from "../../../lib/internal/work-records.ts";
import { git } from "../../support/git-fixture.ts";
import { HEADLESS } from "../support/review-extension.ts";
import { checkout, claim, cut, scratchDir, work } from "./worked.ts";

/** What a listing adds to a tree it takes for another session's. */
const EARLIER = "from an earlier session";

/** The session the tool is called in. */
const session = (): string => HEADLESS.sessionManager.getSessionId();

/** The tree records there are, each as it reads. */
const records = (): Record<string, unknown>[] =>
	readdirSync(treeRecordDir()).map((name) =>
		JSON.parse(readFileSync(join(treeRecordDir(), name), "utf8")),
	);

/**
 * A folder holding its checkout in `src`, as a hypha cuts a heavy
 * tree, filed as the hypha files one it added, for the session `by`.
 * Answers the folder, the checkout in it and the key it is filed
 * under, and has the tool read its records anew.
 */
async function added(
	by: string = session(),
): Promise<{ folder: string; inside: string; key: string }> {
	const folder = join(scratchDir(), "added");
	const inside = join(folder, "src");
	mkdirSync(folder);
	await git(checkout(), "worktree", "add", "-q", "-b", "added", inside);
	const unheld = await holdAddedTree(folder, by, {
		records: treeRecordDir(),
		home: scratchDir(),
	});
	expect(unheld, "why the record wasn't written").toBeUndefined();
	forgetTreeBroker();
	const filed = records().find((one) => one.path === folder);
	const key = (filed?.identity as { key?: string } | undefined)?.key ?? "";
	expect(key, "the key the tree is filed under").toMatch(/^hypha-/);
	return { folder, inside, key };
}

describe("a tree a hypha added, as the work tool reads its record", () => {
	it("is listed once, as its own, to the session the record names", async () => {
		const { folder, key } = await added();
		claim(folder);

		const listed = await work({ action: "trees" });

		expect(listed.text.split(key), "the listing, cut at its key").toHaveLength(
			2,
		);
		expect(listed.text).not.toContain(EARLIER);
	});

	it("is listed as an earlier session's to any other", async () => {
		const { key } = await added("another-session");

		const listed = await work({ action: "trees" });

		expect(listed.text).toContain(`${key} · ${EARLIER}`);
	});

	it("is not given back from here, and keeps its record", async () => {
		const { folder, inside, key } = await added();

		const released = await work({ action: "release", tree: key });

		expect(released.text).toBe(
			`${GLYPH.refused} ${inside} is held by a hypha, not by this tool. Give it back with hypha tree-release, passing it as cwd.`,
		);
		expect(existsSync(folder), "the tree stands at its place").toBe(true);
		expect(records(), "the tree records").toMatchObject([
			{ path: folder, providerId: ADDED, sessions: [session()] },
		]);
	});

	// The record names the folder, and git runs in the checkout inside
	// it, as the hypha's claim finds one.
	it("is worked in at the checkout its folder holds, by either name, and dated by none", async () => {
		const { folder, key } = await added();

		const byKey = await work({ action: "status", tree: key });
		const byFolder = await work({ action: "status", tree: folder });

		// The branch the checkout inside is on, which git reads there alone.
		expect(byKey.text).toContain(`${key} is clean, on added.`);
		expect(byFolder.text).toContain(`${key} is clean, on added.`);
		const [filed] = records();
		expect(filed?.owners, "the processes its record names").toBeUndefined();
	});

	it("is never the tree a call that names none means", async () => {
		const own = await cut();
		await added();

		const status = await work({ action: "status" });

		expect(status.text).toContain(`${own.key} is clean, on topic.`);
	});

	it("is forgotten once its folder is gone", async () => {
		const { folder, key } = await added();
		await git(checkout(), "worktree", "remove", "--force", join(folder, "src"));
		rmSync(folder, { recursive: true, force: true });
		forgetTreeBroker();

		const listed = await work({ action: "trees" });

		expect(listed.text).not.toContain(key);
		expect(records(), "the tree records").toEqual([]);
	});
});
