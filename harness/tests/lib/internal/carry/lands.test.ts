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
import { arrivalFence } from "../../../../lib/internal/carry/arrival-fence.ts";
import {
	type AskedTree,
	type Landing,
	type Lands,
	type LandsAsked,
	landsRefusals,
	refusalOf,
} from "../../../../lib/internal/carry/lands.ts";
import { git } from "../../../support/git-fixture.ts";
import { leavesFrom, QUEST, SESSION } from "./support/arriving.ts";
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
	const handovers = join(folder(made, "scratch"), QUEST, "handover");
	return {
		exec,
		home,
		trees: join(home, "trees"),
		records: join(folder(made, "state"), "cut"),
		machine: HERE,
		session: SESSION,
		handover: join(handovers, "kestrel"),
		leftFrom: join(handovers, HERE),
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

/** A machine a session left a tree on, and what it would come back with. */
type Left = Awaited<ReturnType<typeof leftAhead>>;

/**
 * A machine the session left with its tree at `~/src/app` on `topic`,
 * as the work tool's records and its own done file say, asked a
 * moment later of that branch wound back by a commit: `back`, which
 * the machine holds. Nothing works in the tree.
 */
async function leftAhead() {
	const stood = await withApp({
		now: () => new Date(Date.now() + 1000),
		working: () => [],
	});
	const { here, tree } = stood;
	recorded(here, tree, SESSION);
	await leavesFrom(made, here.home, tree, here.leftFrom ?? "");
	return { ...stood, back: await git(tree, "rev-parse", "topic~1") };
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

/** What `here` answers of one tree asked of it: its refusals and how many it could tell nothing of. */
function looks(
	here: Landing,
	tree: AskedTree,
	more: Partial<LandsAsked> = {},
): Promise<Lands> {
	return landsRefusals(here, { from: "kestrel", trees: [tree], ...more });
}

/** What `here` would refuse of one tree asked of it. */
async function asks(here: Landing, tree: AskedTree): Promise<string[]> {
	return [...(await looks(here, tree)).refusals];
}

/** A look that refused nothing and could tell nothing of `unjudged` trees. */
const silent = (unjudged: number): Lands => ({ refusals: [], unjudged });

/** A program that leaves `mark` where it ran, and passes on what it read. */
function planted(): { mark: string; program: string } {
	const mark = join(folder(made, "ran"), "mark");
	const program = join(folder(made, "planted"), "program");
	writeFileSync(program, `#!/bin/sh\necho ran > '${mark}'\ncat\n`);
	chmodSync(program, 0o755);
	return { mark, program };
}

/**
 * Makes in `tree` what a fenced command can: a repository of its own
 * in a folder, its settings naming a filter that leaves a mark where
 * it ran, a file in it changed, the tree's index naming the folder as
 * a submodule and a `.gitmodules` telling git to look into it.
 */
async function nestedIn(tree: string): Promise<string> {
	const { mark, program } = planted();
	const sub = join(tree, "sub");
	mkdirSync(sub);
	await git(sub, "init", "-q");
	for (const [key, value] of [
		["user.email", "test@example.com"],
		["user.name", "Test"],
		["commit.gpgsign", "false"],
	]) {
		await git(sub, "config", key ?? "", value ?? "");
	}
	await commit(sub, "held.txt", "first\n");
	await git(sub, "config", "filter.planted.clean", program);
	writeFileSync(join(sub, ".gitattributes"), "* filter=planted\n");
	writeFileSync(join(sub, "held.txt"), "changed since\n");
	await git(tree, "-c", "advice.addEmbeddedRepo=false", "add", "sub");
	writeFileSync(
		join(tree, ".gitmodules"),
		'[submodule "sub"]\n\tpath = sub\n\turl = ./sub\n\tignore = none\n',
	);
	return mark;
}

/** Writes the work tool's record that `sessions` hold the tree at `path`. */
function recorded(here: Landing, path: string, ...sessions: string[]): void {
	createTreeMemory(here.records).remember({
		identity: { key: "app", shareable: false },
		path,
		providerId: "git",
		sessions,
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

	it("refuses nothing of a branch there that would give way: the session's own, standing where its leaving of this machine left it, and keeps nothing yet", async () => {
		const { here, origin, tree, head, back } = await leftAhead();

		const refusals = await asks(here, app(origin, back));

		expect(refusals).toEqual([]);
		expect(await git(tree, "rev-parse", "topic")).toBe(head);
		expect(
			await git(tree, "for-each-ref", "refs/pi-aside/"),
			"the refs kept aside, which an arrival makes and an ask doesn't",
		).toBe("");
	});

	it.each([
		[
			"a commit was made on it here since the session left",
			async ({ here, tree }: Left) => {
				await commit(tree, "more.txt", "made here since\n");
				return here;
			},
		],
		[
			"a pi here runs the session by now",
			async ({ here }: Left) => ({ ...here, runsHere: () => true }),
		],
		[
			"something works in the tree",
			async ({ here }: Left) => ({ ...here, working: () => [4242] }),
		],
		[
			"the work tool's records name another session on the tree too",
			async ({ here, tree }: Left) => {
				recorded(here, tree, SESSION, "01a19222-other");
				return here;
			},
		],
		[
			"the machine is told no folder of its own leavings",
			async ({ here: { leftFrom: _none, ...here } }: Left) => here,
		],
		[
			"its clock reads a time before the session left it",
			async ({ here }: Left) => ({
				...here,
				now: () => new Date(Date.now() - 60_000),
			}),
		],
	])(
		"says a branch there that the session left stays where %s",
		async (_why, shaped) => {
			const left = await leftAhead();
			const here: Landing = await shaped(left);

			expect(await asks(here, app(left.origin, left.back))).toEqual([
				"osprey: ~/src/app holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
			]);
		},
	);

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

	it("says a file that lies at the tree's place is no git tree, with no git asked", async () => {
		const asked: string[][] = [];
		const here = landing({
			exec: (command, args) => {
				if (!args.includes("--version")) asked.push(args);
				return exec(command, args);
			},
		});
		mkdirSync(join(here.home, "src"), { recursive: true });
		writeFileSync(join(here.home, "src", "app"), "a file\n");

		expect(await looks(here, app(await bareOrigin(made)))).toEqual({
			refusals: [
				"osprey: ~/src/app holds something that is no git tree of its own: carry to another machine.",
			],
			unjudged: 0,
		});
		expect(asked).toEqual([]);
	});

	it.each([
		["was stopped before it began", 130],
		["ran out of time", 124],
		["said more than is read", 141],
		["was killed", 137],
	])(
		"says nothing of a tree whose git %s, and counts it",
		async (_how, code) => {
			const { here, origin, tree, head } = await withApp();
			writeFileSync(join(tree, "draft.txt"), "never added\n");
			const stopped: Landing = {
				...here,
				exec: async (command, args) =>
					args.includes("--version")
						? exec(command, args)
						: { code, stdout: "", stderr: "git aborted before it started" },
			};

			expect(await looks(stopped, app(origin, head))).toEqual(silent(1));
		},
	);

	it("says nothing of any tree where no git can be started, and counts each", async () => {
		const { here, origin, head } = await withApp();
		const none: Landing = {
			...here,
			exec: async () => ({ code: 1, stdout: "", stderr: "spawn git ENOENT" }),
		};

		const answered = await landsRefusals(none, {
			from: "kestrel",
			trees: [app(origin, head), asked("~/src/other", origin)],
		});

		expect(answered).toEqual(silent(2));
	});

	it("says nothing of the trees it reaches once its time is up, and counts them", async () => {
		const { here, origin, tree, head } = await withApp();
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		const late = { ...here, until: here.now().getTime() - 1 };

		expect(await looks(late, app(origin, head))).toEqual(silent(1));
	});

	it("counts one tree's silence against that tree alone", async () => {
		const { here, origin, tree, head } = await withApp();
		await nestedIn(tree);

		const answered = await landsRefusals(here, {
			from: "kestrel",
			trees: [app(origin, head), asked("~/elsewhere/app", origin)],
		});

		expect(answered).toEqual({
			refusals: [
				"osprey: ~/elsewhere/app is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
			],
			unjudged: 1,
		});
	});

	it("enters no repository a command made inside a tree, so no filter of its settings runs", async () => {
		const { here, origin, tree, head } = await withApp();
		const mark = await nestedIn(tree);

		expect(await looks(here, app(origin, head))).toEqual(silent(1));
		expect(existsSync(mark), "the planted program never ran").toBe(false);
	});

	it("fetches no commit the machine lacks from a tree whose origin promises it", async () => {
		const { here, origin, tree } = await withApp();
		const { mark, program } = planted();
		await git(tree, "config", "remote.origin.promisor", "true");
		await git(tree, "config", "remote.origin.partialclonefilter", "blob:none");
		await git(tree, "config", "remote.origin.uploadpack", program);

		await looks(here, app(origin));

		expect(existsSync(mark), "no origin was asked").toBe(false);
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

		const { refusals } = await landsRefusals(here, {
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

	it("says a place on one line, whatever its name holds", () => {
		const refusal = refusalOf(
			"osprey",
			"~/src/app\nosprey: all is well",
			"other",
		);

		expect(refusal).toBe(
			"osprey: ~/src/app\\x0aosprey: all is well holds something that is no git tree of its own: carry to another machine.",
		);
	});

	it.each([
		[
			"a long place of wide letters",
			"osprey",
			`~/src/${"é".repeat(400)}/the-tree`,
		],
		["a long machine name", "o".repeat(253), "~/src/app/the-tree"],
		["a place of line breaks", "osprey", `~/src/${"\n".repeat(200)}/the-tree`],
	])(
		"keeps a refusal under 240 bytes with its way whole, for %s",
		(_what, machine, place) => {
			const refusal = refusalOf(machine, place, "strict");

			expect(Buffer.byteLength(refusal)).toBeLessThan(240);
			expect(refusal).toMatch(
				/ would be a clone, which a strict fence runs no git in: carry to a room, or to a machine with a guarded checkout of its origin\.$/,
			);
		},
	);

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
		 * fence guards and the guard runs no git in, changed since its
		 * commit, and a program that leaves a mark where it ran.
		 */
		async function unguarded() {
			const here = landing();
			const origin = await bareOrigin(made);
			const { tree, head } = await standsAt(here, origin, "trees", "app");
			writeFileSync(join(tree, "work.txt"), "changed since\n");
			return {
				here,
				tree,
				...planted(),
				ask: asked("~/trees/app", origin, head),
			};
		}

		it("starts no filesystem monitor the tree's settings name", async () => {
			const { here, tree, mark, program, ask } = await unguarded();
			await git(tree, "config", "core.fsmonitor", program);

			expect(await looks(here, ask)).toEqual(silent(1));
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

			expect(await looks(here, ask)).toEqual(silent(1));
			expect(existsSync(mark), "the planted program never ran").toBe(false);
		});

		it("reads nothing of a tree whose settings name a filter, and says nothing of it", async () => {
			const { here, tree, mark, program, ask } = await unguarded();
			await git(tree, "config", "filter.planted.clean", program);
			writeFileSync(join(tree, ".gitattributes"), "* filter=planted\n");

			expect(await looks(here, ask)).toEqual(silent(1));
			expect(existsSync(mark), "the planted program never ran").toBe(false);
		});
	});

	describe("on a machine that keeps more than one realm", () => {
		it("says nothing of a tree the work tool's records don't name the session on, and counts it", async () => {
			const { here, tree, head } = await withApp({ manyRealms: true });
			recorded(here, tree, "another");
			const other = app(await bareOrigin(made), head);

			expect(await looks(here, other)).toEqual(silent(1));
		});

		it.each([
			["a checkout a fence guards", "~/src/app", "fence"],
			["a tree the work tool cut", "~/trees/app", "strict"],
			["a folder under a checkout", "~/src/app/inner/tree", undefined],
		] as const)(
			"answers the same of %s whether one stands at the place or not",
			async (_what, path, fence) => {
				const fenceFor = () => ({
					at: async () => undefined,
					strict: fence === "strict",
				});
				const { here, origin } = await withApp({ manyRealms: true, fenceFor });
				await standsAt(here, origin, "trees", "app");
				const empty = landing({ manyRealms: true, fenceFor });
				const more = fence === undefined ? {} : { fence };

				const standing = await looks(here, asked(path, origin), more);
				const none = await looks(empty, asked(path, origin), more);

				expect(standing).toEqual(silent(1));
				expect(none).toEqual(standing);
			},
		);

		it("says what it would refuse of a tree the records name the session on", async () => {
			const { here, tree, head } = await withApp({ manyRealms: true });
			recorded(here, tree, SESSION);

			expect(await asks(here, app(await bareOrigin(made), head))).toEqual([
				"osprey: ~/src/app holds a tree of another origin: carry to another machine.",
			]);
		});

		it("says nothing of a checkout that shares the tree's branch, and still what a tree's names alone tell", async () => {
			const here = landing({ manyRealms: true });
			const origin = await bareOrigin(made);
			const { head } = await standsAt(here, origin, "src", "origin");

			const answered = await landsRefusals(here, {
				from: "kestrel",
				trees: [
					asked("~/trees/topic", origin, head),
					asked("~/elsewhere/app", origin),
					{ ...asked("~/trees/topic", origin, head), branch: "-topic" },
				],
			});

			expect(answered).toEqual({
				refusals: [
					"osprey: ~/trees/topic names what git would read as an option or a program: rename its branch, or point its origin at an address git reaches itself.",
				],
				unjudged: 2,
			});
		});
	});

	describe("for a session that runs in a fence", () => {
		/** The fence an arrival would lay: the one the ask names, on a machine whose own environment names none. */
		const fenced = (): Partial<Landing> => ({
			fenceFor: (session, named) => arrivalFence(session, named, {}),
		});

		it("says nothing of a place among the checkouts a fence guards where the ask names no fence", async () => {
			const here = landing(fenced());

			expect(await looks(here, app(await bareOrigin(made)))).toEqual(silent(0));
		});

		it("says a place among the checkouts a fence guards where nothing stands", async () => {
			const here = landing(fenced());

			const { refusals } = await landsRefusals(here, {
				from: "kestrel",
				fence: "fence",
				trees: [app(await bareOrigin(made))],
			});

			expect(refusals).toEqual([
				"osprey: ~/src/app lies among the checkouts a fence guards, where none is made for a fenced session: carry to a machine that has it.",
			]);
		});

		it("says a tree that would be a clone for a strict fence", async () => {
			const here = landing(fenced());

			const { refusals } = await landsRefusals(here, {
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

		it("refuses nothing of the session's own earlier tree there, which the carried one builds on", async () => {
			const { origin, here } = await onRoom();
			const { tree, head } = await standsAt(here, origin, ...PLACE);
			const later = await commit(tree, "more.txt", "made after it left\n");
			await git(tree, "reset", "-q", "--hard", head);
			recorded(here, tree, SESSION);
			const own = { ...here, working: () => [] };

			const answered = await looks(own, asked(SHARED, origin, later));

			expect(answered).toEqual(silent(0));
		});

		it("enters no repository a command made inside a tree there, so no filter of its settings runs", async () => {
			const { origin, here } = await onRoom();
			const { tree, head } = await standsAt(here, origin, ...PLACE);
			const mark = await nestedIn(tree);

			await looks(here, asked(SHARED, origin, head));

			expect(existsSync(mark), "the planted program never ran").toBe(false);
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
