/**
 * Carrying away a tree that names no origin, through real git.
 *
 * A tree is handed on with where its origin is, which the machine it
 * arrives on clones or fetches from, and a done file that names a
 * tree with none is read there as no done file at all: the session
 * and every other tree of the carry with it. So such a tree is
 * refused where it leaves, whether its origin's key is unset or
 * written with nothing after it, and the rest of its carry is read.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-CARRY1";
const UNSET =
	"It has no origin, so the other machine has nowhere to clone it from.";
const EMPTY =
	"Its origin is written with no address, so the other machine has nowhere to clone it from.";

const HELPER =
	"Its origin names a program for git to start, which no machine takes from a done file, so it isn't carried: point its origin at an address git reaches itself first.";

/** A clone of `origin` under `home`, on a branch with work to carry. */
async function working(origin: string, home: string, name: string) {
	const tree = await cloneAt(origin, join(home, "src", name));
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	return tree;
}

describe("carrying away a tree that names no origin", () => {
	it.each([
		["unset", ["--unset", "remote.origin.url"], UNSET],
		["written empty", ["remote.origin.url", ""], EMPTY],
		["written as spaces", ["remote.origin.url", "  "], EMPTY],
		// Every arrival refuses it, so it stays where its work is.
		[
			"one that names a program for git to start",
			["remote.origin.url", "hg::https://example.com/app"],
			HELPER,
		],
	])(
		"refuses one whose origin is %s, and the rest of its carry is read",
		async (_how, naming, why) => {
			const origin = await bareOrigin(made);
			const home = folder(made, "home");
			const tree = await working(origin, home, "app");
			const beside = await working(origin, home, "lib");
			const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
			const file = join(folder(made, "sessions"), "2026-11-07_s-1.jsonl");
			writeFileSync(file, '{"type":"session","id":"s-1"}\n');
			await git(tree, "config", ...naming);

			const carried = await carryAway({
				exec,
				into,
				home,
				quest: QUEST,
				session: { id: "s-1", cwd: home, file },
				trees: [tree, beside],
			});

			const done = readHandover(carried.file);
			expect(
				done?.trees.map((handed) => handed.path),
				"the done file is read where it arrives, naming the tree beside it alone",
			).toEqual(["~/src/lib"]);
			expect(done?.sessionFile, "and the session's file").toBe(
				"2026-11-07_s-1.jsonl",
			);
			expect(carried.trees[0], "it is refused where it leaves").toEqual({
				kind: "refused",
				path: tree,
				why,
			});
		},
	);
});
