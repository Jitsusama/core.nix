/**
 * Tidy and reclaim asked from a worktree beside the main checkout,
 * which is where a session stands as often as in the checkout itself:
 * the main checkout stays and is said to, whatever tree asked.
 */

import { existsSync, truncateSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { HEAVY_INDEX_BYTES } from "../../../lib/core/work/sweep-light.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { idleMachine } from "../../core/work/support/idle-machine.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

/** Why the main checkout stays, as the tool says it. */
const HANGS_OFF = "it is the checkout the others hang off";

/** A worktree beside the checkout, at a new branch trunk already holds. */
async function treeBeside(name: string): Promise<string> {
	const path = join(scratchDir(), name);
	await git(checkout(), "worktree", "add", "-q", "-b", name, path);
	return path;
}

idleMachine();

describe("tidy, asked from a worktree beside the main checkout", () => {
	it("keeps the main checkout, saying the others hang off it", async () => {
		const stood = await treeBeside("stood");

		const answer = await work({ action: "tidy", tree: stood });

		expect(answer.text).not.toContain(
			`${displayPath(checkout())}, a tree nothing holds`,
		);
		expect(answer.text).toContain(
			`   ${GLYPH.refused} ${displayPath(checkout())}: ${HANGS_OFF}`,
		);
		expect(answer.details).toMatchObject({ reclaimable: 0 });
	});

	// A status reads a tree's whole index, and a person's clone of a
	// large repository has the heaviest there is: it stays whatever it
	// holds, so it is asked nothing, and is not said to be asked by name.
	it("asks a main checkout with a heavy index nothing, and still says why it stays", async () => {
		const stood = await treeBeside("stood");
		// No index git could read, so a status asked of it would fail.
		truncateSync(join(checkout(), ".git", "index"), HEAVY_INDEX_BYTES + 1);

		const answer = await work({ action: "tidy", tree: stood });

		expect(answer.text).toContain(
			`   ${GLYPH.refused} ${displayPath(checkout())}: ${HANGS_OFF}`,
		);
		expect(answer.text).not.toContain("asked only by name");
		expect(answer.text).not.toContain("heavy index");
	});

	it("still names the tree nothing holds beside them both", async () => {
		const stood = await treeBeside("stood");
		const spare = await treeBeside("spare");

		const answer = await work({ action: "tidy", tree: stood });

		expect(answer.text).toContain(
			`${displayPath(spare)}, a tree nothing holds (spare)`,
		);
		expect(answer.text, "the tree asked from is not offered").not.toContain(
			`${displayPath(stood)}, a tree nothing holds`,
		);
		expect(answer.details).toMatchObject({ reclaimable: 1 });
	});
});

describe("reclaim, asked from a worktree beside the main checkout", () => {
	it("takes nothing where only the main checkout stands beside it, and says why it stays", async () => {
		const stood = await treeBeside("stood");

		const answer = await work({ action: "reclaim", tree: stood });

		expect(answer.text).toBe(
			[
				`${GLYPH.clean} No tree beside ${displayPath(stood)} is going spare, against main.`,
				`   ${GLYPH.refused} ${displayPath(checkout())}: ${HANGS_OFF}`,
			].join("\n"),
		);
		expect(answer.details).toEqual({ ok: true, reclaimed: 0, setAside: 0 });
		expect(
			existsSync(join(checkout(), "README.md")),
			"the main checkout's files are kept",
		).toBe(true);
	});

	it("takes the tree nothing holds, and leaves the main checkout and the tree asked from", async () => {
		const stood = await treeBeside("stood");
		const spare = await treeBeside("spare");

		const answer = await work({ action: "reclaim", tree: stood });

		expect(answer.text).toContain(
			`${GLYPH.named} Took back 1 tree beside ${displayPath(stood)}.`,
		);
		expect(answer.text).not.toContain(displayPath(checkout()));
		expect(answer.details).toEqual({
			ok: true,
			reclaimed: 1,
			setAside: 0,
			reclaimedPaths: [spare],
		});
		expect(existsSync(spare), `${spare} is taken back`).toBe(false);
		expect(
			existsSync(join(checkout(), "README.md")),
			"the main checkout's files are kept",
		).toBe(true);
		expect(
			existsSync(join(stood, "README.md")),
			"the files of the tree asked from are kept",
		).toBe(true);
	});
});
