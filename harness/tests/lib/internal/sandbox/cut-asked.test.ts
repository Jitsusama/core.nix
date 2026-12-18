/**
 * What the work tool asks before it cuts a tree: the question pi's git
 * asks of the tree once it stands, so no tree is checked out that
 * `work record` would then refuse.
 */
import { cpSync, mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cutRefused } from "../../../../lib/internal/sandbox/cut-asked.ts";
import {
	type GitRules,
	gitRun,
} from "../../../../lib/internal/sandbox/tree-git.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { roomAt } from "../../../support/room-disk.ts";

let home: string;
let trees: string;
let template: string;

beforeEach(async () => {
	home = realpathSync(mkdtempSync(join(tmpdir(), "cut-asked-home-")));
	trees = join(home, ".local/state/work/trees");
	mkdirSync(trees, { recursive: true });
	template = await freshRepo("cut-asked");
});

afterEach(() => {
	rmSync(home, { recursive: true, force: true });
	disposeRepo(template);
});

// No room unless a case makes one: the machine running the tests may be
// a room itself, with this home under the trees its git accepts.
const rules = (over: Partial<GitRules> = {}): GitRules => ({
	home,
	fenced: false,
	trees,
	room: roomAt(join(home, "no-room")),
	...over,
});

/** A copy of the template repository at `where` under the home folder. */
function repository(where: string): string {
	const path = join(home, where);
	mkdirSync(path, { recursive: true });
	cpSync(template, path, { recursive: true });
	return path;
}

/** The template's git folder alone at `where`, as a bare store is kept. */
function store(where: string): string {
	const path = join(home, where);
	mkdirSync(join(path, ".."), { recursive: true });
	cpSync(join(template, ".git"), path, { recursive: true });
	return path;
}

/** Ask of a worktree to be cut from `checkout` at `path`. */
const asked = (checkout: string, path: string, over?: Partial<GitRules>) =>
	cutRefused({ checkout, path, intent: "worktree" }, rules(over), "kestrel");

describe("what is asked before a tree is cut", () => {
	it.each([
		{ said: "a checkout the sandbox keeps", where: "src/r", bare: false },
		{ said: "a checkout it doesn't keep", where: "code/r", bare: false },
		{ said: "a bare store it doesn't keep", where: "reef.git", bare: true },
	])(
		"answers for $said as pi's git does for the tree once cut",
		async ({ where, bare }) => {
			const checkout = bare ? store(where) : repository(where);
			for (const fenced of [false, true]) {
				for (const into of [trees, join(home, "elsewhere")]) {
					const path = join(into, `t-${fenced}`);
					const before = asked(checkout, path, { fenced });
					mkdirSync(into, { recursive: true });
					await git(checkout, "worktree", "add", "-q", "--detach", path);
					const after = gitRun(path, ["status"], rules({ fenced }));
					const refused =
						"refused" in after &&
						after.refused.includes("doesn't keep read-only");
					expect(
						before !== undefined,
						`${where}, fenced ${fenced}, cut into ${into}`,
					).toBe(refused);
				}
			}
		},
	);

	it("lets a cut from a repository a room's git accepts go on", () => {
		const room = join(home, "atoll");
		mkdirSync(join(room, "reef.git", "objects"), { recursive: true });
		mkdirSync(join(room, "trees"), { recursive: true });
		const checkout = repository("atoll/src/r");

		expect(
			asked(checkout, join(trees, "t"), { room: roomAt(room) }),
		).toBeUndefined();
	});

	it("leaves a folder that holds no git to git, which says what it finds", () => {
		const folder = join(home, "no-git");
		mkdirSync(folder);

		expect(asked(folder, join(trees, "t"))).toBeUndefined();
	});

	it("says the machine, the cause and the verb that cuts there, where the session has no sandbox", () => {
		const checkout = store("reef.git");

		expect(asked(checkout, join(trees, "t"))).toBe(
			`On kestrel, no tree is cut from ${checkout}: the sandbox doesn't keep its settings and hooks read-only, and the work tool cuts its trees in ${trees}, which any session's sandboxed commands write, so pi's git would not run in the tree, and \`work record\`, \`work status\` and \`work push\` would each be refused there. Nothing is checked out. Cut it with \`hypha tree-add\`, its cwd ${checkout}: that verb cuts with the tree provider registered for that checkout, outside the work tool's folder, where pi's git holds this session to no such rule, and records the tree on the hypha, so \`work branch\`, \`work record\` and \`work push\` take it by its path.`,
		);
	});

	it("says how a commit is then read, where a snapshot was asked", () => {
		const checkout = store("reef.git");

		expect(
			cutRefused(
				{ checkout, path: join(trees, "t"), intent: "snapshot" },
				rules(),
				"kestrel",
			),
		).toMatch(
			/Nothing is checked out\. Cut a tree with `hypha tree-add`, its cwd .*, and check the commit out in it, detached\.$/,
		);
	});

	it("opens the way with the checkout of the same name under ~/src", () => {
		const door = repository("src/r");
		const checkout = repository("code/r");

		expect(asked(checkout, join(trees, "t"))).toContain(
			`Nothing is checked out. Cut it from ~/src/r, if it's the same repository: \`work tree\` with checkout ${door}. Else cut it with \`hypha tree-add\`, its cwd ${checkout}:`,
		);
	});

	it("names a checkout the fence keeps, where the session's commands are sandboxed", () => {
		const checkout = repository("code/r");

		expect(asked(checkout, join(trees, "t"), { fenced: true })).toBe(
			`On kestrel, no tree is cut from ${checkout}: the sandbox doesn't keep its settings and hooks read-only, so a sandboxed command could have set what git runs there, and pi runs git outside the sandbox. Nothing is checked out. Cut the tree from a checkout under ~/src, or under a repository home the person's settings name in sections.fence.repositoryHomes, whose settings the fence keeps read-only (\`work tree\`).`,
		);
	});
});
