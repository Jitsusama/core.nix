/**
 * A machine asked what it would refuse of a session's trees before
 * the session quits where it runs, through real git. Two sessions
 * were carried on 18 December to a machine that refused a tree of
 * theirs once each had quit, and ran nowhere until one was brought
 * back; asked first, each would have been told while it still ran.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type AskedTree,
	type Landing,
	landsRefusals,
} from "../../../../lib/internal/carry/lands.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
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

/** What `here` would refuse of one tree asked of it. */
function asks(here: Landing, tree: AskedTree): Promise<string[]> {
	return landsRefusals(here, { from: "kestrel", trees: [tree] });
}

describe("a machine asked what it would refuse of a session's trees", () => {
	it("refuses nothing where nothing stands at the tree's place, and makes nothing there", async () => {
		const here = landing();
		const origin = await bareOrigin(made);

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head: UNHELD,
		});

		expect(refusals).toEqual([]);
		expect(
			existsSync(join(here.home, "src", "app")),
			"nothing is made at the tree's place",
		).toBe(false);
	});

	it("refuses nothing of a tree that stands there as it would be carried", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { head } = await standsAt(here, origin, "src", "app");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
		});

		expect(refusals).toEqual([]);
	});

	it("says a branch there holds commits the one to carry lacks, and moves nothing", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { tree, head } = await standsAt(here, origin, "src", "app");
		const ahead = await commit(tree, "more.txt", "made here since\n");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
		});

		expect(refusals).toEqual([
			"osprey: ~/src/app holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(ahead);
	});

	it("says nothing of a branch there where the machine doesn't hold the commit to carry", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		await standsAt(here, origin, "src", "app");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head: UNHELD,
		});

		expect(refusals).toEqual([]);
	});

	it("says a tree there holds changes no commit has", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { tree, head } = await standsAt(here, origin, "src", "app");
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
		});

		expect(refusals).toEqual([
			"osprey: ~/src/app holds a tree with changes no commit has, which an arrival never writes over: carry to another machine.",
		]);
	});

	it("says nothing of a changed tree at the commit to carry where the session's own tree is changed too", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { tree, head } = await standsAt(here, origin, "src", "app");
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
			uncommitted: true,
		});

		expect(refusals).toEqual([]);
	});

	it("refuses nothing of a clean tree at the commit to carry where the session's own tree is changed", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { head } = await standsAt(here, origin, "src", "app");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
			uncommitted: true,
		});

		expect(refusals).toEqual([]);
	});

	it("says what stands there is no git tree of its own", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		mkdirSync(join(here.home, "src", "app"), { recursive: true });
		writeFileSync(join(here.home, "src", "app", "notes.txt"), "notes\n");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head: UNHELD,
		});

		expect(refusals).toEqual([
			"osprey: ~/src/app holds something that is no git tree of its own: carry to another machine.",
		]);
	});

	it("says a tree there has another origin", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const { head } = await standsAt(here, await bareOrigin(made), "src", "app");

		const refusals = await asks(here, {
			path: "~/src/app",
			origin,
			branch: "topic",
			head,
		});

		expect(refusals).toEqual([
			"osprey: ~/src/app holds a tree of another origin: carry to another machine.",
		]);
	});

	it("says its branch is checked out in a checkout that shares it, unless the tree is the session's own checkout", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		// Where a checkout of the origin is looked for: under its own name.
		const { head } = await standsAt(here, origin, "src", "origin");
		const tree = { path: "~/trees/topic", origin, branch: "topic", head };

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

		const refusals = await asks(here, {
			path: "~/trees/topic",
			origin,
			branch: "topic",
			head,
		});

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
		const tree = { path: "~/src/app", branch: "topic", head: UNHELD };

		const option = await asks(here, { ...tree, origin, branch: "-topic" });
		const program = await asks(here, { ...tree, origin: "ext::sh -c id" });

		const said =
			"osprey: ~/src/app names what git would read as an option or a program: rename its branch, or point its origin at an address git reaches itself.";
		expect(option).toEqual([said]);
		expect(program).toEqual([said]);
	});

	it("says a place no machine puts a carried tree", async () => {
		const here = landing();
		const origin = await bareOrigin(made);

		const refusals = await asks(here, {
			path: "~/elsewhere/app",
			origin,
			branch: "topic",
			head: UNHELD,
		});

		expect(refusals).toEqual([
			"osprey: ~/elsewhere/app is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
		]);
	});

	it("says each tree it would refuse and none it wouldn't, in the order asked", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const tree = { origin, branch: "topic", head: UNHELD };

		const refusals = await landsRefusals(here, {
			from: "kestrel",
			trees: [
				{ ...tree, path: "~/elsewhere/one" },
				{ ...tree, path: "~/src/two" },
				{ ...tree, path: "~/elsewhere/three" },
			],
		});

		expect(refusals.map((one) => one.split(" ")[1])).toEqual([
			"~/elsewhere/one",
			"~/elsewhere/three",
		]);
	});

	it("keeps each refusal under 240 bytes, however long the tree's place, with its end and its way whole", async () => {
		const here = landing();
		const origin = await bareOrigin(made);
		const deep = ["src", "a".repeat(90), "b".repeat(90), "the-tree"];
		mkdirSync(join(here.home, ...deep), { recursive: true });

		const [refusal] = await asks(here, {
			path: `~/${deep.join("/")}`,
			origin,
			branch: "topic",
			head: UNHELD,
		});

		expect(Buffer.byteLength(refusal ?? "")).toBeLessThan(240);
		expect(refusal).toMatch(
			/^osprey: …a+\/b+\/the-tree holds something that is no git tree of its own: carry to another machine\.$/,
		);
	});

	describe("for a session that runs in a fence", () => {
		const fenced = (strict: boolean): Partial<Landing> => ({
			fenceFor: () => ({ at: async () => undefined, strict }),
		});

		it("says a place among the checkouts a fence guards where nothing stands", async () => {
			const here = landing(fenced(false));
			const origin = await bareOrigin(made);

			const refusals = await landsRefusals(here, {
				from: "kestrel",
				fence: "fence",
				trees: [{ path: "~/src/app", origin, branch: "topic", head: UNHELD }],
			});

			expect(refusals).toEqual([
				"osprey: ~/src/app lies among the checkouts a fence guards, where none is made for a fenced session: carry to a machine that has it.",
			]);
		});

		it("says a tree that would be a clone for a strict fence", async () => {
			const here = landing(fenced(true));
			const origin = await bareOrigin(made);

			const refusals = await landsRefusals(here, {
				from: "kestrel",
				fence: "strict",
				trees: [
					{ path: "~/trees/topic", origin, branch: "topic", head: UNHELD },
				],
			});

			expect(refusals).toEqual([
				"osprey: ~/trees/topic would be a clone, which a strict fence runs no git in: carry to a room, or to a machine with a guarded checkout of its origin.",
			]);
		});
	});

	describe("on a room, of a tree placed in the trees its sessions share", () => {
		/** A room, the machine asked on it, and a tree's place in its shared trees. */
		async function onRoom() {
			const origin = await bareOrigin(made);
			const room = await roomOf(made, origin);
			const here = landing({
				home: room.home,
				trees: join(room.home, "trees"),
				room,
			});
			return { origin, room, here, path: "~/world/trees/app/src" };
		}

		it("refuses nothing where nothing stands there, and makes no folder of the room's", async () => {
			const { origin, room, here, path } = await onRoom();

			const refusals = await asks(here, {
				path,
				origin,
				branch: "topic",
				head: UNHELD,
			});

			expect(refusals).toEqual([]);
			expect(existsSync(room.making), "no folder to make trees in").toBe(false);
			expect(existsSync(room.aside), "no folder to put trees aside in").toBe(
				false,
			);
		});

		it("refuses nothing of a tree that stands there as it would be carried", async () => {
			const { origin, here, path } = await onRoom();
			const { head } = await standsAt(
				here,
				origin,
				"world",
				"trees",
				"app",
				"src",
			);

			const refusals = await asks(here, {
				path,
				origin,
				branch: "topic",
				head,
			});

			expect(refusals).toEqual([]);
		});

		it("says a tree there that no record makes the session's own to put aside", async () => {
			const { origin, room, here, path } = await onRoom();
			await standsAt(here, origin, "world", "trees", "app", "src");

			const refusals = await asks(here, {
				path,
				origin,
				branch: "topic",
				head: UNHELD,
			});

			expect(refusals).toEqual([
				"osprey: ~/world/trees/app/src holds a tree that isn't this session's own to put aside: carry to another machine.",
			]);
			expect(existsSync(room.aside), "nothing is put aside to look").toBe(
				false,
			);
		});

		it("says a tree there of another origin", async () => {
			const { origin, here, path } = await onRoom();
			await standsAt(
				here,
				await bareOrigin(made),
				"world",
				"trees",
				"app",
				"src",
			);

			const refusals = await asks(here, {
				path,
				origin,
				branch: "topic",
				head: UNHELD,
			});

			expect(refusals).toEqual([
				"osprey: ~/world/trees/app/src holds something that isn't the tree to carry, which a room's arrival never writes into: carry to another machine.",
			]);
		});
	});
});
