/**
 * What a carry leaves on this machine and names in nothing that goes
 * (lib/internal/carry/stays-unsaid.ts): what git ignores in a tree,
 * listed through real git, and the words a session is told of it.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { isAutomatedText } from "../../../../lib/internal/automated.ts";
import {
	ignoredIn,
	looseIn,
	saidOfWhatStays,
	tellWhatStays,
	toldWhatStays,
	whatStaysUnsaid,
} from "../../../../lib/internal/carry/stays-unsaid.ts";
import { GIT_REFUSED } from "../../../../lib/internal/sandbox/tree-git.ts";
import { openMemoryStore } from "../../../../lib/memory/store.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { roomOf } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The quest whose scratch folder a carry is told of. */
const QUEST = "QEST-20261210-SCRTCH";

/** What a tree's `.gitignore` holds in these cases. */
const IGNORES = ".env\nnode_modules/\n*.log\n";

/** A tree whose commit ignores a credentials file, a packages folder and logs. */
async function treeIgnoring(at?: string): Promise<string> {
	const tree = await cloneAt(
		await bareOrigin(made),
		at ?? join(folder(made, "home"), "app"),
	);
	await commit(tree, ".gitignore", IGNORES);
	return tree;
}

/** Writes `text` at `path` under `tree`, making its folders. */
function written(tree: string, path: string, text = "x\n"): void {
	mkdirSync(join(tree, path, ".."), { recursive: true });
	writeFileSync(join(tree, path), text);
}

describe("what git ignores in a tree a carry takes", () => {
	// git lists a folder holding nothing but what it ignores, then that
	// folder's own names again (run on git 2.56.1, 9 December): the
	// folder is the one name said.
	it("names each file, and a folder holding only what git ignores as one name", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		written(tree, "node_modules/one/index.js");
		written(tree, "node_modules/two/index.js");
		written(tree, "src/deep/run.log");
		written(tree, "docs/built/index.log");
		await commit(tree, "docs/guide.md", "tracked\n");
		// Never added and not ignored: it goes with the carry, so it isn't named.
		written(tree, "draft.txt");

		expect(await ignoredIn(exec, tree)).toEqual({
			tree,
			names: [".env", "docs/built/", "node_modules/", "src/"],
			more: 0,
		});
	});

	// A folder git would add goes with the carry, so only what it
	// ignores inside is named (run on git 2.56.1, 10 December).
	it("names what is ignored inside a folder that goes, not the folder", async () => {
		const tree = await treeIgnoring();
		written(tree, "src/new.ts");
		written(tree, "src/deep/run.log");

		expect(await ignoredIn(exec, tree)).toEqual({
			tree,
			names: ["src/deep/"],
			more: 0,
		});
	});

	it("says nothing of a tree holding none", async () => {
		const tree = await treeIgnoring();
		written(tree, "draft.txt");

		expect(await ignoredIn(exec, tree)).toBeUndefined();
	});

	it("names the first eight and counts the rest", async () => {
		const tree = await treeIgnoring();
		for (let at = 0; at < 11; at++) written(tree, `run-${at}.log`);

		const listed = await ignoredIn(exec, tree);

		expect(listed).toMatchObject({ tree, more: 3 });
		const names = listed !== undefined && "names" in listed ? listed.names : [];
		expect(names).toHaveLength(8);
		expect(names[0]).toBe("run-0.log");
	});

	// A tree's own settings can name another folder as its work tree,
	// and a git not told otherwise lists that folder's names (run on git
	// 2.56.1, 9 December). A carry refuses such a tree; what is said
	// before it must name nothing of the other folder either.
	it("lists the tree itself where its settings name another folder as its work tree", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "MINE=1\n");
		const other = folder(made, "other");
		written(other, ".gitignore", "*.key\n");
		written(other, "theirs.key");
		await git(tree, "config", "core.worktree", other);

		expect(await ignoredIn(exec, tree)).toEqual({
			tree,
			names: [".env"],
			more: 0,
		});
	});

	it("lists a tree on a cloud room through the room's own git", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const tree = await cloneAt(origin, join(room.trees, "app", "src"));
		await commit(tree, ".gitignore", IGNORES);
		written(tree, ".env", "TOKEN=1\n");

		expect(
			await whatStaysUnsaid({
				exec,
				trees: [tree],
				room,
				to: "skiff",
				here: "a-room",
				folder: tree,
				loose: async () => 0,
			}),
		).toContain(`- ${tree}: 1 path git ignores: ".env"\n`);
	});

	// The listing goes through the room's own git as the carry's does:
	// a tree whose settings name a program that can't be put aside is
	// not listed, and the carry that follows says why it stays.
	it("lists no tree on a cloud room whose settings name a program", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const tree = await cloneAt(origin, join(room.trees, "app", "src"));
		await commit(tree, ".gitignore", IGNORES);
		written(tree, ".env", "TOKEN=1\n");
		await git(tree, "config", "filter.theirs.clean", "cat");
		const leaving = {
			exec,
			trees: [tree],
			to: "skiff",
			here: "a-room",
			folder: tree,
			loose: async () => 0,
		};

		expect(await whatStaysUnsaid({ ...leaving, room })).toBeUndefined();
		expect(await whatStaysUnsaid(leaving), "off a room").toContain(
			`- ${tree}: 1 path git ignores: ".env"\n`,
		);
	});

	it("says why where git couldn't list them", async () => {
		const failing: Exec = () =>
			Promise.resolve({ code: 128, stdout: "", stderr: "fatal: no index\n" });

		expect(await ignoredIn(failing, "/home/joel/app")).toEqual({
			tree: "/home/joel/app",
			unread: "fatal: no index",
		});
	});

	// On a room a git isn't run in a tree whose settings can't be put
	// aside, and the carry that follows is refused in those words.
	it("says nothing where a room's git wasn't run, which the carry itself says", async () => {
		const refused: Exec = () =>
			Promise.resolve({
				code: GIT_REFUSED,
				stdout: "",
				stderr: "its settings name a filter",
			});

		expect(await ignoredIn(refused, "/home/joel/app")).toBeUndefined();
	});
});

describe("what a carry about to go leaves here unsaid", () => {
	/** A carry of `trees` from a session working in the first of them. */
	const leaving = (trees: readonly string[], facts: () => Promise<number>) => ({
		exec,
		trees,
		to: "skiff",
		here: "odysseus",
		folder: trees[0] ?? "/",
		loose: facts,
	});

	it("reads each tree on a branch, and the facts in the session's folder", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		const bare = await treeIgnoring(join(folder(made, "home"), "bare"));

		expect(await whatStaysUnsaid(leaving([tree, bare], async () => 2))).toBe(
			[
				"A carry to skiff takes what git tracks or would add in each tree, the quest's facts and its scratch folder but for what is named here. These stay on odysseus:",
				`- ${tree}: 1 path git ignores: ".env"`,
				`- 2 facts remembered in ${tree} while no quest was loaded`,
				"Make again on skiff whatever of these is needed, or have it copied from odysseus while that machine stands.",
			].join("\n"),
		);
	});

	it("reads every tree it takes, in the order it takes them", async () => {
		const first = await treeIgnoring();
		written(first, ".env", "TOKEN=1\n");
		const second = await treeIgnoring(join(folder(made, "home"), "lib"));
		written(second, "run.log");

		expect(
			await whatStaysUnsaid(leaving([first, second], async () => 0)),
		).toContain(
			`- ${first}: 1 path git ignores: ".env"\n- ${second}: 1 path git ignores: "run.log"\n`,
		);
	});

	// A fenced command can write such a checkout's settings, and git
	// started in it as the person would start what they name.
	it("starts no git in a start checkout only a run inside its session's fence reads, and says nothing was listed of it", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		const beside = await treeIgnoring(join(folder(made, "home"), "lib"));
		written(beside, "run.log");
		const started: string[] = [];
		const witnessed: Exec = (program, args) => {
			started.push(args.join(" "));
			return exec(program, args);
		};

		const said = await whatStaysUnsaid({
			...leaving([tree, beside], async () => 0),
			exec: witnessed,
			start: { folder: tree, fenced: {} },
		});

		expect(
			started.filter((words) => words.includes(tree)),
			"git started in it",
		).toEqual([]);
		expect(said).toContain(
			`- ${tree}: git couldn't list what it ignores there: a sandboxed command can write its git settings, so no git of the carry's own is started in it; what git ignores there stays, unlisted`,
		);
		expect(said, "the tree beside it is read as ever").toContain(
			`- ${beside}: 1 path git ignores: "run.log"`,
		);
	});

	// A tree gone from here is skipped by the carry, which says so.
	it("reads no tree whose head can't be read", async () => {
		const gone = join(folder(made, "home"), "gone");

		expect(
			await whatStaysUnsaid(leaving([gone], async () => 0)),
		).toBeUndefined();
	});

	it("says nothing, and lets the carry go on, where a read throws", async () => {
		const told: string[] = [];

		await expect(
			tellWhatStays(
				{
					...leaving([await treeIgnoring()], async () => 2),
					exec: () => Promise.reject(new Error("no git to run")),
				},
				(text) => void told.push(text),
			),
			"whether it was told",
		).resolves.toBe(false);
		expect(told).toEqual([]);
	});

	// A tree on no branch stays here whole, what git ignores in it too.
	it("reads a tree on no branch for its commit, and not for what git ignores", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		await git(tree, "checkout", "-q", "--detach");

		const said = await whatStaysUnsaid(leaving([tree], async () => 0));

		expect(said?.split("\n")).toHaveLength(3);
		expect(said).toContain(`- ${tree}: it is on no branch, so it stays whole.`);
		expect(said).toMatch(/It is at [0-9a-f]{40};/);
		expect(said).not.toContain("git ignores");
	});

	it("says why where the facts couldn't be counted, and still names what is ignored", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");

		const said = await whatStaysUnsaid(
			leaving([tree], async () => {
				throw new Error("the store is locked");
			}),
		);

		expect(said).toContain(`- ${tree}: 1 path git ignores: ".env"\n`);
		expect(said).toContain("couldn't be counted: the store is locked\n");
	});

	it("reads its quest's scratch folder, and names what of it stays after the trees", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		const at = join(folder(made, "workspaces"), QUEST);
		written(at, "labs/run/out.txt");
		written(at, "labs/.env");
		written(at, "handover/HANDOVER.md");
		written(at, "tmp/findings.md");

		const said = await whatStaysUnsaid({
			...leaving([tree], async () => 0),
			scratch: { quest: QUEST, folder: at },
		});

		expect(said).toContain(
			`- ${tree}: 1 path git ignores: ".env"\n- ${QUEST}'s scratch folder, ${at}, outside its handover: 1 entry a carry takes none of: "labs/.env"; and 1 entry in its tmp/, the TMPDIR of its commands\n`,
		);
	});

	it("says nothing of a scratch folder holding nothing a session made, nor of a tree it takes there", async () => {
		const at = join(folder(made, "workspaces"), QUEST);
		written(at, "tmp/jiti/compiled.cjs");
		written(at, "handover/kestrel/s-one.started");
		written(at, "app/main.ts");

		expect(
			await whatStaysUnsaid({
				...leaving([join(at, "app")], async () => 0),
				scratch: { quest: QUEST, folder: at },
			}),
		).toBeUndefined();
	});

	it("tells the session through its note, marked as no person's words", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		const told: string[] = [];

		await tellWhatStays(
			leaving([tree], async () => 0),
			(text) => void told.push(text),
		);

		expect(told).toHaveLength(1);
		expect(told[0]).toContain(`- ${tree}: 1 path git ignores: ".env"\n`);
		expect(isAutomatedText(told[0] ?? ""), "marked as automated").toBe(true);
	});

	it("reads nothing where it is given no way to say it", async () => {
		const asked: string[] = [];
		const counting: Exec = (command, args) => {
			asked.push(command);
			return exec(command, args);
		};

		await tellWhatStays(
			{ ...leaving([await treeIgnoring()], async () => 2), exec: counting },
			undefined,
		);

		expect(asked).toEqual([]);
	});

	it("lets the carry go on where its note throws", async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");

		await expect(
			tellWhatStays(
				leaving([tree], async () => 0),
				() => {
					throw new Error("the conversation is closed");
				},
			),
			"whether it was told",
		).resolves.toBe(false);
	});
});

// The note must be in the log a carry takes, so it is written before
// the carry is known to go, and stays in a conversation nothing is
// taken out of.
describe("a carry run once its session is told what it leaves here", () => {
	/** A carry of one tree holding a credentials file git ignores. */
	const leavingEnv = async () => {
		const tree = await treeIgnoring();
		written(tree, ".env", "TOKEN=1\n");
		return {
			exec,
			trees: [tree],
			to: "skiff",
			here: "odysseus",
			folder: tree,
			loose: async () => 0,
		};
	};

	/** What a session is told of a carry that didn't go after its note. */
	const DID_NOT_GO =
		"[Automated message, no human input: a carry didn't go.] The carry to skiff didn't go, so this session is still on odysseus, and so is everything named in the note above marked \"a carry takes none of these\": none of it needs making again or copying. Any other note of that carry above speaks of a move that didn't happen.";

	it("tells first, then carries, and answers what the carry answers", async () => {
		const did: string[] = [];

		const answered = await toldWhatStays(
			await leavingEnv(),
			() => void did.push("told"),
			async () => {
				did.push("carried");
				return "a done file";
			},
		);

		expect(answered).toBe("a done file");
		expect(did).toEqual(["told", "carried"]);
	});

	it("says the carry didn't go where it throws after its note, and throws what it threw", async () => {
		const told: string[] = [];

		await expect(
			toldWhatStays(
				await leavingEnv(),
				(text) => void told.push(text),
				() => Promise.reject(new Error("a tree was refused")),
			),
		).rejects.toThrow("a tree was refused");

		expect(told).toHaveLength(2);
		expect(told[1]).toBe(DID_NOT_GO);
	});

	it("says no more where nothing was told and the carry throws", async () => {
		const told: string[] = [];

		await expect(
			toldWhatStays(
				{ ...(await leavingEnv()), trees: [] },
				(text) => void told.push(text),
				() => Promise.reject(new Error("a tree was refused")),
			),
		).rejects.toThrow("a tree was refused");

		expect(told).toEqual([]);
	});

	it("says the carry didn't go where it throws after a note its caller wrote of the move, and names no note of what stays", async () => {
		const told: string[] = [];

		await expect(
			toldWhatStays(
				{ ...(await leavingEnv()), trees: [] },
				(text) => void told.push(text),
				() => Promise.reject(new Error("a tree was refused")),
				true,
			),
		).rejects.toThrow("a tree was refused");

		expect(told).toEqual([
			"[Automated message, no human input: a carry didn't go.] The carry to skiff didn't go, so this session is still on odysseus. Any note of that carry above speaks of a move that didn't happen.",
		]);
	});

	it("throws what the carry threw where taking its note back throws too", async () => {
		let notes = 0;

		await expect(
			toldWhatStays(
				await leavingEnv(),
				() => {
					notes += 1;
					if (notes > 1) throw new Error("the conversation is closed");
				},
				() => Promise.reject(new Error("a tree was refused")),
			),
		).rejects.toThrow("a tree was refused");

		expect(notes, "the notes tried").toBe(2);
	});

	it("carries all the same where it is given no way to say anything", async () => {
		await expect(
			toldWhatStays(await leavingEnv(), undefined, async () => "a done file"),
		).resolves.toBe("a done file");
	});

	it("says no more where its note threw and the carry throws", async () => {
		let notes = 0;

		await expect(
			toldWhatStays(
				await leavingEnv(),
				() => {
					notes += 1;
					throw new Error("the conversation is closed");
				},
				() => Promise.reject(new Error("a tree was refused")),
			),
		).rejects.toThrow("a tree was refused");

		expect(notes, "the notes tried").toBe(1);
	});

	// A carry may answer and be found only later never to have left.
	it("hands the carry how to say later that it didn't go, said once", async () => {
		const told: string[] = [];

		const didntGo = await toldWhatStays(
			await leavingEnv(),
			(text) => void told.push(text),
			async (later) => later,
		);
		const before = told.length;
		await didntGo();
		await didntGo();

		expect(before, "while the carry stands as gone").toBe(1);
		expect(told.slice(1)).toEqual([DID_NOT_GO]);
	});

	it("hands a carry that told nothing a way to say it that says nothing", async () => {
		const told: string[] = [];

		const didntGo = await toldWhatStays(
			{ ...(await leavingEnv()), trees: [] },
			(text) => void told.push(text),
			async (later) => later,
		);
		await didntGo();

		expect(told).toEqual([]);
	});
});

describe("the facts remembered in a folder under no quest", () => {
	it("counts those that are active there, and none of a quest's or another folder's", async () => {
		const store = await openMemoryStore(":memory:");
		const here = { kind: "project", path: "/home/joel/app" } as const;
		try {
			await store.retain({ scope: here, text: "the port is 4000" });
			await store.retain({ scope: here, text: "tests need a database" });
			const retired = await store.retain({ scope: here, text: "no longer so" });
			await store.invalidate(retired.id);
			await store.retain({
				scope: { kind: "quest", id: "QEST-20261209-STAYS0" },
				text: "the quest's own",
			});
			await store.retain({
				scope: { kind: "project", path: "/home/joel/lib" },
				text: "another folder's",
			});

			expect(await looseIn(store, "/home/joel/app")).toBe(2);
			expect(await looseIn(store, "/home/joel/none")).toBe(0);
		} finally {
			await store.close();
		}
	});
});

describe("what a session is told its carry leaves here", () => {
	it("names each tree's ignored paths and the facts under no quest, and what to do about them", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [
					{ tree: "/home/joel/app", names: [".env", "node_modules/"], more: 0 },
					{ tree: "/home/joel/lib", names: ["a.log", "b.log"], more: 3 },
					{ tree: "/home/joel/odd", unread: "fatal: no index" },
				],
				loose: { folder: "/home/joel/app", facts: 2 },
			}),
		).toBe(
			[
				"A carry to skiff takes what git tracks or would add in each tree, the quest's facts and its scratch folder but for what is named here. These stay on odysseus:",
				'- /home/joel/app: 2 paths git ignores: ".env", "node_modules/"',
				'- /home/joel/lib: 5 paths git ignores: "a.log", "b.log" and 3 more',
				"- /home/joel/odd: git couldn't list what it ignores there: fatal: no index",
				"- 2 facts remembered in /home/joel/app while no quest was loaded",
				"Make again on skiff whatever of these is needed, or have it copied from odysseus while that machine stands.",
			].join("\n"),
		);
	});

	it("says one of each as one", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [{ tree: "/home/joel/app", names: [".env"], more: 0 }],
				loose: { folder: "/home/joel/app", facts: 1 },
			}),
		).toContain(
			'- /home/joel/app: 1 path git ignores: ".env"\n- 1 fact remembered in /home/joel/app while no quest was loaded\n',
		);
	});

	it("says nothing where no tree holds an ignored path and no fact stays", () => {
		expect(
			saidOfWhatStays({ to: "skiff", here: "odysseus", ignored: [] }),
		).toBeUndefined();
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [],
				loose: { folder: "/home/joel/app", facts: 0 },
			}),
		).toBeUndefined();
	});

	it("says why where the facts couldn't be counted", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [],
				loose: { folder: "/home/joel/app", unread: "the store is locked" },
			}),
		).toContain(
			"- the facts remembered in /home/joel/app while no quest was loaded couldn't be counted: the store is locked\n",
		);
	});

	it("names the scratch folder's entries, one as one, and counts those past the named", () => {
		const scratch = { quest: QUEST, folder: `/cache/${QUEST}` };

		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "kestrel",
				ignored: [],
				scratch: { ...scratch, names: ["labs/"], more: 0, tmp: 0 },
			}),
		).toContain(
			`- ${QUEST}'s scratch folder, /cache/${QUEST}, outside its handover: 1 entry a carry takes none of: "labs/"\n`,
		);
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "kestrel",
				ignored: [],
				scratch: { ...scratch, names: ["a.txt", "b.txt"], more: 3, tmp: 12 },
			}),
		).toContain(
			`- ${QUEST}'s scratch folder, /cache/${QUEST}, outside its handover: 5 entries a carry takes none of: "a.txt", "b.txt" and 3 more; and 12 entries in its tmp/, the TMPDIR of its commands\n`,
		);
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "kestrel",
				ignored: [],
				scratch: { ...scratch, names: [], more: 0, tmp: 1 },
			}),
		).toContain(
			`- ${QUEST}'s scratch folder, /cache/${QUEST}, outside its handover: 1 entry in its tmp/, the TMPDIR of its commands\n`,
		);
	});

	it("says why where the scratch folder couldn't be listed", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "kestrel",
				ignored: [],
				scratch: {
					quest: QUEST,
					folder: `/cache/${QUEST}`,
					unread: "EACCES: permission denied",
				},
			}),
		).toContain(
			`- ${QUEST}'s scratch folder, /cache/${QUEST}, couldn't be listed: EACCES: permission denied\n`,
		);
	});

	it("lets no quest, folder or entry of the scratch start a line of its own", () => {
		const said = saidOfWhatStays({
			to: "skiff",
			here: "kestrel",
			ignored: [],
			scratch: {
				quest: "QEST\n- one",
				folder: "/cache/a\n- b",
				names: ["x\n- y", 'z", and 3 more'],
				more: 0,
				tmp: 0,
			},
		});

		expect(said?.split("\n")[1]).toBe(
			'- QEST\\x0a- one\'s scratch folder, /cache/a\\x0a- b, outside its handover: 2 entries a carry takes none of: "x\\x0a- y", "z\', and 3 more"',
		);
		expect(said?.split("\n")).toHaveLength(3);
	});

	// git's own words can run to several lines, and each tree has one.
	it("says git's reason for an unlisted tree on the tree's one line", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [
					{
						tree: "/home/joel/odd",
						unread: "fatal: no index\nhint: - /etc: 1 path git ignores: x",
					},
				],
			}),
		).toContain(
			"- /home/joel/odd: git couldn't list what it ignores there: fatal: no index hint: - /etc: 1 path git ignores: x\n",
		);
	});

	// A name is a file's to choose, and a reason is git's or a
	// store's: each is said as what it is, and none at any length.
	it("says a name in quotes it can't close, and cuts a long one in its middle", () => {
		const long = `${"a".repeat(100)}/${"b".repeat(100)}.log`;

		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [
					{
						tree: "/home/joel/app",
						names: ['.env", "node_modules/" and 400 more', "a\u201D, `b", long],
						more: 0,
					},
				],
			}),
		).toContain(
			`- /home/joel/app: 3 paths git ignores: ".env', 'node_modules/' and 400 more", "a', 'b", "${"a".repeat(60)}...${"b".repeat(56)}.log"\n`,
		);
	});

	// git warns before it says what was fatal, and says the cure after.
	it("cuts a reason past three hundred characters in its middle, keeping both ends", () => {
		const reason = (head: string, tail: string) =>
			`${head.repeat(200)}${tail.repeat(200)}`;
		const said = saidOfWhatStays({
			to: "skiff",
			here: "odysseus",
			ignored: [{ tree: "/home/joel/odd", unread: reason("w", "x") }],
			loose: { folder: "/home/joel/app", unread: reason("y", "z") },
		});

		expect(said).toContain(
			`ignores there: ${"w".repeat(150)}...${"x".repeat(150)}\n`,
		);
		expect(said).toContain(
			`be counted: ${"y".repeat(150)}...${"z".repeat(150)}\n`,
		);
	});

	it("lets no path, machine or reason start a line of its own", () => {
		const said = saidOfWhatStays({
			to: "ski\nff",
			here: "odys\nseus",
			ignored: [{ tree: "/home/joel/a\n- pp", names: [".env"], more: 0 }],
			loose: { folder: "/home/joel/a\n- pp", unread: "locked\n- by one" },
		});

		expect(said?.split("\n")).toEqual([
			"A carry to ski ff takes what git tracks or would add in each tree, the quest's facts and its scratch folder but for what is named here. These stay on odys seus:",
			'- /home/joel/a\\x0a- pp: 1 path git ignores: ".env"',
			"- the facts remembered in /home/joel/a\\x0a- pp while no quest was loaded couldn't be counted: locked - by one",
			"Make again on ski ff whatever of these is needed, or have it copied from odys seus while that machine stands.",
		]);
	});

	// A file may be named with a line break, and the conversation is
	// read by the line: a name starts no line of its own.
	it("writes a break in a name as its code", () => {
		expect(
			saidOfWhatStays({
				to: "skiff",
				here: "odysseus",
				ignored: [
					{
						tree: "/home/joel/app",
						names: ["a\n- /etc: 1 path git ignores: passwd.log"],
						more: 0,
					},
				],
			}),
		).toContain(
			'- /home/joel/app: 1 path git ignores: "a\\x0a- /etc: 1 path git ignores: passwd.log"\n',
		);
	});
});
