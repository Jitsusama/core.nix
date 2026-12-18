/**
 * A machine asked what it would refuse of a session's trees before
 * the session quits where it runs, through real git. Two sessions
 * were carried on 18 December to a machine that refused a tree of
 * theirs once each had quit, and ran nowhere until one was brought
 * back; asked first, each would have been told while it still ran.
 */

import {
	chmodSync,
	copyFileSync,
	existsSync,
	mkdirSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import {
	type AskedTree,
	type Landing,
	landsRefusals,
} from "../../../../lib/internal/carry/lands.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import * as machines from "./support/machines.ts";
import { PLACE, roomOf } from "./support/room.ts";

const { bareOrigin, cloneAt, commit, exec, folder, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** The machine asked, as each refusal opens with it. */
const HERE = "osprey";

/** A commit no repository in a test holds. */
const UNHELD = "1".repeat(40);

/** The machine asked: a home, the work tool's trees in it and its records. */
function landing(more: Partial<Landing> = {}): Landing {
	const home = folder(made, "arriving");
	return {
		exec,
		home,
		trees: join(home, "trees"),
		records: join(folder(made, "state"), "cut"),
		machine: HERE,
		session: SESSION,
		handover: join(folder(made, "scratch"), QUEST, "handover", "kestrel"),
		runsHere: () => false,
		now: () => new Date("2026-12-18T05:00:00.000Z"),
		...more,
	};
}

/** A tree of `origin` standing at `place` in `here`'s home, on `topic` with one commit. */
async function standsAt(here: Landing, origin: string, ...place: string[]) {
	const tree = await cloneAt(origin, join(here.home, ...place));
	await git(tree, "checkout", "-q", "-b", "topic");
	const head = await commit(tree, "work.txt", "made here\n");
	return { tree, head };
}

/** A machine asked, an origin, and a tree of it standing at `~/src/app`. */
async function withApp(more: Partial<Landing> = {}) {
	const here = landing(more);
	const origin = await bareOrigin(made);
	return { here, origin, ...(await standsAt(here, origin, "src", "app")) };
}

/** A tree asked of at `path`, on `topic` at `head`. */
const asked = (
	path: string,
	origin: string,
	head = UNHELD,
	more: Partial<AskedTree> = {},
): AskedTree => ({ path, origin, branch: "topic", head, ...more });

/** A tree asked of at `~/src/app`. */
const app = (origin: string, head?: string, more?: Partial<AskedTree>) =>
	asked("~/src/app", origin, head, more);

/** What `here` would refuse of one tree asked of it. */
function asks(here: Landing, tree: AskedTree): Promise<string[]> {
	return landsRefusals(here, { from: "kestrel", trees: [tree] });
}

/** Writes the work tool's record that `session` holds the tree at `path`. */
function recorded(here: Landing, path: string, session: string): void {
	createTreeMemory(here.records).remember({
		identity: { key: "app", shareable: false },
		path,
		providerId: "git",
		sessions: [session],
	});
}

describe("a machine asked what it would refuse of a session's trees", () => {
	it("refuses nothing where nothing stands at the tree's place, and makes nothing there", async () => {
		const here = landing();

		const refusals = await asks(here, app(await bareOrigin(made)));

		expect(refusals).toEqual([]);
		expect(
			existsSync(join(here.home, "src", "app")),
			"nothing is made at the tree's place",
		).toBe(false);
	});

	it("refuses nothing of a tree that stands there as it would be carried", async () => {
		const { here, origin, head } = await withApp();

		expect(await asks(here, app(origin, head))).toEqual([]);
	});

	it("says a branch there holds commits the one to carry lacks, and moves nothing", async () => {
		const { here, origin, tree, head } = await withApp();
		const ahead = await commit(tree, "more.txt", "made here since\n");

		const refusals = await asks(here, app(origin, head));

		expect(refusals).toEqual([
			"osprey: ~/src/app holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(ahead);
	});

	it("says nothing of a branch there where the machine doesn't hold the commit to carry", async () => {
		const { here, origin } = await withApp();

		expect(await asks(here, app(origin))).toEqual([]);
	});

	it("says a tree there holds changes no commit has", async () => {
		const { here, origin, tree, head } = await withApp();
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		expect(await asks(here, app(origin, head))).toEqual([
			"osprey: ~/src/app holds a tree with changes no commit has, which an arrival never writes over: carry to another machine.",
		]);
	});

	it("says nothing of a changed tree at the commit to carry where the session's own tree is changed too", async () => {
		const { here, origin, tree, head } = await withApp();
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		const changed = app(origin, head, { uncommitted: true });

		expect(await asks(here, changed)).toEqual([]);
	});

	it("refuses nothing of a clean tree at the commit to carry where the session's own tree is changed", async () => {
		const { here, origin, head } = await withApp();
		const changed = app(origin, head, { uncommitted: true });

		expect(await asks(here, changed)).toEqual([]);
	});

	it("leaves git's own index as it found it, where a look by hand would write it anew", async () => {
		const { here, origin, tree, head } = await withApp();
		// Touched, not changed: a plain status would refresh the index.
		const later = new Date(Date.now() + 60_000);
		utimesSync(join(tree, "work.txt"), later, later);
		// Its bytes by their hash, which reading doesn't write the index for.
		const index = () => git(tree, "hash-object", join(".git", "index"));
		const before = await index();

		expect(await asks(here, app(origin, head))).toEqual([]);

		expect(await index(), "the index is as it was").toBe(before);
	});

	it("says what stands there is no git tree of its own", async () => {
		const here = landing();
		mkdirSync(join(here.home, "src", "app"), { recursive: true });
		writeFileSync(join(here.home, "src", "app", "notes.txt"), "notes\n");

		expect(await asks(here, app(await bareOrigin(made)))).toEqual([
			"osprey: ~/src/app holds something that is no git tree of its own: carry to another machine.",
		]);
	});

	it("says a tree there has another origin", async () => {
		const { here, head } = await withApp();

		expect(await asks(here, app(await bareOrigin(made), head))).toEqual([
			"osprey: ~/src/app holds a tree of another origin: carry to another machine.",
		]);
	});

	it("says its branch is checked out in a checkout that shares it, unless the tree is the session's own checkout", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		// Where a checkout of the origin is looked for: under its own name.
		const { head } = await standsAt(here, origin, "src", "origin");
		const tree = asked("~/trees/topic", origin, head);

		const shared = await asks(here, tree);
		const own = await asks(here, { ...tree, own: true });

		expect(shared).toEqual([
			"osprey: ~/trees/topic has its branch checked out in a checkout that shares it: carry to another machine.",
		]);
		expect(own).toEqual([]);
	});

	it("says the checkout it would be cut from holds its branch with commits the one to carry lacks", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { tree, head } = await standsAt(here, origin, "src", "origin");
		await commit(tree, "more.txt", "made here since\n");
		await git(tree, "checkout", "-q", "main");

		const refusals = await asks(here, asked("~/trees/topic", origin, head));

		expect(refusals).toEqual([
			"osprey: ~/trees/topic holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
		]);
		expect(
			existsSync(join(here.trees, "topic")),
			"no tree is cut to look",
		).toBe(false);
	});

	it("says a name git would read as an option or a program", async () => {
		const here = landing();
		const origin = await bareOrigin(made);

		const option = await asks(here, { ...app(origin), branch: "-topic" });
		const program = await asks(here, app("ext::sh -c id"));

		const said =
			"osprey: ~/src/app names what git would read as an option or a program: rename its branch, or point its origin at an address git reaches itself.";
		expect(option).toEqual([said]);
		expect(program).toEqual([said]);
	});

	it("says a place no machine puts a carried tree", async () => {
		const here = landing();
		const tree = asked("~/elsewhere/app", await bareOrigin(made));

		expect(await asks(here, tree)).toEqual([
			"osprey: ~/elsewhere/app is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
		]);
	});

	it("says each tree it would refuse and none it wouldn't, in the order asked", async () => {
		const here = landing();
		const origin = await bareOrigin(made);

		const refusals = await landsRefusals(here, {
			from: "kestrel",
			trees: ["~/elsewhere/one", "~/src/two", "~/elsewhere/three"].map((path) =>
				asked(path, origin),
			),
		});

		expect(refusals.map((one) => one.split(" ")[1])).toEqual([
			"~/elsewhere/one",
			"~/elsewhere/three",
		]);
	});

	it("keeps each refusal under 240 bytes, however long the tree's place, with its end and its way whole", async () => {
		const here = landing();
		const deep = ["src", "a".repeat(90), "b".repeat(90), "the-tree"];
		mkdirSync(join(here.home, ...deep), { recursive: true });
		const tree = asked(`~/${deep.join("/")}`, await bareOrigin(made));

		const [refusal] = await asks(here, tree);

		expect(Buffer.byteLength(refusal ?? "")).toBeLessThan(240);
		expect(refusal).toMatch(
			/^osprey: …a+\/b+\/the-tree holds something that is no git tree of its own: carry to another machine\.$/,
		);
	});

	describe("of a tree whose settings a fenced command can write", () => {
		/**
		 * A clone of its own where the work tool cuts trees, which no
		 * fence guards, changed since its commit, and a program that
		 * leaves a mark where it ran.
		 */
		async function unguarded() {
			const here = landing();
			const origin = await bareOrigin(made);
			const { tree, head } = await standsAt(here, origin, "trees", "app");
			writeFileSync(join(tree, "work.txt"), "changed since\n");
			const mark = join(folder(made, "ran"), "mark");
			const program = join(folder(made, "planted"), "program");
			writeFileSync(program, `#!/bin/sh\necho ran > '${mark}'\ncat\n`);
			chmodSync(program, 0o755);
			return {
				here,
				tree,
				mark,
				program,
				ask: asked("~/trees/app", origin, head),
			};
		}

		const CHANGED =
			"osprey: ~/trees/app holds a tree with changes no commit has, which an arrival never writes over: carry to another machine.";

		it("starts no filesystem monitor the tree's settings name", async () => {
			const { here, tree, mark, program, ask } = await unguarded();
			await git(tree, "config", "core.fsmonitor", program);

			expect(await asks(here, ask)).toEqual([CHANGED]);
			expect(existsSync(mark), "the planted program never ran").toBe(false);
		});

		it("runs no hook of the tree's", async () => {
			const { here, tree, mark, program, ask } = await unguarded();
			const hooks = join(tree, ".git", "hooks");
			mkdirSync(hooks, { recursive: true });
			for (const hook of ["post-index-change", "reference-transaction"]) {
				copyFileSync(program, join(hooks, hook));
				chmodSync(join(hooks, hook), 0o755);
			}

			expect(await asks(here, ask)).toEqual([CHANGED]);
			expect(existsSync(mark), "the planted program never ran").toBe(false);
		});

		it("reads nothing of a tree whose settings name a filter, and says nothing of it", async () => {
			const { here, tree, mark, program, ask } = await unguarded();
			await git(tree, "config", "filter.planted.clean", program);
			writeFileSync(join(tree, ".gitattributes"), "* filter=planted\n");

			expect(await asks(here, ask)).toEqual([]);
			expect(existsSync(mark), "the planted program never ran").toBe(false);
		});
	});

	describe("on a machine that keeps more than one realm", () => {
		it("says nothing of a tree the work tool's records don't name the session on", async () => {
			const { here, tree, head } = await withApp({ manyRealms: true });
			recorded(here, tree, "another");

			expect(await asks(here, app(await bareOrigin(made), head))).toEqual([]);
		});

		it("says what it would refuse of a tree the records name the session on", async () => {
			const { here, tree, head } = await withApp({ manyRealms: true });
			recorded(here, tree, SESSION);

			expect(await asks(here, app(await bareOrigin(made), head))).toEqual([
				"osprey: ~/src/app holds a tree of another origin: carry to another machine.",
			]);
		});

		it("says nothing of a checkout that shares the tree's branch, and still what the place alone tells", async () => {
			const here = landing({ manyRealms: true });
			const origin = await bareOrigin(made);
			const { head } = await standsAt(here, origin, "src", "origin");

			const refusals = await landsRefusals(here, {
				from: "kestrel",
				trees: [
					asked("~/trees/topic", origin, head),
					asked("~/elsewhere/app", origin),
				],
			});

			expect(refusals).toEqual([
				"osprey: ~/elsewhere/app is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
			]);
		});
	});

	describe("for a session that runs in a fence", () => {
		const fenced = (strict: boolean): Partial<Landing> => ({
			fenceFor: () => ({ at: async () => undefined, strict }),
		});

		it("says a place among the checkouts a fence guards where nothing stands", async () => {
			const here = landing(fenced(false));

			const refusals = await landsRefusals(here, {
				from: "kestrel",
				fence: "fence",
				trees: [app(await bareOrigin(made))],
			});

			expect(refusals).toEqual([
				"osprey: ~/src/app lies among the checkouts a fence guards, where none is made for a fenced session: carry to a machine that has it.",
			]);
		});

		it("says a tree that would be a clone for a strict fence", async () => {
			const here = landing(fenced(true));

			const refusals = await landsRefusals(here, {
				from: "kestrel",
				fence: "strict",
				trees: [asked("~/trees/topic", await bareOrigin(made))],
			});

			expect(refusals).toEqual([
				"osprey: ~/trees/topic would be a clone, which a strict fence runs no git in: carry to a room, or to a machine with a guarded checkout of its origin.",
			]);
		});
	});

	describe("on a room, of a tree placed in the trees its sessions share", () => {
		/** A tree's place in a room's shared trees, as a done file says it. */
		const SHARED = `~/${PLACE.join("/")}`;

		/** A room, the machine asked on it, and an origin its store holds. */
		async function onRoom() {
			const origin = await bareOrigin(made);
			const room = await roomOf(made, origin);
			const here = landing({
				home: room.home,
				trees: join(room.home, "trees"),
				room,
			});
			return { origin, room, here };
		}

		it("refuses nothing where nothing stands there, and makes no folder of the room's", async () => {
			const { origin, room, here } = await onRoom();

			expect(await asks(here, asked(SHARED, origin))).toEqual([]);
			expect(existsSync(room.making), "no folder to make trees in").toBe(false);
			expect(existsSync(room.aside), "no folder to put trees aside in").toBe(
				false,
			);
		});

		it("refuses nothing of a tree that stands there as it would be carried", async () => {
			const { origin, here } = await onRoom();
			const { head } = await standsAt(here, origin, ...PLACE);

			expect(await asks(here, asked(SHARED, origin, head))).toEqual([]);
		});

		it("says a tree there that no record makes the session's own to put aside", async () => {
			const { origin, room, here } = await onRoom();
			await standsAt(here, origin, ...PLACE);

			expect(await asks(here, asked(SHARED, origin))).toEqual([
				`osprey: ${SHARED} holds a tree that isn't this session's own to put aside: carry to another machine.`,
			]);
			expect(existsSync(room.aside), "nothing is put aside to look").toBe(
				false,
			);
		});

		it("says a tree there of another origin", async () => {
			const { origin, here } = await onRoom();
			await standsAt(here, await bareOrigin(made), ...PLACE);

			expect(await asks(here, asked(SHARED, origin))).toEqual([
				`osprey: ${SHARED} holds something that isn't the tree to carry, which a room's arrival never writes into: carry to another machine.`,
			]);
		});
	});
});
