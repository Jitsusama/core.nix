/**
 * The top of a tree an arrival made, laid by itself: which folder is
 * set, what it is known again by, and what is said where it can't be.
 */

import { chmodSync, mkdirSync, statSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { standsAs } from "../../../../lib/internal/carry/stands-as.ts";
import { topLaid } from "../../../../lib/internal/carry/tree-top.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Every bit of the mode of the folder at `path`, the set ones too. */
const modeOf = (path: string) => (statSync(path).mode & 0o7777).toString(8);

/** A folder `name` at `mode` in `within`, and what it stands as. */
function standing(within: string, name: string, mode: number) {
	const at = join(within, name);
	mkdirSync(at);
	chmodSync(at, mode);
	return { at, as: standsAs(at) };
}

/** How the line begins where a top couldn't be laid. */
const SHUT = "Its top couldn't be laid for another account to enter: ";

describe("the top an arrival lays, where it is the folder held", () => {
	it("sets the folder held, whatever its place names", () => {
		const trees = folder(made, "trees");
		const held = standing(trees, "held", 0o700);
		const named = standing(trees, "named", 0o700);

		const said = topLaid({ at: held.at }, named.at, undefined, held.as);

		expect(said).toBeUndefined();
		expect([modeOf(held.at), modeOf(named.at)]).toEqual(["711", "700"]);
	});

	it.each([
		["one it made is set whole and keeps a set bit", 0o1755, true, "1711"],
		[
			"one that stood keeps a set bit and gains entering",
			0o1700,
			false,
			"1711",
		],
		[
			"one swapped for the one it made only gains entering",
			0o750,
			false,
			"751",
		],
	])("%s", (_what, stood, its, laid) => {
		const trees = folder(made, "trees");
		const held = standing(trees, "held", stood);
		const made_ = its ? held.as : undefined;

		expect(topLaid({ at: held.at }, held.at, undefined, made_)).toBeUndefined();

		expect(modeOf(held.at)).toBe(laid);
	});
});

describe("the top an arrival lays, where the tree is its own top", () => {
	it("is set whole where the folder under its name is the one it made", () => {
		const trees = folder(made, "trees");
		const tree = standing(trees, "app", 0o755);

		expect(topLaid({ at: trees }, trees, "app", tree.as)).toBeUndefined();

		expect(modeOf(tree.at)).toBe("711");
	});

	it("is never set through a link put under its name", () => {
		const trees = folder(made, "trees");
		const led = standing(folder(made, "elsewhere"), "led-to", 0o700);
		symlinkSync(led.at, join(trees, "app"));

		const said = topLaid({ at: trees }, "/the/place", "app", led.as);

		expect(said?.startsWith(SHUT), "the line says it couldn't be").toBe(true);
		expect(said, "by its place, not the folder held").toContain("/the/place");
		expect(said).not.toContain(trees);
		expect(modeOf(led.at), "what it leads to is as it was").toBe("700");
	});

	it("leaves another folder that stands under its name by now", () => {
		const trees = folder(made, "trees");
		const mine = standing(trees, "moved-aside", 0o755);
		const other = standing(trees, "app", 0o700);

		const said = topLaid({ at: trees }, trees, "app", mine.as);

		expect(said).toBe(
			`${SHUT}another folder than the one this arrival made stands under its name by now. Until it can be entered, the node can't start a session standing in it again after a boot.`,
		);
		expect([modeOf(other.at), modeOf(mine.at)]).toEqual(["700", "755"]);
	});

	it("says so where nothing stands under its name", () => {
		const trees = folder(made, "trees");

		const said = topLaid({ at: trees }, trees, "gone", "1:1");

		expect(said?.startsWith(`${SHUT}ENOENT`), "it says why").toBe(true);
	});
});
