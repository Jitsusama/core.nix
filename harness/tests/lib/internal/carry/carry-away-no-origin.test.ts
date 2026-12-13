/**
 * Carrying away a tree that names no origin, through real git.
 *
 * A tree is handed on with where its origin is, which the machine it
 * arrives on clones or fetches from, and a done file that names a
 * tree with none is read there as no done file at all: the session
 * and every other tree of the carry with it. So such a tree is
 * refused where it leaves, whether its origin's key is unset or
 * written with nothing after it.
 */

import { readdirSync } from "node:fs";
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

describe("carrying away a tree that names no origin", () => {
	it.each([
		["unset", ["--unset", "remote.origin.url"]],
		["written empty", ["remote.origin.url", ""]],
		["written as spaces", ["remote.origin.url", "  "]],
	])(
		"refuses one whose origin is %s, and writes a done file its reader takes",
		async (_how, naming) => {
			const origin = await bareOrigin(made);
			const home = folder(made, "home");
			const tree = await cloneAt(origin, join(home, "src", "app"));
			const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
			await git(tree, "checkout", "-q", "-b", "topic");
			await commit(tree, "work.txt", "unpushed\n");
			await git(tree, "config", ...naming);

			const carried = await carryAway({
				exec,
				into,
				home,
				quest: QUEST,
				session: { id: "s-no-origin", cwd: home },
				trees: [tree],
			});

			expect(
				readHandover(carried.file)?.trees,
				"the done file is read where it arrives, naming no such tree",
			).toEqual([]);
			expect(carried.trees, "it is refused where it leaves").toEqual([
				{
					kind: "refused",
					path: tree,
					why: "It has no origin, so the other machine has nowhere to clone it from.",
				},
			]);
			expect(
				readdirSync(into).filter((name) => /\.(bundle|patch)$/.test(name)),
				"and neither a bundle nor a patch of it is left to send",
			).toEqual([]);
		},
	);
});
