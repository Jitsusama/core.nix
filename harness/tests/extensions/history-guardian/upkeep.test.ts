/**
 * Git upkeep in a store several trees share, as a session's bash
 * meets the history guards: the extension as it ships, a real
 * repository with a linked tree, and a clone that keeps none.
 */

import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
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
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { offerShellEnvironment } from "../../../lib/internal/shell/environment.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { reportsFromHere, shippedGuards } from "./guarded.ts";

/** The repository whose git folder keeps a linked tree. */
let store: string;
/** That linked tree. */
let tree: string;
/** A clone that keeps no linked trees. */
let lone: string;
/** A folder in no repository. */
let nowhere: string;

beforeAll(async () => {
	store = await freshRepo("upkeep-store");
	tree = `${store}-tree`;
	await git(store, "worktree", "add", "-q", "-b", "topic", tree);
	lone = await freshRepo("upkeep-lone");
	nowhere = realpathSync(mkdtempSync(join(tmpdir(), "upkeep-nowhere-")));
});

afterAll(async () => {
	rmSync(tree, { recursive: true, force: true });
	rmSync(nowhere, { recursive: true, force: true });
	await disposeRepo(store);
	await disposeRepo(lone);
});

/** What the guards reported in the case that is running. */
let reports = reportsFromHere();
beforeEach(() => {
	// A mode one case switched holds for no other.
	restoreSessionModes({});
	reports = reportsFromHere();
});

/** A screen that fails the test where anything is put on it. */
const noPanel = new Proxy(
	{},
	{
		get(_, name) {
			throw new Error(`the person was asked, through ui.${String(name)}`);
		},
	},
);

/**
 * How a session's bash call of `command` in `cwd` fares with the
 * history guards as they ship, the person at the screen: what it is
 * refused with, if it is, and the line as it would then run.
 */
async function sent(command: string, cwd: string) {
	const input = { command };
	const event = { type: "tool_call", toolName: "bash", input };
	for (const guard of shippedGuards()) {
		const answer = await guard(
			{ ...event, toolCallId: "upkeep" },
			{ hasUI: true, cwd, ui: noPanel },
		);
		if (answer?.block) return { refusal: answer.reason ?? "", ran: "" };
	}
	return { ran: input.command };
}

/** What `command` is refused with in `cwd`, or nothing where it runs as written. */
async function refused(
	command: string,
	cwd: string,
): Promise<string | undefined> {
	const { refusal, ran } = await sent(command, cwd);
	if (refusal !== undefined) return refusal;
	expect(ran, "the line is left as written").toBe(command);
	return undefined;
}

describe("the history a fetch leaves for every tree", () => {
	it.each([
		". $TMPDIR/env; cd $C; git fetch -q --depth 400 origin main 2>/dev/null; git log -1",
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
});

const UPKEEP = [
	"git gc",
	"git gc --auto",
	"git prune",
	"git prune-packed",
	"git repack -a -d",
	"git maintenance run",
	"git maintenance start",
	"git maintenance register",
	"git reflog expire --expire=now --all",
	"git multi-pack-index expire",
	"git multi-pack-index repack",
];

describe("git upkeep in a store several trees share", () => {
	it.each(UPKEEP)("refuses %s in a linked tree", async (command) => {
		expect(await refused(command, tree)).toContain("History guard");
	});

	it.each(UPKEEP)(
		"refuses %s in the repository that keeps the linked tree",
		async (command) => {
			expect(await refused(command, store)).toContain("History guard");
		},
	);

	it.each(UPKEEP)(
		"lets %s by in a clone that keeps no linked trees",
		async (command) => {
			expect(await refused(command, lone)).toBeUndefined();
			expect(reports).toEqual([]);
		},
	);

	it("refuses one in a folder below the tree's top, and inside its git folder", async () => {
		expect(await refused("git gc", join(store, ".git", "objects"))).toContain(
			"History guard",
		);
		expect(await refused("git gc", join(tree, "missing", "below"))).toContain(
			"History guard",
		);
	});

	it("says the machine first, then the cause, and ends on a way a session can take", async () => {
		const said = await refused("git gc --prune=now", tree);

		expect(said).toBe(
			[
				"History guard: nothing on this line ran, for its `git gc`. The machine does the upkeep of a git store that several trees share, and the repository this would run in keeps linked trees or is one: there it can drop objects another tree or a clone still reads, and nothing brings them back.",
				"It waits on nobody's yes, the person's included. For a clone that keeps no linked trees, name the folder to git on a step of its own (`git -C PATH gc`) and it runs. Otherwise carry on without it: upkeep the machine's own does not meet goes to the network as a need about git upkeep (mesh_send to: need).",
			].join("\n"),
		);
	});

	it("is refused again when sent again, and asks nothing of the person", async () => {
		const first = await refused("git repack -a -d", tree);
		const again = await refused("git repack -a -d", tree);

		expect(again).toBe(first);
		expect(again).not.toContain("/guards");
		expect(reports.map((report) => [report.guard, report.kind])).toEqual([
			["history-destructive", "refused"],
			["history-destructive", "refused"],
		]);
	});

	it("is refused the same where the guard is set to block", async () => {
		const shipped = await refused("git prune", tree);
		setSessionMode(GUARDS.historyDestructive.name, "block");

		expect(await refused("git prune", tree)).toBe(shipped);
	});

	it("runs, the person shown it, where they switched the guard off", async () => {
		setSessionMode(GUARDS.historyDestructive.name, "off");

		expect(await refused("git gc", tree)).toBeUndefined();
		expect(reports.map((report) => report.kind)).toEqual(["waved"]);
	});
});

describe("where git is pointed", () => {
	it("refuses one sent to a shared store by -C, from a folder in no repository", async () => {
		expect(await refused(`git -C ${store} gc`, nowhere)).toContain(
			"keeps linked trees or is one",
		);
		expect(await refused(`git -C '${tree}' repack -ad`, lone)).toContain(
			"keeps linked trees or is one",
		);
		expect(
			await refused(`git -C ${basename(tree)} prune`, dirname(tree)),
		).toContain("keeps linked trees or is one");
	});

	it("lets one by that -C sends to a clone keeping no linked trees, from a linked tree", async () => {
		expect(await refused(`git -C ${lone} gc`, tree)).toBeUndefined();
		expect(await refused(`git -C "${lone}" gc --auto`, tree)).toBeUndefined();
	});

	it("reads past a setting given by -c", async () => {
		expect(await refused("git -c gc.auto=0 gc --auto", tree)).toContain(
			"History guard",
		);
		expect(
			await refused(`git -c gc.auto=0 -C ${store} gc --auto`, lone),
		).toContain("History guard");
		expect(await refused("git -c gc.auto=0 gc --auto", lone)).toBeUndefined();
	});

	it("follows a cd joined to it by &&", async () => {
		expect(await refused(`cd ${lone} && git gc`, tree)).toBeUndefined();
		expect(await refused(`cd ${store} && git gc`, lone)).toContain(
			"keeps linked trees or is one",
		);
	});

	it("refuses one after a cd that may not have moved the line", async () => {
		// A cd that fails leaves the line where it was, and what follows a
		// `;` runs all the same.
		expect(await refused(`cd ${lone}; git gc`, tree)).toContain(
			"History guard",
		);
		expect(await refused(`cd ${lone} && true; git gc`, tree)).toContain(
			"History guard",
		);
	});

	it("refuses one whose folder the line does not say, in any repository", async () => {
		for (const command of [
			'git -C "$repo" gc',
			'cd "$repo" && git gc',
			"(git gc)",
			"for tree in */; do git -C $tree gc; done",
			"GIT_DIR=.git git gc",
			"git --git-dir=.git gc",
			"sudo git gc",
		]) {
			const said = await refused(command, lone);

			expect(said, command).toContain(
				"where this would run can't be read from the line, so it is held as one",
			);
			expect(said, command).toContain(
				"write its folder out to git on a step of its own, with no variable or substitution in the path (`git -C /its/folder gc`), and it runs.",
			);
		}
	});
});

// A session is told to keep its scratch under $TMPDIR, so a lab's
// clone there is named that way: five refusals in two sessions in
// the guard's first half hour, each of a throwaway repository.
describe("a folder named from the session's temporary folder or home", () => {
	beforeEach(() => {
		vi.stubEnv("PI_SANDBOX", "off");
		vi.stubEnv("TMPDIR", dirname(lone));
	});
	afterEach(() => {
		vi.unstubAllEnvs();
		offerShellEnvironment("upkeep-cases", undefined);
	});

	it("lets one by in a clone keeping no linked trees that $TMPDIR leads to", async () => {
		const name = basename(lone);

		for (const command of [
			`git -C $TMPDIR/${name} repack -q -d`,
			`git -C "$TMPDIR/${name}" gc`,
			`git -C \${TMPDIR}/${name} prune`,
			`cd $TMPDIR/${name} && git gc`,
			`git status && git -C $TMPDIR/${name} repack -q -d`,
		]) {
			expect(await refused(command, tree), command).toBeUndefined();
		}
	});

	it("reads $HOME the same way", async () => {
		vi.stubEnv("HOME", dirname(lone));

		expect(
			await refused(`git -C "$HOME/${basename(lone)}" gc`, tree),
		).toBeUndefined();
	});

	it("refuses one in a shared store that $TMPDIR leads to, as in any other", async () => {
		vi.stubEnv("TMPDIR", dirname(store));

		const said = await refused(`git -C $TMPDIR/${basename(store)} gc`, lone);

		expect(said).toContain(
			"the repository this would run in keeps linked trees or is one",
		);
	});

	it("reads the value a command of the session starts with, over pi's own", async () => {
		vi.stubEnv("TMPDIR", dirname(lone));
		offerShellEnvironment("upkeep-cases", () => ({ TMPDIR: dirname(store) }));

		expect(
			await refused(`git -C $TMPDIR/${basename(store)} gc`, lone),
		).toContain("keeps linked trees or is one");
	});

	it("holds one as unread where the shell may hand git another folder than the variable's", async () => {
		const name = basename(lone);

		for (const command of [
			`TMPDIR=${dirname(store)}; git -C $TMPDIR/${name} gc`,
			`export TMPDIR=${dirname(store)} && git -C $TMPDIR/${name} gc`,
			`unset TMPDIR; git -C $TMPDIR/${name} gc`,
			`git -C \${TMPDIR:-/tmp}/${name} gc`,
			`git -C $TMPDIRS/${name} gc`,
			"git -C $TMPDIR/$name gc",
			`git -C $TMPDIR/${name}* gc`,
			`git -C '$TMPDIR/${name}' gc`,
			`git -C $XDG_RUNTIME_DIR/${name} gc`,
		]) {
			expect(await refused(command, lone), command).toContain(
				"can't be read from the line",
			);
		}
	});

	it("holds one as unread where the variable is unset, or its value would be split by the shell", async () => {
		vi.stubEnv("TMPDIR", "/a folder/with spaces");
		expect(await refused("git -C $TMPDIR/lab gc", lone)).toContain(
			"can't be read from the line",
		);

		vi.stubEnv("TMPDIR", undefined);
		expect(await refused("git -C $TMPDIR/lab gc", lone)).toContain(
			"can't be read from the line",
		);
	});

	it("holds one as unread in a sandbox, which hands its commands folders of its own", async () => {
		const command = `git -C $TMPDIR/${basename(lone)} gc`;

		vi.stubEnv("PI_SANDBOX", "strict");
		expect(await refused(command, lone), "strict").toContain(
			"can't be read from the line",
		);

		vi.stubEnv("PI_SANDBOX", "fence");
		expect(await refused(command, lone), "fence").toContain(
			"can't be read from the line",
		);
	});
});

describe("git upkeep among other commands", () => {
	it("refuses a line for one chained segment of it", async () => {
		for (const command of [
			"git status && git gc",
			"git fetch origin; git repack -a -d",
			"git count-objects -v | cat\ngit prune",
			"git status || git maintenance run",
			"git status & git gc",
		]) {
			expect(await refused(command, tree), command).toContain("History guard");
		}
	});

	it("names each upkeep word on the line once", async () => {
		expect(await refused("git gc && git prune && git gc --auto", tree)).toMatch(
			/^History guard: nothing on this line ran, for its `git gc` and `git prune`\. /,
		);
	});

	it("lets the same chains by in a clone that keeps no linked trees", async () => {
		for (const command of [
			"git status && git gc",
			"git fetch origin; git repack -a -d",
		]) {
			expect(await refused(command, lone), command).toBeUndefined();
		}
	});

	it("does not take the words for a command where they are quoted data", async () => {
		for (const command of [
			'git commit -m "git gc drops what no ref names"',
			"echo 'git prune && git repack -a -d'",
			'rg "git maintenance run" docs',
			"cat <<'EOF'\ngit gc\nEOF",
		]) {
			expect(await refused(command, tree), command).toBeUndefined();
		}
	});

	it("leaves git's other words untouched in a shared store", async () => {
		for (const command of [
			"git worktree list",
			"git worktree prune",
			"git fetch",
			"git fetch --prune origin",
			"git pack-refs --all",
			"git remote prune origin",
			"git maintenance stop",
			"git count-objects -v",
		]) {
			expect(await refused(command, tree), command).toBeUndefined();
		}
		expect(reports).toEqual([]);
	});

	it("still keeps a copy before a hard reset chained after one in a lone clone", async () => {
		const { refusal, ran } = await sent("git gc && git reset --hard", lone);

		expect(refusal).toBeUndefined();
		expect(ran).toMatch(
			/^git gc && bash '.*aside\.sh' git reset --hard && git reset --hard$/,
		);
	});
});
