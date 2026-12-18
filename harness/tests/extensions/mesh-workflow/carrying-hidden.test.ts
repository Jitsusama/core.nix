/**
 * A session's own carry of a scratch holding a hidden name below its
 * top: the name goes, and the session is told nothing of it, only for
 * a machine whose word in the carry's order says its arrival lays
 * one; for any other it stays, named in the note and in the done
 * file. One word decides both, so the note and the archive agree.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { readHandover } from "../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { letIn } from "../../../lib/internal/session/turned-away.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { holdingTree, session } from "./support/carrying.ts";

const IDS = ["s-hidden", "s-plain"];

const made: string[] = [];
afterEach(() => {
	for (const id of IDS) {
		closeLanded(id);
		letIn(id);
	}
	removeAll(made);
});

/** A machine's word that its arrival lays a hidden name below the top. */
const LAYS = '{"takes":1,"scratchHiddenNames":true}';

/**
 * The session `id` carried to a machine whose word is `takes`, its
 * quest's scratch holding a copy of a tree with its `.gitignore`:
 * what its done file says of the scratch, and what the session was
 * told stays.
 */
async function carried(id: string, quest: string, takes: string) {
	const home = folder(made, "home");
	const { tree, file } = await holdingTree(made, quest, id, home);
	const at = join(questWorkspacesRoot(), quest);
	mkdirSync(join(at, "copy"), { recursive: true });
	writeFileSync(join(at, "copy", ".gitignore"), "out/\n");
	writeFileSync(join(at, "copy", "README.md"), "read\n");
	const noted: string[] = [];
	const done = await carryThisSession(
		session(id, tree, file),
		{ to: "skiff", takes },
		{
			home,
			notes: async () => [],
			loose: async () => 0,
			note: (text) => {
				noted.push(text);
			},
		},
	);
	return { scratch: readHandover(done)?.scratch, noted, at };
}

describe("a session's own carry of a scratch holding a hidden name below its top", () => {
	it("takes it, and tells the session of nothing that stays, to a machine that says it lays one", async () => {
		const { scratch, noted } = await carried(
			"s-hidden",
			"QEST-20261217-HIDDN1",
			LAYS,
		);

		expect(scratch).toMatchObject({ files: 2, stayed: [], stayedNeeded: 0 });
		expect(noted).toEqual([]);
	});

	it("leaves it, named in the done file and to the session, for a machine that says no such word", async () => {
		const quest = "QEST-20261217-HIDDN2";
		const { scratch, noted, at } = await carried(
			"s-plain",
			quest,
			'{"takes":1}',
		);

		expect(scratch).toMatchObject({
			files: 1,
			stayed: [{ path: "copy/.gitignore", why: "a hidden name", needed: true }],
			stayedNeeded: 1,
		});
		expect(noted).toEqual([
			[
				`[Automated message, no human input: a carry takes none of these.] A carry to skiff takes what git tracks or would add in each tree, the hypha's facts and its scratch folder but for what is named here. These stay on ${thisMachine()}:`,
				`- ${quest}'s scratch folder, ${at}, outside its handover: 1 entry a carry takes none of: "copy/.gitignore"`,
				`Make again on skiff whatever of these is needed, or have it copied from ${thisMachine()} while that machine stands.`,
			].join("\n"),
		]);
	});
});
