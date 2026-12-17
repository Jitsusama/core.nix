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

import { cpSync, mkdirSync, renameSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

/** What the tool answers a tree nothing lets it act on. */
const NOT_HELD = "No held tree called";

afterEach(() => vi.unstubAllEnvs());

/**
 * Another checkout of this test's own, a copy of the first, at `name`
 * in `into`: copied beside the first and moved in, since no folder is
 * copied into itself.
 */
function another(name: string, into = scratchDir()): string {
	const staged = join(scratchDir(), `staged-${name}`);
	cpSync(checkout(), staged, { recursive: true });
	renameSync(staged, join(into, name));
	return join(into, name);
}

describe("the checkout a session was begun in", () => {
	it("is acted on when the session names it by its path", async () => {
		const tree = checkout();
		const status = await work({ action: "status", tree }, tree);
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is acted on when named by a folder inside it", async () => {
		const tree = checkout();
		const deep = join(tree, "src", "deep");
		mkdirSync(deep, { recursive: true });
		const status = await work({ action: "status", tree: deep }, tree);
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is acted on from a session begun in a folder inside it", async () => {
		const tree = checkout();
		mkdirSync(join(tree, "src"), { recursive: true });
		const status = await work({ action: "status", tree }, join(tree, "src"));
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("is found by its path with home written short", async () => {
		const tree = checkout();
		vi.stubEnv("HOME", dirname(tree));
		const short = `~/${basename(tree)}`;
		const status = await work({ action: "status", tree: short }, tree);
		expect(status.text).toContain(`${tree} is clean, on main`);
	});

	it("takes a commit and a branch as a held tree does", async () => {
		const tree = checkout();
		const made = await work({ action: "branch", tree, name: "topic" }, tree);
		expect(made.text).not.toContain(NOT_HELD);
		writeFileSync(join(tree, "notes.txt"), "work\n");
		const subject = "docs: add notes";
		const recorded = await work({ action: "record", tree, subject }, tree);
		expect(recorded.text).not.toContain(NOT_HELD);
		expect(await git(tree, "log", "-1", "--format=%D %s")).toContain(
			`topic ${subject}`,
		);
	});

	it("is not given back from here, and says whose it is", async () => {
		const tree = checkout();
		const released = await work({ action: "release", tree }, tree);
		expect(released.text).toContain("this session was begun in");
		expect(released.details.ok).not.toBe(true);
		expect(await git(tree, "rev-parse", "--is-inside-work-tree")).toBe("true");
	});

	it("is never chosen for a call that names no tree", async () => {
		const tree = checkout();
		writeFileSync(join(tree, "notes.txt"), "work\n");
		const subject = "docs: notes";
		const recorded = await work({ action: "record", subject }, tree);
		expect(recorded.text).toContain("Say which tree");
		expect(await git(tree, "log", "-1", "--format=%s")).not.toBe(subject);
	});
});

describe("a path the session was not begun in", () => {
	it("is still refused where it is another checkout nobody holds", async () => {
		const other = another("other");
		const status = await work({ action: "status", tree: other }, checkout());
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where it is a checkout cloned inside the session's own", async () => {
		const within = another("vendored", checkout());
		const status = await work({ action: "status", tree: within }, checkout());
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where the session's own checkout is the one inside", async () => {
		const around = another("around");
		const tree = another("vendored", around);
		const status = await work({ action: "status", tree: around }, tree);
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where nothing stands at it, inside the session's checkout", async () => {
		const typo = join(checkout(), "typo");
		const status = await work({ action: "status", tree: typo }, checkout());
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused for a session begun in no checkout", async () => {
		const tree = checkout();
		const status = await work({ action: "status", tree }, scratchDir());
		expect(status.text).toContain(NOT_HELD);
	});

	it("is still refused where it is no whole path", async () => {
		const tree = checkout();
		const status = await work({ action: "status", tree: basename(tree) }, tree);
		expect(status.text).toContain(NOT_HELD);
	});
});
