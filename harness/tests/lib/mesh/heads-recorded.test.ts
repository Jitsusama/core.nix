/**
 * Other cells' pushed heads read from the changes each hypha's record
 * holds, and a session's own trees read from its hypha's record.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { serializeQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { joinedHeads, MOST_HEADS } from "../../../lib/mesh/heads.ts";
import {
	changeIsOf,
	recordedBranches,
	recordedHeads,
	recordedTrees,
} from "../../../lib/mesh/heads-recorded.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { fileFrom, questHeld } from "../../support/kept-changes.ts";
import { presence as published } from "./presence/support/presences.ts";

const REPO = "github:kestrel/skiff";
const MINE = "QEST-20261201-MINE01";
const THEIRS = "QEST-20261201-THEIRS";
const NOON = Date.parse("2026-12-16T12:00:00Z");

const pull = (number: number, repo = "kestrel/skiff") =>
	`https://github.com/${repo}/pull/${number}`;
const open = (head: string) => ({
	state: "open" as const,
	readAt: NOON,
	base: "main",
	head,
});

/** A peer's presence under `session`, answering to it in capitals. */
const presence = (session: string, over: Partial<Presence> = {}): Presence =>
	published({ session, addresses: [session.toUpperCase()], ...over });

let hyphae: string;
beforeEach(() => {
	hyphae = mkdtempSync(join(tmpdir(), "heads-recorded-"));
});
afterEach(() => rmSync(hyphae, { recursive: true, force: true }));

/** Have `machine` say, beside the record of `hypha`, the changes it keeps. */
const says = (
	hypha: string,
	machine: string,
	changes: Parameters<typeof fileFrom>[3],
) =>
	fileFrom(questHeld(hyphae, hypha), hypha, machine, changes, {
		written: NOON,
	});

describe("whether a change is of a repository", () => {
	/** The repositories, of `repos`, that the seventh pull request of kestrel's skiff is of. */
	const takenBy = (repos: readonly string[], url = pull(7)) =>
		repos.filter((repo) => changeIsOf(repo, url));

	it("takes a pull request of the repository a tree names, in any case", () => {
		const repos = [REPO, "github:Kestrel/Skiff"];

		expect(takenBy(repos)).toEqual(repos);
	});

	it("takes no other repository's, and none of a repository on another host", () => {
		expect(
			takenBy([
				"github:kestrel/skiff-two",
				"github:osprey/skiff",
				"local:skiff",
			]),
		).toEqual([]);
		expect(takenBy([REPO], pull(7, "kestrel/skiff-two"))).toEqual([]);
	});
});

describe("the branches a hypha's open changes are on", () => {
	it("reads every machine's file, and only an open change of the repository", () => {
		says(THEIRS, "kestrel", [
			{ url: pull(1), stands: open("one") },
			{ url: pull(2), stands: { ...open("landed"), state: "merged" } },
			{ url: pull(3, "kestrel/tern"), stands: open("elsewhere") },
			{ url: pull(4) },
		]);
		says(THEIRS, "osprey", [{ url: pull(5), stands: open("another") }]);

		expect(recordedBranches(hyphae, THEIRS, REPO, NOON)).toEqual([
			"another",
			"one",
		]);
	});

	it("takes no branch whose name could read as an option", () => {
		says(THEIRS, "kestrel", [
			{ url: pull(1), stands: open("--upload-pack=x") },
		]);

		expect(recordedBranches(hyphae, THEIRS, REPO, NOON)).toEqual([]);
	});

	it("reads nothing for a hypha with no record here, or a name that is no hypha's", () => {
		expect(recordedBranches(hyphae, THEIRS, REPO, NOON)).toEqual([]);
		expect(recordedBranches(hyphae, "../elsewhere", REPO, NOON)).toEqual([]);
	});
});

describe("the heads other hyphae's records name", () => {
	const self = { session: "self", hypha: MINE };

	it("names each branch with the sessions on its hypha, on whatever machine", () => {
		says(THEIRS, "osprey", [{ url: pull(1), stands: open("theirs") }]);

		const heads = recordedHeads(
			self,
			hyphae,
			REPO,
			new Set(),
			[
				presence("self", { quest: MINE }),
				presence("far", { quest: THEIRS, machine: "osprey" }),
				presence("near", { quest: THEIRS }),
			],
			NOON,
		);

		expect(heads).toEqual([
			{
				branch: "theirs",
				cells: [{ address: "FAR", machine: "osprey" }, { address: "NEAR" }],
			},
		]);
	});

	it("leaves out the session's own hypha, its own branches and a session that ended", () => {
		says(MINE, "kestrel", [{ url: pull(1), stands: open("stacked") }]);
		says(THEIRS, "kestrel", [
			{ url: pull(2), stands: open("mine") },
			{ url: pull(3), stands: open("left") },
		]);

		const heads = recordedHeads(
			self,
			hyphae,
			REPO,
			new Set(["mine"]),
			[
				presence("beside", { quest: MINE }),
				presence("gone", {
					quest: THEIRS,
					ended: "2026-12-16T04:00:00.000Z",
				}),
			],
			NOON,
		);

		expect(heads).toEqual([]);
	});
});

describe("the trees a hypha's record names", () => {
	it("names each tree's folder, and none where there is no record", () => {
		const dir = join(hyphae, MINE);
		mkdirSync(dir, { recursive: true });
		writeFileSync(
			join(dir, "README.md"),
			`${serializeQuestFrontMatter({
				id: MINE,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-12-01",
				updated: "2026-12-01",
				aliases: [],
				sessions: [],
				trees: [{ path: "/skiff/tree", providerId: "git", host: hostname() }],
			})}\n# Mine\n`,
		);

		expect(recordedTrees(hyphae, MINE)).toEqual(["/skiff/tree"]);
		expect(recordedTrees(hyphae, THEIRS)).toEqual([]);
	});
});

describe("several readings of other cells' branches as one", () => {
	it("names a branch once with every cell on it, keeping a machine where one reading says it", () => {
		const heads = joinedHeads(
			[{ branch: "two", cells: [{ address: "B" }, { address: "A" }] }],
			[
				{ branch: "two", cells: [{ address: "A", machine: "osprey" }] },
				{ branch: "one", cells: [{ address: "C" }] },
			],
		);

		expect(heads).toEqual([
			{ branch: "one", cells: [{ address: "C" }] },
			{
				branch: "two",
				cells: [{ address: "A", machine: "osprey" }, { address: "B" }],
			},
		]);
	});

	it("keeps the change a branch was proposed as beside the cells another reading names", () => {
		const heads = joinedHeads(
			[{ branch: "two", cells: [{ address: "A" }] }],
			[
				{ branch: "two", cells: [], change: 7 },
				{ branch: "one", cells: [], change: 9 },
			],
		);

		expect(heads).toEqual([
			{ branch: "one", cells: [], change: 9 },
			{ branch: "two", cells: [{ address: "A" }], change: 7 },
		]);
	});

	it("weighs no more branches than one asking may, an earlier reading's first", () => {
		const many = Array.from({ length: MOST_HEADS + 5 }, (_, at) => ({
			branch: `b${String(at).padStart(4, "0")}`,
			cells: [{ address: "A" }],
		}));
		const first = [{ branch: "z-pushed", cells: [{ address: "B" }] }];

		const heads = joinedHeads(first, many);

		expect(heads).toHaveLength(MOST_HEADS);
		expect(heads.at(-1)).toEqual(first[0]);
	});
});
