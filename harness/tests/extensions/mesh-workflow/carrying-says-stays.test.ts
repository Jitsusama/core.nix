/**
 * What a steered session's carry says in its own conversation, before
 * that is carried, of what it leaves here and names nowhere: the files
 * git ignores in the trees it takes, the facts remembered in its
 * folder under no quest, and what its quest's scratch folder holds.
 * Through real git.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { carryFailedFileOf } from "../../../lib/internal/carry/carry-failed.ts";
import {
	doneFileOf,
	handoverOf,
} from "../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	letIn,
	turnedAway,
} from "../../../lib/internal/session/turned-away.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
import { quietFor, until } from "../../support/until.ts";
import { holdingTree, session } from "./support/carrying.ts";

const QUEST = "QEST-20261209-STAYS0";

/** A quest of its own, whose scratch folder holds a session's file. */
const SCRATCHED = "QEST-20261210-SCRTCH";
const IDS = [
	"s-scratch",
	"s-env",
	"s-bare",
	"s-loose",
	"s-thrown",
	"s-detached",
	"s-refused",
	"s-unread",
	"s-never",
	"s-quiet",
];

/** What a carry to skiff that didn't go says after its note of what stays. */
const DIDNT_GO = `[Automated message, no human input: a carry didn't go.] The carry to skiff didn't go, so this session is still on ${thisMachine()}, and so is everything named in the note above marked "a carry takes none of these": none of it needs making again or copying. Any other note of that carry above speaks of a move that didn't happen.`;

const made: string[] = [];
afterEach(() => {
	vi.restoreAllMocks();
	// A carried hold stays until its session's close lands, so each
	// test's lets go here rather than lingering in this process.
	for (const id of IDS) {
		closeLanded(id);
		letIn(id);
	}
	removeAll(made);
});

/** The done file a carry of `id` writes here. */
const doneOf = (id: string) =>
	doneFileOf(handoverOf(questWorkspacesRoot(), QUEST, thisMachine()), id);

/**
 * The word a node leaves beside the done file `done` that the carry
 * of `id` which wrote it failed at its push, before anything started.
 */
function nodeSaysFailed(id: string, done: string): void {
	const { at } = JSON.parse(readFileSync(done, "utf8")) as { at: string };
	writeFileSync(
		carryFailedFileOf(dirname(done), id),
		JSON.stringify({
			session: id,
			carry: "c-1",
			to: "skiff",
			step: "push",
			done: at,
			at: new Date().toISOString(),
		}),
	);
}

/** A tree's commit that has git ignore a credentials file and a packages folder. */
async function ignoring(tree: string): Promise<void> {
	await commit(tree, ".gitignore", ".env\nnode_modules/\n");
}

describe("what a carry says in its conversation of what stays unsaid", () => {
	it("names the files git ignores in a tree it takes, before its done file is written", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-env", home);
		await ignoring(tree);
		writeFileSync(join(tree, ".env"), "TOKEN=1\n");
		mkdirSync(join(tree, "node_modules", "one"), { recursive: true });
		writeFileSync(join(tree, "node_modules", "one", "index.js"), "1\n");
		const noted: { text: string; done: boolean }[] = [];

		const done = await carryThisSession(session("s-env", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async () => 0,
			note: (text) => {
				noted.push({ text, done: existsSync(doneOf("s-env")) });
			},
		});

		expect(done, "the carry went").toBe(doneOf("s-env"));
		expect(noted).toEqual([
			{
				text: [
					`[Automated message, no human input: a carry takes none of these.] A carry to skiff takes what git tracks or would add in each tree, the hypha's facts and its scratch folder but for what is named here. These stay on ${thisMachine()}:`,
					`- ${tree}: 2 paths git ignores: ".env", "node_modules/"`,
					`Make again on skiff whatever of these is needed, or have it copied from ${thisMachine()} while that machine stands.`,
				].join("\n"),
				done: false,
			},
		]);
	});

	it("says nothing where no tree holds an ignored file and no fact stays", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-bare", home);
		await ignoring(tree);
		const noted: string[] = [];

		await carryThisSession(session("s-bare", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async () => 0,
			note: (text) => {
				noted.push(text);
			},
		});

		expect(noted).toEqual([]);
	});

	// A carry packs a quest's scratch but for what its rules leave out.
	it("names what of its quest's scratch folder stays, and nothing that goes", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(
			made,
			SCRATCHED,
			"s-scratch",
			home,
		);
		const at = join(questWorkspacesRoot(), SCRATCHED);
		mkdirSync(join(at, "labs"), { recursive: true });
		writeFileSync(join(at, "labs", "out.txt"), "1\n");
		writeFileSync(join(at, "labs", ".env"), "TOKEN=1\n");
		const noted: string[] = [];

		await carryThisSession(session("s-scratch", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async () => 0,
			note: (text) => {
				noted.push(text);
			},
		});

		expect(noted).toEqual([
			[
				`[Automated message, no human input: a carry takes none of these.] A carry to skiff takes what git tracks or would add in each tree, the hypha's facts and its scratch folder but for what is named here. These stay on ${thisMachine()}:`,
				`- ${SCRATCHED}'s scratch folder, ${at}, outside its handover: 1 entry a carry takes none of: "labs/.env"`,
				`Make again on skiff whatever of these is needed, or have it copied from ${thisMachine()} while that machine stands.`,
			].join("\n"),
		]);
	});

	// A fact kept while no quest was loaded is scoped to the folder, and
	// a carry takes a quest's facts alone.
	it("counts the facts remembered in the session's folder under no quest", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-loose", home);
		const noted: string[] = [];
		const asked: string[] = [];

		await carryThisSession(session("s-loose", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async (where) => {
				asked.push(where);
				return 3;
			},
			note: (text) => {
				noted.push(text);
			},
		});

		expect(asked, "asked of the session's own folder").toEqual([tree]);
		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain(
			`but for what is named here. These stay on ${thisMachine()}:\n- 3 facts remembered in ${tree} while the session extended no hypha\nMake again`,
		);
	});

	// A carry never stops for what it says: its work is what matters.
	it("carries all the same where the note can't be written", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-thrown", home);
		await ignoring(tree);
		writeFileSync(join(tree, ".env"), "TOKEN=1\n");

		const done = await carryThisSession(
			session("s-thrown", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => {
					throw new Error("the store is locked");
				},
				note: () => {
					throw new Error("the conversation is gone");
				},
			},
		);

		expect(existsSync(done), "its done file is written").toBe(true);
	});

	// A tree on no branch stays here whole and is said so in the note
	// the session reads where it lands, as on the screen and in the
	// journal of the machine it left: its files aren't named.
	it("names a tree the carry leaves here whole, and nothing in it", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-detached", home);
		const left = await cloneAt(
			await bareOrigin(made),
			join(home, "src", "left"),
		);
		await ignoring(left);
		writeFileSync(join(left, ".env"), "TOKEN=1\n");
		await git(left, "checkout", "-q", "--detach");
		createTreeMemory(treeRecordDir()).remember({
			identity: { key: "left-s-detached", shareable: false },
			path: left,
			providerId: "git",
			sessions: ["s-detached"],
		});
		const journal = vi
			.spyOn(process.stderr, "write")
			.mockImplementation(() => true);
		const noted: string[] = [];

		await carryThisSession(session("s-detached", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async () => 0,
			note: (text) => {
				noted.push(text);
			},
		});

		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain(
			`- ${left}: it is on no branch, so it stays whole.`,
		);
		expect(noted[0]).not.toContain(".env");
		expect(
			journal.mock.calls.map(([line]) => String(line)).join(""),
			"what the carry said of the tree it left",
		).toContain(`but this tree stays here: ${left}`);
	});

	// What stays is read while the trees are packed and said once they
	// are. A tree whose settings name another folder as its work tree
	// refuses its carry as it is packed.
	it("says nothing of what stays where a tree it holds keeps it here", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-refused", home);
		await ignoring(tree);
		writeFileSync(join(tree, ".env"), "TOKEN=1\n");
		await git(tree, "config", "core.worktree", folder(made, "other"));
		const noted: string[] = [];

		await expect(
			carryThisSession(session("s-refused", tree, file), "skiff", {
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
				},
			}),
		).rejects.toThrow(`a tree can't go, so nothing was carried:\n${tree}: `);

		expect(existsSync(doneOf("s-refused")), "whether a done file stands").toBe(
			false,
		);
		expect(noted).toEqual([]);
	});

	// The note is written before the carry is known to go, since it must
	// be in the log the carry takes: here that log can't be read once
	// the note is written, a folder standing where it was.
	it("says the carry didn't go where it is refused after its note", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-unread", home);
		await ignoring(tree);
		writeFileSync(join(tree, ".env"), "TOKEN=1\n");
		const noted: string[] = [];

		await expect(
			carryThisSession(session("s-unread", tree, file), "skiff", {
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
					if (noted.length > 1) return;
					rmSync(file);
					mkdirSync(file);
				},
			}),
		).rejects.toThrow();

		expect(existsSync(doneOf("s-unread")), "whether a done file stands").toBe(
			false,
		);
		expect(noted).toHaveLength(2);
		expect(noted[0]).toContain(`- ${tree}: 1 path git ignores: ".env"\n`);
		expect(noted[1]).toBe(DIDNT_GO);
	});

	// A carry may write its done file and fail after: its node then says
	// it failed before anything started, and the session, still open
	// here, takes prompts again with the note in its conversation.
	it("says the carry didn't go where its node says it failed before anything started", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-never", home);
		await ignoring(tree);
		writeFileSync(join(tree, ".env"), "TOKEN=1\n");
		vi.spyOn(process.stderr, "write").mockImplementation(() => true);
		const noted: string[] = [];
		const done = await carryThisSession(
			session("s-never", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
				},
			},
		);
		const before = [...noted];
		const carried = turnedAway("s-never");
		nodeSaysFailed("s-never", done);

		const after = turnedAway("s-never");
		await until("the second note is written", () => noted.length > 1);
		turnedAway("s-never");

		expect(before, "while it stands as carried").toHaveLength(1);
		expect(carried, "until its node said so").toContain("was carried to");
		expect(after, "once its node said so").toBeUndefined();
		expect(noted, "said once, however often it is looked at").toEqual([
			before[0],
			DIDNT_GO,
		]);
	});

	it("says nothing more where a carry that left nothing unsaid never left", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "s-quiet", home);
		vi.spyOn(process.stderr, "write").mockImplementation(() => true);
		const noted: string[] = [];
		const done = await carryThisSession(
			session("s-quiet", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
				},
			},
		);
		nodeSaysFailed("s-quiet", done);

		const after = turnedAway("s-quiet");
		// A look lets its note go unwaited, so one written late would
		// come within a few turns of the loop: ten, at five milliseconds.
		await quietFor(5, 10);

		expect(after, "it takes prompts again").toBeUndefined();
		expect(noted).toEqual([]);
	});
});
