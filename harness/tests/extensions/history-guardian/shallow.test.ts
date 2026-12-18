/**
 * A request for shallow history, as a session's bash meets the
 * history guards: the extension as it ships, a repository with a
 * linked tree, a clone that keeps none, and a temporary folder of
 * the session's own with repositories made in it.
 */

import {
	cpSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { refusedIn as refused, runIn } from "./guarded.ts";

/** A repository outside the session's temporary folder that keeps a linked tree. */
let store: string;
/** That linked tree. */
let tree: string;
/** A clone outside the temporary folder that keeps no linked trees. */
let lone: string;
/** The session's temporary folder. */
let scratch: string;

beforeAll(async () => {
	store = await freshRepo("shallow-store");
	tree = `${store}-tree`;
	await git(store, "worktree", "add", "-q", "-b", "topic", tree);
	lone = await freshRepo("shallow-lone");
	scratch = realpathSync(mkdtempSync(join(tmpdir(), "shallow-scratch-")));
	// A repository of the session's own, keeping no linked trees.
	cpSync(lone, join(scratch, "own"), { recursive: true });
	// One there that keeps a linked tree, and that tree.
	cpSync(lone, join(scratch, "kept"), { recursive: true });
	await git(
		join(scratch, "kept"),
		"worktree",
		"add",
		"-q",
		"-b",
		"side",
		join(scratch, "kept-tree"),
	);
	// A tree there of the repository outside, and a link out to the clone.
	await git(
		store,
		"worktree",
		"add",
		"-q",
		"-b",
		"lent",
		join(scratch, "lent"),
	);
	symlinkSync(lone, join(scratch, "link"));
});

afterAll(async () => {
	rmSync(scratch, { recursive: true, force: true });
	rmSync(tree, { recursive: true, force: true });
	await disposeRepo(store);
	await disposeRepo(lone);
});

beforeEach(() => {
	restoreSessionModes({});
	vi.stubEnv("PI_SANDBOX", "off");
	vi.stubEnv("TMPDIR", scratch);
});
afterEach(() => {
	vi.unstubAllEnvs();
});

/** What every refusal of a shallow request says first. */
const CUTS = "A shallow fetch hides older commits from every worktree";

describe("the history a fetch leaves for every tree", () => {
	it.each([
		". $TMPDIR/env; cd $C; git fetch -q --depth 400 origin main 2>/dev/null; git log -1",
		"git fetch -q --depth 400 origin main",
		'git -C "$tree" fetch --depth=1 origin main',
		"timeout 30 git fetch --shallow-since=yesterday",
		"git fetch origin --shallow-exclude old",
		"git pull --update-shallow",
		"git submodule update --init --depth 1",
		"(git fetch --depth=2 origin main)",
		"git fetch-pack --depth=2 origin main",
		"git fetch --deepen 5",
		"git clone --depth=1 origin scratch",
		"git clone --shallow-submodules origin scratch",
		"git -c protocol.version=2 fetch '--depth=1' origin main",
	])("refuses the whole line twice without asking: %s", async (command) => {
		const first = await refused(command, tree);
		expect(first).toContain(CUTS);
		expect(first).toContain("git fetch origin main");
		expect(await refused(command, tree)).toBe(first);
	});

	it.each([
		"git fetch --unshallow origin main",
		"git fetch origin main && git log -1",
		"git submodule update --init",
		"git fetch -- origin --depth",
		"git fetch origin main # --depth=4",
		"git clone --reject-shallow origin scratch",
		"git fetch origin main; git pack-objects --depth=50 pack",
		"echo 'git fetch --depth 400 origin main'",
	])("leaves %s alone", async (command) => {
		expect(await refused(command, tree)).toBeUndefined();
	});

	it("refuses one in a clone that keeps no linked trees, which may yet keep one", async () => {
		expect(await refused("git fetch --depth 1 origin main", lone)).toContain(
			CUTS,
		);
		expect(
			await refused(`git -C ${lone} fetch --depth 1 origin main`, scratch),
		).toContain(CUTS);
	});
});

// A run machine that can't reach the remote is handed a small copy
// of one commit, and only a shallow fetch makes one that keeps the
// commit's name: five sessions were refused it in a day.
describe("a shallow fetch into a repository of the session's own", () => {
	it("lets by the copy of one commit a session made in a fresh repository under its temporary folder", async () => {
		const head = await git(lone, "rev-parse", "HEAD");
		const command = `git init -q shal && cd shal && git fetch --depth 1 file://${lone}/.git ${head}`;

		expect(await refused(command, scratch)).toBeUndefined();

		const ran = await runIn(scratch, command);
		expect(ran.code, ran.out).toBe(0);
		expect(await git(tree, "rev-parse", "--is-shallow-repository")).toBe(
			"false",
		);
		expect(await git(lone, "rev-parse", "--is-shallow-repository")).toBe(
			"false",
		);
	});

	it("lets one by in a repository there that keeps no linked trees, however the folder is said", async () => {
		for (const command of [
			"git -C $TMPDIR/own fetch --depth 1 origin main",
			'git -C "$TMPDIR/own" fetch --depth=1 origin main',
			`git -C ${scratch}/own pull --shallow-since=yesterday`,
			"cd $TMPDIR/own && git fetch --deepen 5",
			"cd $TMPDIR/own && git submodule update --init --depth 1",
			"git status; git -C $TMPDIR/own fetch-pack --depth=2 origin main",
		]) {
			expect(await refused(command, tree), command).toBeUndefined();
		}
		expect(
			await refused("git fetch --depth 1 origin main", join(scratch, "own")),
		).toBeUndefined();
	});

	it("says the road to a small copy in its refusal, and that road runs", async () => {
		const said = await refused("git fetch --depth 1 origin main", tree);

		const road = /`(git init [^`]+)`/.exec(said ?? "")?.[1];
		expect(road).toContain('"$TMPDIR/copy"');
		expect(await refused(road ?? "", tree)).toBeUndefined();
	});

	it.each([
		["a repository there that keeps a linked tree", "kept"],
		["a linked tree of one there", "kept-tree"],
		["a tree there of a repository kept elsewhere", "lent"],
		["a link there that leads out to a clone", "link"],
	])("refuses one in %s", async (_, name) => {
		for (const command of [
			`git -C $TMPDIR/${name} fetch --depth 1 origin main`,
			`cd $TMPDIR/${name} && git pull --depth=1`,
		]) {
			expect(await refused(command, tree), command).toContain(CUTS);
		}
	});

	it("refuses one whose folder the line leaves unsaid", async () => {
		for (const command of [
			"cd $own && git fetch --depth 1 origin main",
			"cd $TMPDIR/own; git fetch --depth 1 origin main",
			"timeout 30 git -C $TMPDIR/own fetch --depth=1 origin main",
			"(cd $TMPDIR/own && git fetch --depth 1 origin main)",
			"GIT_DIR=$TMPDIR/own/.git git fetch --depth 1 origin main",
			"git --git-dir=$TMPDIR/own/.git fetch --depth 1 origin main",
			"git -C $TMPDIR/own* fetch --depth 1 origin main",
		]) {
			expect(await refused(command, tree), command).toContain(CUTS);
		}
	});

	it("refuses one where git's folders are named for every command of the session", async () => {
		vi.stubEnv("GIT_DIR", join(store, ".git"));

		expect(
			await refused("git -C $TMPDIR/own fetch --depth 1 origin main", tree),
		).toContain(CUTS);
	});

	it("refuses one where the temporary folder is not the one the command is handed", async () => {
		const command = "git -C $TMPDIR/own fetch --depth 1 origin main";
		const unread = "that folder can't be read for this line";

		vi.stubEnv("PI_SANDBOX", "fence");
		expect(await refused(command, tree), "a sandbox").toContain(unread);
		vi.stubEnv("PI_SANDBOX", "off");

		expect(
			await refused(`TMPDIR=${scratch}; ${command}`, tree),
			"set on the line",
		).toContain(unread);

		vi.stubEnv("TMPDIR", join(scratch, "never-made"));
		expect(await refused(command, tree), "not made").toContain(unread);

		vi.stubEnv("TMPDIR", undefined);
		expect(await refused(command, tree), "unset").toContain(unread);
	});
});

describe("a shallow clone", () => {
	it("lets one by that lands under the session's temporary folder", async () => {
		const from = `file://${lone}`;

		for (const command of [
			`git clone --depth 1 ${from} $TMPDIR/copy`,
			`git clone -q --depth=1 --no-tags -b main ${from} "$TMPDIR/a/copy"`,
			`git clone --depth 1 --single-branch --branch=main -- ${from} ${scratch}/copy`,
			`git clone --shallow-since=yesterday ${from} $TMPDIR/copy # the newest`,
		]) {
			expect(await refused(command, tree), command).toBeUndefined();
		}
		for (const command of [
			`git clone --depth 1 ${from}`,
			`git clone --depth 1 ${lone}`,
			`git clone --depth 1 ${from} copy`,
			`mkdir lab && cd lab && git clone --depth 1 ${from}`,
		]) {
			expect(await refused(command, scratch), command).toBeUndefined();
		}
	});

	it("refuses one that lands anywhere else", async () => {
		const from = `file://${lone}`;

		for (const command of [
			`git clone --depth 1 ${from}`,
			`git clone --depth 1 ${from} copy`,
			"git clone --depth 1 $TMPDIR/own",
			`git clone --depth 1 ${from} $TMPDIR/../copy`,
			`git clone --depth 1 ${from} $TMPDIR/link/copy`,
			`git clone --depth 1 ${from} "$TMPDIR/$name"`,
		]) {
			expect(await refused(command, tree), command).toContain(CUTS);
		}
		expect(
			await refused(`git clone --depth 1 ${from} ${tree}/copy`, scratch),
		).toContain(CUTS);
	});

	it("refuses one with an option it does not read, whose value may be taken for the folder", async () => {
		const from = `file://${lone}`;

		for (const command of [
			`git clone --depth 1 --separate-git-dir ${tree}/git ${from} $TMPDIR/copy`,
			"git clone --depth 1 --unheard-of value $TMPDIR/own",
			"git clone --depth 1 -qb main $TMPDIR/own",
			`git clone --depth 1 ${from} $TMPDIR/copy more`,
			"git clone --depth 1",
		]) {
			expect(await refused(command, tree), command).toContain(CUTS);
		}
	});
});
