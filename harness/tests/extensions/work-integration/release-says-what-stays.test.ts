/**
 * What release says of a tree that stays for another holder.
 *
 * A release gives up only this session's share while its record names
 * another holder, so the folder, git's entry and the record stand. The
 * tool used to say «Released» of that all the same: on 16 December a
 * session told the keeper of a machine's disks that 0.9 GB had come
 * back, of a tree that still stood.
 */

import { existsSync } from "node:fs";
import { expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { systemFacts } from "../../../lib/core/process/index.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import {
	inItsSpace,
	tickedOwnerNow,
} from "../../../lib/internal/process-ticks.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { cut, work } from "./worked.ts";

/** Another session's process that runs while the test does: its parent. */
async function running() {
	const theirs = await tickedOwnerNow(undefined, process.ppid);
	if (theirs === undefined) throw new Error("the parent process can't be read");
	return inItsSpace(theirs, systemFacts);
}

it("says the tree stays, and where, while another session holds it", async () => {
	const { key, path } = await cut();
	const memory = createTreeMemory(treeRecordDir());
	const [record] = memory.recall();
	if (record === undefined) throw new Error("the cut wrote no record");
	const theirs = await running();
	memory.remember({
		...record,
		owners: [...(record.owners ?? []), theirs],
		sessions: [...(record.sessions ?? []), "another-session"],
	});

	const released = await work({ action: "release", tree: key });

	expect(released.text).toBe(
		`${GLYPH.named} Released ${key} for this session only: its record names 1 other session not seen to have ended, so nothing was removed: its folder at ${displayPath(path)}, its record and its provider's entry for it, as git's worktree list, all stand. It is no longer held here.`,
	);
	expect(released.details, "what the answer carries").toMatchObject({
		ok: true,
		released: key,
		kept: 1,
	});
	expect(existsSync(path), "the tree's folder").toBe(true);
	expect(
		memory.recall().map((one) => ({
			owners: one.owners,
			sessions: one.sessions,
		})),
		"who its record names now",
	).toEqual([{ owners: [theirs], sessions: ["another-session"] }]);
});

it("says only that it released a tree nobody else holds", async () => {
	const { key, path } = await cut();

	const released = await work({ action: "release", tree: key });

	expect(released.text).toBe(`${GLYPH.named} Released ${key}.`);
	expect(existsSync(path), "the tree's folder").toBe(false);
});
