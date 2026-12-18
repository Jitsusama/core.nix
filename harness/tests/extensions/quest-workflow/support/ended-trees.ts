/**
 * What the tests of the machine's sweep of ended hyphae's trees share:
 * one pass run as a sweep's unit runs it, with a node's reader a case
 * answers for, no cell present and no presence file unread unless the
 * case says, and the hyphae those passes judge. Importing this sets up
 * the fresh root of `sealed-trees.ts` around every test in the file.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
	type EndedTreesAsking,
	endedTreesPass,
} from "../../../../extensions/quest-workflow/sessions/trees/ended-trees-swept.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { LISTED_FIRST_MS } from "../../../../lib/core/work/listed-first.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../../lib/core/work/sweep-numbers.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { listTreesOnQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { succeeded } from "../_helpers.ts";
import {
	fixture,
	machine,
	questWithTrees,
	type Releasing,
} from "./sealed-trees.ts";

export const MIB = 1024 * 1024;

/** The moment the hyphae of these cases are made at. */
export const MADE = Date.now();

/**
 * A moment past which a hypha made now has had no live cell for the
 * bound: a hypha counts from the end of the day it began.
 */
export const A_WEEK_ON = MADE + SESSIONLESS_HYPHA_MS + 2 * LISTED_FIRST_MS;

/** The reader the system's own profile holds, as these cases name it. */
export const READER = "/run/current-system/sw/bin/mycelium";

/** A session whose presence file a case leaves torn. */
export const TORN = "01a24551-25de-7528-af05-ab00eba482f1";

/** That session's presence file, which the cases that name it leave holding no presence. */
export const tornFile = () => join(fixture.root, "presence", `${TORN}.json`);

/** A sight of the mesh in which that file alone reads as no presence. */
export const tornSight = () => ({ unread: () => [tornFile()] });

/** An end as a node that watched a session leave notes it. */
export const WATCHED_END = { is: "ended", by: ["seat", "spoke"] };

/** What a pass said, what it wrote to the sweep's log, and each run of the node's reader. */
export interface Heard {
	told: string[];
	logged: Record<string, unknown>[];
	asked: string[][];
}

/** What a case says of one pass beside what the pass itself is asked with. */
export interface Over extends Partial<EndedTreesAsking> {
	sight?: Partial<EndedTreesAsking["sight"]>;
	/** How the node says a session stands, by its id; `unknown` of any other. */
	stands?: Record<string, unknown>;
	/** How a second realm's node says one stands, where the machine runs two. */
	elsewhere?: Record<string, unknown>;
	/** What the node's reader ends as, where it fails. */
	fails?: { code: number; stderr: string };
}

/** The worker socket the cases' machine lays, in the folder it lays them in. */
export const workerSocket = () =>
	join(fixture.root, "workers", "work-worker.sock");

/** The worker socket of a second realm's node, where a case has the machine run two. */
export const otherSocket = () =>
	join(fixture.root, "workers", "home-worker.sock");

/** Where the cases keep the file that holds a machine's passes to listing. */
export const holdFile = () => join(fixture.root, "hypha-trees-list-only");

/** The line a pass opens on while the file at `file` holds the machine, saying `says`. */
export const heldLine = (file: string, says = ""): string =>
	`hypha trees: this machine's passes only list, writing no list and releasing nothing, while ${file} stands${says === "" ? "" : `, which says: ${says}`}; a pass once that file is removed releases each tree first listed a day or more before, and lists the rest for a day first.`;

/** The line a pass ends on, of `trees` trees and `cells` cells read present. */
export const countedLine = (
	trees: number,
	released: number,
	cells = 0,
): string =>
	`hypha trees: this machine holds ${trees} ${trees === 1 ? "tree" : "trees"} of hyphae that are sealed or have had no live cell for seven days, ${5 * trees} MB counted, with ${cells} ${cells === 1 ? "cell" : "cells"} read present on its mesh: this pass released ${released}, and 0 stay, said above with why.`;

/**
 * One pass at `now`, as a sweep's unit runs it: its environment names
 * no realm, the machine lays one worker socket, the node's reader
 * answers `unknown` of every session, and no cell is present, unless
 * `over` says.
 */
export async function pass(
	now: number,
	{ stands = {}, elsewhere, fails, ...over }: Over = {},
): Promise<Heard> {
	const heard: Heard = { told: [], logged: [], asked: [] };
	clearDiscoveryCache();
	mkdirSync(join(fixture.root, "workers"), { recursive: true });
	writeFileSync(workerSocket(), "");
	if (elsewhere) writeFileSync(otherSocket(), "");
	const exec: Exec = async (command, args) => {
		heard.asked.push([command, ...args]);
		if (fails) return { code: fails.code, stdout: "", stderr: fails.stderr };
		const ids = args.slice(args.indexOf("--") + 1);
		const node = args.includes(otherSocket()) ? (elsewhere ?? {}) : stands;
		const said = ids.map((id) => [id, node[id] ?? { is: "unknown" }]);
		return {
			code: 0,
			stdout: JSON.stringify(Object.fromEntries(said)),
			stderr: "",
		};
	};
	await endedTreesPass({
		questsRoot: join(fixture.root, "quests"),
		listOnly: false,
		tell: (line) => heard.told.push(line),
		log: (line) => heard.logged.push(line),
		listedAt: join(fixture.root, "hypha-trees-listed.json"),
		heldAt: holdFile(),
		env: {
			XDG_RUNTIME_DIR: fixture.root,
			XDG_STATE_HOME: join(fixture.root, "names-no-realm"),
		},
		frees: () => undefined,
		...over,
		sight: {
			now: () => now,
			node: {
				reader: () => READER,
				workers: join(fixture.root, "workers"),
				exec,
			},
			presences: () => [],
			unread: () => [],
			records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
			state: (questsRoot) =>
				createQuestState({
					questsRoot,
					standsWithin: async (path, own) => {
						const said = await machine.stands(path, own);
						return typeof said === "string" ? { why: said, live: false } : said;
					},
					sessionRuns: () => undefined,
				}),
			measured: async () => ({ files: 3, bytes: 5 * MIB, more: false }),
			...over.sight,
		},
	});
	return heard;
}

/** A sealed hypha whose one tree its sealing left standing, nobody within it now. */
export async function sealedWithATreeLeft(releasing?: Releasing) {
	const made = await questWithTrees(releasing);
	await made.attach("sess-inside");
	succeeded(await made.seal("conclude"));
	succeeded(
		await made.act({ action: "session-detach", sessionId: "sess-inside" }),
	);
	return made;
}

/** A live hypha with its tree, the session that made it gone from it. */
export async function liveWithATree(releasing?: Releasing) {
	const made = await questWithTrees(releasing);
	const id = made.state.questId ?? "";
	succeeded(await made.act({ action: "session-detach", sessionId: "sess-1" }));
	return { ...made, id };
}

/** Whether the folder at `path` stands or is gone. */
export const standing = (path: string): string =>
	existsSync(path) ? "stands" : "gone";

/** The paths the hypha at `questDir` still lists. */
export function listedBy(questDir: string | null): string[] {
	const listing = listTreesOnQuest(questDir ?? "");
	return listing.ok ? listing.trees.map((tree) => tree.path) : [];
}

/** A sealed hypha with a tree for each of `names` left standing, nobody within them now. */
export async function questWithTreesSealed(
	names: readonly string[],
	releasing?: Releasing,
) {
	const made = await questWithTrees(releasing, names);
	for (const name of names) {
		await made.attach(`sess-${name}`, join(fixture.root, name));
	}
	succeeded(await made.seal("conclude"));
	for (const name of names) {
		succeeded(
			await made.act({ action: "session-detach", sessionId: `sess-${name}` }),
		);
	}
	return made;
}
