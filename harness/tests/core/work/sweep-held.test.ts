/**
 * The one file that holds a machine's whole sweep to listing: when it
 * reads as standing, what it says of itself, and that doubt holds.
 * Then the tree sweep under it: held as it begins it reads and takes
 * nothing, and a hold laid part-way stops every take still to come,
 * the branch and dev-shell drops included, which stand down for
 * nothing else.
 */

import {
	existsSync,
	lstatSync,
	lutimesSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { DEV_SHELL_IDLE_MS } from "../../../lib/core/work/dev-shell-roots.ts";
import { PUSHED_SETTLE_MS } from "../../../lib/core/work/sweep.ts";
import {
	heldLine,
	SWEEP_HELD_FILE,
	sweepHeld,
} from "../../../lib/core/work/sweep-held.ts";
import { git } from "../../support/git-fixture.ts";
import { disposeAll, exec, RUNNING, setUp } from "./support/sweep-live.ts";

let state = "";

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "sweep-held-"));
});

afterEach(async () => {
	rmSync(state, { recursive: true, force: true });
	await disposeAll();
});

const HOLD = "the hold laid at /state/work/sweep-list-only";

/** A hold laid once the run has begun: no hold at its first look, one at every look after. */
function laidOnceItBegan(): { heldFor: () => string | undefined } {
	let looked = 0;
	return {
		heldFor: () => {
			looked += 1;
			return looked > 1 ? HOLD : undefined;
		},
	};
}

it("reads nothing, takes nothing and rests nobody where the hold stands as a tree sweep begins", async () => {
	const { cut, lockPath, sweep } = await setUp();
	const tree = await cut("done", ["-b", "done", "@", "main"]);
	let asked = 0;
	const counting: Exec = (command, args) => {
		asked += 1;
		return exec(command, args);
	};

	const outcome = await sweep([], undefined, {
		exec: counting,
		heldFor: () => HOLD,
	});

	expect(outcome.stoodDownFor, "what it stood down for").toBe(HOLD);
	expect(outcome.taken, "what it took").toEqual([]);
	expect(asked, "how many commands it ran").toBe(0);
	expect(existsSync(tree), "the ended tree stands").toBe(true);
	expect(existsSync(`${lockPath}.ended`), "it rests nobody").toBe(false);
});

it("takes no ended tree once a hold is laid part-way through a tree sweep", async () => {
	const { cut, sweep } = await setUp();
	const tree = await cut("done", ["-b", "done", "@", "main"]);

	const outcome = await sweep([], undefined, laidOnceItBegan());

	expect(outcome.stoodDownFor, "what it stood down for").toBe(HOLD);
	expect(outcome.taken, "what it took").toEqual([]);
	expect(existsSync(tree), "the ended tree stands").toBe(true);
});

it("drops no settled branch once a hold is laid part-way through a tree sweep", async () => {
	const { main, cut, sweep } = await setUp();
	await cut("live", ["-b", "live", "@", "main"], [RUNNING]);
	await git(main, "branch", "jg/old", "main");
	const then = new Date(Date.now() - 2 * PUSHED_SETTLE_MS);
	utimesSync(join(main, ".git", "logs", "refs", "heads", "jg/old"), then, then);

	const outcome = await sweep([], undefined, laidOnceItBegan());

	expect(outcome.branches, "the branches it dropped").toEqual([]);
	const left = await git(main, "for-each-ref", "refs/heads/jg/old");
	expect(left.trim(), "the settled branch stands").not.toBe("");
});

it("drops no dev-shell root once a hold is laid part-way through a tree sweep", async () => {
	const { cut, sweep } = await setUp();
	const tree = await cut("live", ["-b", "live", "@", "main"], [RUNNING]);
	const inputs = join(tree, ".direnv", "flake-inputs");
	mkdirSync(inputs, { recursive: true });
	const root = join(inputs, "nixpkgs-source");
	symlinkSync(`/nix/store/${"a".repeat(32)}-source`, root);
	const when = new Date(Date.now() - DEV_SHELL_IDLE_MS - 60_000);
	lutimesSync(root, when, when);

	const outcome = await sweep([], undefined, laidOnceItBegan());

	expect(outcome.dropped, "the roots it dropped").toEqual([]);
	expect(lstatSync(root).isSymbolicLink(), "the root stands").toBe(true);
});

it("holds nothing where no file stands", () => {
	expect(sweepHeld(state)).toBeUndefined();
});

it("is named sweep-list-only, in the work state folder", () => {
	expect(SWEEP_HELD_FILE).toBe("sweep-list-only");
});

it("holds while the file stands, and says its first line with what lifts it", () => {
	const file = join(state, "sweep-list-only");
	writeFileSync(file, "the rest's keeper, for sixteen days off.\nmore\n");

	expect(sweepHeld(state)).toEqual({
		why: `while ${file} stands, which says: the rest's keeper, for sixteen days off`,
		once: "that file is removed",
		laid: `the hold laid at ${file}`,
	});
});

it("holds by an empty file, saying no line of it", () => {
	const file = join(state, "sweep-list-only");
	writeFileSync(file, "");

	expect(sweepHeld(state)?.why).toBe(`while ${file} stands`);
});

it("holds by anything at the name, a folder or a link that leads nowhere", () => {
	mkdirSync(join(state, "sweep-list-only"));
	expect(sweepHeld(state)?.once).toBe("that file is removed");
	rmSync(join(state, "sweep-list-only"), { recursive: true });
	symlinkSync(join(state, "nowhere"), join(state, "sweep-list-only"));
	expect(sweepHeld(state)?.once).toBe("that file is removed");
});

it("holds where it can't be told whether the file stands", () => {
	// A plain file where the state folder would be: the name can't be looked at.
	const plain = join(state, "plain");
	writeFileSync(plain, "");

	const held = sweepHeld(plain);

	expect(held?.laid).toBe(
		`a hold at ${join(plain, "sweep-list-only")} that couldn't be read`,
	);
	expect(held?.once).toBe("it can be read, and no such file stands,");
});

it("gives a pass its one line under the hold", () => {
	const file = join(state, "sweep-list-only");
	writeFileSync(file, "why\n");
	const held = sweepHeld(state);
	if (held === undefined) throw new Error("no hold read");

	expect(heldLine("kept work", held)).toBe(
		`kept work: this machine's sweep is held to listing, so this pass takes nothing, while ${file} stands, which says: why; a pass once that file is removed takes as before.`,
	);
});
