/**
 * The hand a carry starts for each tree it leaves a cloud room with,
 * as it is started: node running pi-carry as it stands, a process a
 * tree (lib/internal/carry/tree-hand.ts). What the hands carry is
 * what the carry itself packs, and one given no file a carry wrote
 * packs nothing.
 */

import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import { treeHands } from "../../../../lib/internal/carry/tree-hand.ts";
import { HANDS_FROM } from "../../../../lib/internal/carry/trees-packed.ts";
import { PI_CARRY } from "../../../scripts/support/carry-machines.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
	worktreesOf,
} from "./support/machines.ts";
import { roomOf, TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The name and the bytes of each file in `stage`, in order. */
function staged(stage: string): [string, number][] {
	return readdirSync(stage, { recursive: true, encoding: "utf8" })
		.sort()
		.map((name): [string, number] => [name, statSync(join(stage, name)).size])
		.filter(([name]) => name.endsWith(".bundle") || name.endsWith(".patch"));
}

describe("a tree packed by a process of its own", () => {
	it("goes as the carry itself packs it: the same done file, the same bundles and patches", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const checkout = await cloneAt(origin, join(room.home, "src", "origin"));
		const { trees } = await worktreesOf(
			checkout,
			join(room.home, TREES),
			HANDS_FROM,
		);
		const carrying = (into: string) => ({
			exec,
			into,
			home: room.home,
			quest: QUEST,
			session: { id: SESSION, cwd: trees[0] ?? room.home },
			trees,
			room,
		});
		const itself = join(folder(made, "itself"), QUEST, "handover", "room");
		const byHands = join(folder(made, "hands"), QUEST, "handover", "room");

		const alone = await carryAway(carrying(itself));
		const handed = await carryAway({
			...carrying(byHands),
			hands: treeHands(exec, "node", PI_CARRY),
		});

		expect(
			handed.trees.map((one) => [one.kind, one.path]),
			"each carried by its hand",
		).toEqual(trees.map((tree) => ["carried", tree]));
		expect(handed.handover.trees, "the trees its done file names").toEqual(
			alone.handover.trees,
		);
		expect(staged(byHands), "the files staged").toEqual(staged(itself));
		expect(staged(byHands).length, "bundles and patches staged").toBe(
			2 * HANDS_FROM,
		);
	}, 120_000);

	it("packs nothing and ends as asked wrongly where its file is none a carry wrote", async () => {
		const none = join(folder(made, "none"), "given.json");

		const ran = await exec("node", [PI_CARRY, "packs-tree", none]);

		expect([ran.code, ran.stdout]).toEqual([ASKED_WRONGLY, ""]);
		expect(ran.stderr).toContain(
			"packs-tree takes the file its carry wrote for it",
		);
	}, 60_000);
});
