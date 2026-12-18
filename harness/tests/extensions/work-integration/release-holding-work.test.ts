/**
 * A release asked of a tree that holds uncommitted work gives the tree
 * back: the work is put aside whole first, as a sweep puts an ended
 * tree's, and the answer says where it is kept and how it is had again.
 *
 * It was refused five times in five sessions in a day on one machine,
 * in words about re-pointing a tree, with three ways none of which gave
 * back a tree whose work was meant to go or was kept elsewhere.
 */

import { cpSync, existsSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { ASIDE_CHECKOUTS } from "../../../lib/core/work/kept-work/aside-refs.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { git } from "../../support/git-fixture.ts";
import { keptUnder, type OwnHome, ownHome } from "./own-home.ts";
import { checkout, cut, scratchDir, work } from "./worked.ts";

/** A repository key the built-in git provider serves. */
const TIDE = "ferry:quay/tide";

let own: OwnHome | undefined;

beforeEach(() => {
	own = ownHome(scratchDir());
});
afterEach(() => own?.restore());

/** A worktree the work tool's own git cut, from a checkout under the home's `src`. */
async function gitTree(): Promise<{ key: string; path: string; main: string }> {
	const main = keptUnder(own?.home ?? "", "tide");
	cpSync(checkout(), main, { recursive: true });
	const { details, text } = await work({
		action: "tree",
		repo: TIDE,
		checkout: main,
		branch: "fix-410",
		purpose: "fix-410",
	});
	const { key, path } = details;
	if (typeof key !== "string" || typeof path !== "string") {
		throw new Error(text);
	}
	return { key, path, main };
}

/** The refs the repository at `main` keeps put-aside work under. */
const asideRefs = async (main: string) =>
	(await git(main, "for-each-ref", "--format=%(refname)", "refs/pi-aside"))
		.split("\n")
		.filter((ref) => ref !== "");

describe("a release of a tree holding uncommitted work", () => {
	it("puts the work aside whole, removes the tree and says where the work is kept", async () => {
		const { key, path, main } = await gitTree();
		const tracked = readdirSync(path).find((name) => name !== ".git");
		if (tracked === undefined) throw new Error("the fixture tracks no file");
		writeFileSync(join(path, tracked), "changed\n");
		writeFileSync(join(path, "notes.txt"), "work\n");

		const released = await work({ action: "release", tree: key });

		const [ref] = await asideRefs(main);
		expect(released.text).toBe(
			`${GLYPH.named} Released ${key}. It held uncommitted work (${[tracked, "notes.txt"].sort().join(", ")}), which was put aside whole first: 2 files, as the commit ${ref} names in ${displayPath(main)}, kept ${SWEEP_NUMBERS.keptWorkDays} days. \`git -C ${main} show -s ${ref}\` says the commands that bring the tree back as it stood.`,
		);
		expect(released.details).toEqual({
			ok: true,
			released: key,
			aside: ref,
			asideIn: main,
		});
		expect(existsSync(path), "the tree is gone from disk").toBe(false);
		expect((await work({})).details).toEqual({ ok: true, held: 0 });
		expect(
			await git(main, "show", `${ref}:notes.txt`),
			"the untracked file is in the commit",
		).toBe("work");
		expect(
			await git(main, "show", `${ref}:${tracked}`),
			"the changed file is in the commit as it was changed",
		).toBe("changed");
		expect(
			await git(main, "show", "-s", "--format=%B", ref ?? ""),
			"the record says a release took it, not a sweep",
		).toContain("A session released this worktree on ");
		expect(
			readdirSync(join(stateDir("work"), ASIDE_CHECKOUTS)).filter((name) =>
				name.endsWith(".json"),
			),
			"the repository is noted, so the sweep finds the ref when its days are up",
		).toHaveLength(1);
	});

	it("refuses, saying a release was asked and why, where the work can't be put aside", async () => {
		const { key, path, main } = await gitTree();
		writeFileSync(join(path, ".gitmodules"), "");

		const released = await work({ action: "release", tree: key });

		expect(released.text).toBe(
			`${GLYPH.refused} A release was asked of ${key}, and it holds uncommitted work (.gitmodules) that could not be put aside first: it names submodules, whose own work git would not read. It stands as it was at ${displayPath(path)}, still held. \`work record\` commits that work and \`work push\` keeps the commit on the remote; then release it again.`,
		);
		expect(released.details.ok).not.toBe(true);
		expect(existsSync(join(path, ".gitmodules")), "the work stands").toBe(true);
		expect(await asideRefs(main), "no ref is left").toEqual([]);
		expect((await work({})).details).toEqual({ ok: true, held: 1 });
	});

	it("refuses, saying a release was asked, for a tree another provider cut", async () => {
		const { key, path } = await cut();
		writeFileSync(join(path, "notes.txt"), "work\n");

		const released = await work({ action: "release", tree: key });

		expect(released.text).toBe(
			`${GLYPH.refused} A release was asked of ${key}, and it holds uncommitted work (notes.txt), which its release would throw away: copying cut it, and only a tree the work tool's own git cut has its work put aside at a release. It stands as it was at ${displayPath(path)}, still held. \`work record\` commits that work and \`work push\` keeps the commit on the remote; then release it again.`,
		);
		expect(released.details.ok).not.toBe(true);
		expect(existsSync(join(path, "notes.txt")), "the work is kept").toBe(true);
	});
});
