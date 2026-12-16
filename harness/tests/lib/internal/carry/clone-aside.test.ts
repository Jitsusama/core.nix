/**
 * The folder an arrival made for a tree it then couldn't put there:
 * taken out only while it is empty, and said, never thrown, where the
 * disk won't let it go. Another's work can come to lie in it only in
 * the instant between its making and its taking out, which no arrival
 * in a test can be made to hit, so it is asked here directly.
 */

import { chmodSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	claimedFor,
	emptied,
} from "../../../../lib/internal/carry/clone-aside.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
const shut: string[] = [];
afterEach(() => {
	for (const one of shut.splice(0)) chmodSync(one, 0o755);
	removeAll(made);
});

describe("a folder an arrival made for a tree it couldn't put there", () => {
	it("is taken out where it is empty, with nothing said", () => {
		const app = join(folder(made, "trees"), "app");
		mkdirSync(app);

		expect(emptied(app)).toBeUndefined();
		expect(existsSync(app), "it still stands").toBe(false);
	});

	it("is left, with nothing said, where another's work came to lie in it", () => {
		const app = join(folder(made, "trees"), "app");
		mkdirSync(join(app, "other"), { recursive: true });

		expect(emptied(app)).toBeUndefined();
		expect(readdirSync(app)).toEqual(["other"]);
	});

	it("has nothing said of it where it is already gone", () => {
		const app = join(folder(made, "trees"), "app");

		expect(emptied(app)).toBeUndefined();
	});

	it("is said as left empty, and why, where the disk won't let it go", () => {
		const trees = folder(made, "trees");
		const app = join(trees, "app");
		mkdirSync(app);
		chmodSync(trees, 0o555);
		shut.push(trees);

		expect(emptied(app)).toMatch(
			new RegExp(
				`^the folder it made at ${app} is left empty, since it couldn't be taken out: .*EACCES`,
			),
		);
		expect(existsSync(app), "it still stands").toBe(true);
	});
});

describe("the folder an arrival clones a tree into", () => {
	it("is made under the next millisecond's name where this one's is taken", () => {
		const src = join(folder(made, "arriving"), "src");

		const first = claimedFor(src, 1000);
		const second = claimedFor(src, 1000);

		expect(first).toEqual({ at: `${src}.cloning-${process.pid}-1000` });
		expect(second).toEqual({ at: `${src}.cloning-${process.pid}-1001` });
		expect(
			[first, second].map((one) => "at" in one && existsSync(one.at)),
			"each stands",
		).toEqual([true, true]);
	});

	it("is refused, naming the last name tried, once 64 later names are taken too", () => {
		const src = join(folder(made, "arriving"), "src");
		const taken = Array.from({ length: 65 }, (_, later) =>
			claimedFor(src, 1000 + later),
		);

		const refused = claimedFor(src, 1000);

		expect(
			taken.filter((one) => "refused" in one),
			"refused while names were left",
		).toEqual([]);
		expect(refused).toEqual({
			refused: expect.stringMatching(
				new RegExp(
					`^Its clone couldn't be made at ${src}\\.cloning-${process.pid}-1064: .*EEXIST`,
				),
			),
		});
	});

	it("is refused at once where its name can't be made for another reason", () => {
		const arriving = folder(made, "arriving");
		chmodSync(arriving, 0o555);
		shut.push(arriving);

		expect(claimedFor(join(arriving, "src"), 1000)).toEqual({
			refused: expect.stringMatching(
				new RegExp(
					`^Its clone couldn't be made at ${arriving}/src\\.cloning-${process.pid}-1000: .*EACCES`,
				),
			),
		});
	});
});
