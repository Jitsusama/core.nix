/**
 * A tree asked of the work tool by a repo key alone is cut from the
 * checkout the machine keeps of that repository, and refused with the
 * call that works where it keeps none.
 *
 * On 17 December five sessions on one cloud machine each asked so,
 * with a branch, a start and a purpose, and each was told nothing was
 * known of where the repository lived, though a checkout of it lay in
 * the folder the machine keeps its checkouts in.
 */

import { cpSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import {
	registerTreeProvider,
	type TreeProvider,
	unregisterTreeProvider,
} from "../../../lib/core/work/index.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";
import { ownConfigPath } from "../../../lib/internal/workplace/own-config.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

/** A repository key that spells a remote, which the provider below serves. */
const KEPT = "github:Harbour/kept";

/** Every request the provider below was handed, in order. */
let asked: TreeRequest[] = [];

/** Hands over a folder for each tree, keeping what it was asked. */
const KEEPING: TreeProvider = {
	id: "keeping",
	specificity: 2_000,
	appliesTo: (repo) => repo.key === KEPT,
	ensure: async (request) => {
		asked.push(request);
		const path = join(scratchDir(), "kept", request.purpose);
		mkdirSync(path, { recursive: true });
		return { path };
	},
	release: async () => {},
};

let home = "";
let savedHome: string | undefined;

beforeEach(() => {
	asked = [];
	registerTreeProvider(KEEPING);
	// A home of the test's own, on a machine its config lays out as no
	// cloud machine: the homes of repositories are this home's alone.
	home = join(scratchDir(), "home");
	const config = ownConfigPath(home);
	mkdirSync(dirname(config), { recursive: true });
	const room = { root: join(scratchDir(), "atoll"), store: "reef.git" };
	writeFileSync(
		config,
		JSON.stringify({ version: 1, sections: { workplace: { room } } }),
	);
	savedHome = process.env.HOME;
	process.env.HOME = home;
});
afterEach(() => {
	unregisterTreeProvider(KEEPING.id);
	if (savedHome === undefined) delete process.env.HOME;
	else process.env.HOME = savedHome;
});

/** A checkout of `url` at `folder` under the home's `src`, on main. */
async function kept(folder: string, url: string): Promise<string> {
	const path = join(home, "src", folder);
	cpSync(checkout(), path, { recursive: true });
	await git(path, "config", "remote.origin.url", url);
	return path;
}

describe("a tree asked for by a repo key alone", () => {
	it("is cut from the checkout the machine keeps of that repository", async () => {
		const path = await kept("elsewhere", "git@github.com:Harbour/kept.git");

		const answer = await work({
			action: "tree",
			repo: KEPT,
			branch: "fix-410",
			from: "origin/main",
			purpose: "fix-410",
		});

		expect(answer.details.ok, answer.text).toBe(true);
		expect(asked.at(-1)?.repo).toEqual({ key: KEPT, localPath: path });
	});

	it("goes on a branch of its own where that checkout holds the branch asked for", async () => {
		const path = await kept("elsewhere", "https://github.com/Harbour/kept");

		const answer = await work({
			action: "tree",
			repo: KEPT,
			branch: "main",
			purpose: "fix-410",
		});

		expect(asked.at(-1)).toMatchObject({ branch: "fix-410" });
		expect(answer.text.split("\n")[0]).toBe(
			`main is checked out at ${displayPath(path)}, and git keeps one checkout per branch, so this tree is on a new branch of its own, fix-410, made from main.`,
		);
	});

	it("is never cut from a folder of its name whose origin is another repository", async () => {
		await kept("kept", "https://github.com/Quay/kept.git");

		await work({
			action: "tree",
			repo: KEPT,
			branch: "fix-410",
			purpose: "fix-410",
		});

		expect(asked.at(-1)?.repo).toEqual({ key: KEPT });
	});

	it("is refused with the call that works, where the machine keeps no checkout of it", async () => {
		await kept("elsewhere", "https://github.com/Quay/none.git");

		const answer = await work({
			action: "tree",
			repo: "github:Harbour/none",
			branch: "fix-410",
			from: "origin/main",
			purpose: "fix-410",
		});

		const clone = join(home, "src", "none");
		expect(answer.details.ok).not.toBe(true);
		expect(answer.text).toBe(
			`${GLYPH.refused} This machine keeps no checkout of github:Harbour/none in the folders its settings name as homes of repositories, and the work tool cuts a tree from a checkout only: it clones none unasked, since a clone can take many minutes. Clone it once, with \`git clone https://github.com/Harbour/none.git ${clone}\`, then ask \`work tree\` with repo \`github:Harbour/none\`, branch \`fix-410\`, from \`origin/main\`, purpose \`fix-410\` and checkout \`${clone}\`.`,
		);
	});

	it("is refused with the call that works, where the key spells no remote", async () => {
		const answer = await work({
			action: "tree",
			repo: "ferry:quay/tide",
			branch: "fix-410",
			purpose: "fix-410",
		});

		expect(answer.text).toBe(
			`${GLYPH.refused} This machine can't tell where ferry:quay/tide is kept: its key spells no remote, as github:owner/repo does, and the ask named no checkout. Ask \`work tree\` with repo \`ferry:quay/tide\`, branch \`fix-410\`, purpose \`fix-410\` and checkout \`FOLDER\`, FOLDER being a checkout of it on this machine, whose settings name no home of repositories that stands: the work tool cuts a tree from it only where pi's git would run in that tree, and says which before anything is checked out.`,
		);
	});
});
