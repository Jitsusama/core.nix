/**
 * The work tool on the checkout a session was begun in.
 *
 * A session a need starts on a room is begun in a checkout its room
 * cut for it, which no record of the work tool's names and no hypha
 * lists. Naming it answered "No held tree called ...", five times in
 * five sessions on 17 December, so each committed and pushed there by
 * raw git. The tool now acts on that checkout when the session names
 * it by its path, and leaves giving it back to whoever began the
 * session there.
 */

import {
	cpSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { forgetTreeBroker } from "../../../extensions/work-integration/broker.ts";
import workIntegration from "../../../extensions/work-integration/index.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import {
	activateWith,
	HEADLESS,
	toolNamed,
} from "../support/review-extension.ts";

/** What the tool answers a tree nothing lets it act on. */
const NOT_HELD = "No held tree called";

let root: string;
let savedState: string | undefined;
let repos: string[] = [];

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "work-begun-in-")));
	savedState = process.env.XDG_STATE_HOME;
	process.env.XDG_STATE_HOME = join(root, "state");
	forgetTreeBroker();
});
afterEach(() => {
	vi.unstubAllEnvs();
	forgetTreeBroker();
	if (savedState === undefined) delete process.env.XDG_STATE_HOME;
	else process.env.XDG_STATE_HOME = savedState;
	for (const repo of repos) disposeRepo(repo);
	repos = [];
	rmSync(root, { recursive: true, force: true });
});

/** A checkout of this test's own, on `main` with one commit. */
async function aCheckout(name: string): Promise<string> {
	const repo = await freshRepo(name);
	repos.push(repo);
	return realpathSync(repo);
}

/** What one call of the tool answered. */
interface Answered {
	text: string;
	ok: unknown;
}

/** The work tool as a session begun in `cwd` calls it. */
function workBegunIn(cwd: string) {
	const stub = activateWith(workIntegration);
	// The prose gate keeps its signature where it blocks a commit
	// message, and no case here is blocked, so it is kept nowhere.
	Object.assign(stub.pi, { appendEntry: () => undefined });
	const work = toolNamed(stub, "work");
	return async (args: Record<string, unknown>): Promise<Answered> => {
		const answer = (await work.execute("call", args, undefined, undefined, {
			...HEADLESS,
			cwd,
		})) as { content: { text: string }[]; details?: { ok?: unknown } };
		return { text: answer.content[0]?.text ?? "", ok: answer.details?.ok };
	};
}

describe("the checkout a session was begun in", () => {
	it("is acted on when the session names it by its path", async () => {
		const tree = await aCheckout("begun-in");
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree });
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is acted on when named by a folder inside it", async () => {
		const tree = await aCheckout("begun-in-inside");
		mkdirSync(join(tree, "src", "deep"), { recursive: true });
		const run = workBegunIn(tree);
		const status = await run({
			action: "status",
			tree: join(tree, "src", "deep"),
		});
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is acted on from a session begun in a folder inside it", async () => {
		const tree = await aCheckout("begun-in-below");
		mkdirSync(join(tree, "src"), { recursive: true });
		const run = workBegunIn(join(tree, "src"));
		const status = await run({ action: "status", tree });
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is found by its path with home written short", async () => {
		const tree = await aCheckout("begun-in-short");
		vi.stubEnv("HOME", dirname(tree));
		const run = workBegunIn(tree);
		const status = await run({
			action: "status",
			tree: `~/${basename(tree)}`,
		});
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("takes a commit and a branch as a held tree does", async () => {
		const tree = await aCheckout("begun-in-commits");
		const run = workBegunIn(tree);
		const made = await run({ action: "branch", tree, name: "topic" });
		expect(made.text).not.toContain(NOT_HELD);
		writeFileSync(join(tree, "notes.txt"), "work\n");
		const recorded = await run({
			action: "record",
			tree,
			subject: "docs: add notes",
		});
		expect(recorded.text).not.toContain(NOT_HELD);
		expect(await git(tree, "log", "-1", "--format=%D %s")).toContain(
			"topic docs: add notes",
		);
	});

	it("is not given back from here, and says whose it is", async () => {
		const tree = await aCheckout("begun-in-release");
		const run = workBegunIn(tree);
		const released = await run({ action: "release", tree });
		expect(released.text).toContain("this session was begun in");
		expect(released.text).not.toContain(NOT_HELD);
		expect(released.ok).not.toBe(true);
		expect(await git(tree, "rev-parse", "--is-inside-work-tree")).toBe("true");
	});

	it("is never chosen for a call that names no tree", async () => {
		const tree = await aCheckout("begun-in-unnamed");
		writeFileSync(join(tree, "notes.txt"), "work\n");
		const run = workBegunIn(tree);
		const recorded = await run({ action: "record", subject: "docs: notes" });
		expect(recorded.ok).not.toBe(true);
		expect(recorded.text).toContain("Say which tree");
		expect(await git(tree, "log", "-1", "--format=%s")).not.toContain(
			"docs: notes",
		);
	});
});

describe("a path the session was not begun in", () => {
	it("is still refused where it is another checkout nobody holds", async () => {
		const tree = await aCheckout("begun-in-own");
		const other = await aCheckout("begun-in-other");
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree: other });
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where it is a checkout cloned inside the session's own", async () => {
		const tree = await aCheckout("begun-in-around");
		const within = join(tree, "vendored");
		cpSync(await aCheckout("begun-in-within"), within, { recursive: true });
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree: within });
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where the session's own checkout is the one inside", async () => {
		const around = await aCheckout("begun-in-outer");
		const tree = join(around, "vendored");
		cpSync(await aCheckout("begun-in-inner"), tree, { recursive: true });
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree: around });
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where nothing stands at it, inside the session's checkout", async () => {
		const tree = await aCheckout("begun-in-typo");
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree: join(tree, "typo") });
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused for a session begun in no checkout", async () => {
		const tree = await aCheckout("begun-in-none");
		const run = workBegunIn(root);
		const status = await run({ action: "status", tree });
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where it is no whole path", async () => {
		const tree = await aCheckout("begun-in-key");
		const run = workBegunIn(tree);
		const status = await run({ action: "status", tree: basename(tree) });
		expect(status.text).toContain(NOT_HELD);
	});
});
