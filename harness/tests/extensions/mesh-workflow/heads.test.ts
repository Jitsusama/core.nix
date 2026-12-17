/**
 * A session told where its unmerged head clashes with another cell's:
 * asked beside its runs, said at the next prompt, kept once a cell in
 * its quest's record, and asked of the remote no more than is due.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	createHeads,
	HEADS_ASKED_EVERY_MS,
	type Heads,
} from "../../../extensions/mesh-workflow/peer/overlap/heads.ts";
import { type Exec, spawnExec } from "../../../lib/core/exec/index.ts";
import { serializeQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import {
	type HeadCell,
	MOST_HEADS,
	type OtherHead,
	UNNAMED_CELL,
} from "../../../lib/mesh/heads.ts";
import { overlapsOf } from "../../../lib/mesh/overlap.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { heldTreeAt } from "../../../lib/mesh/scope.ts";
import { git } from "../../support/git-fixture.ts";
import { fileFrom, questHeld } from "../../support/kept-changes.ts";
import {
	type RemoteHeads,
	remoteHeads,
	withLine,
	withLines,
} from "./support/remote-heads.ts";

const QUEST = "QEST-20261021-7M6JKG";

/** Another hypha, whose cells run where this session's machine is told no tree. */
const THEIRS = "QEST-20261021-THEIRS";

/** A pull request of the repository the session's tree is made to read as. */
const PULL = "https://github.com/kestrel/skiff/pull/7";

describe("a session's reading of where its head stands", () => {
	let remote: RemoteHeads;
	let quests: string;
	let clock: number;
	let held: string[] | undefined;
	const everyone: Presence[] = [];
	let down: boolean;
	const asked: string[][] = [];
	const real = spawnExec({ timeoutMs: 30_000 });
	const exec: Exec = (command, args) => {
		asked.push(args);
		return down && args.includes("ls-remote")
			? Promise.resolve({ code: 128, stdout: "", stderr: "no route" })
			: real(command, args);
	};
	const remoteAsked = () =>
		asked.filter((args) => args.includes("ls-remote")).length;
	/** The branches the host says open changes were proposed from, and its asks. */
	let proposed: OtherHead[];
	let hostAsked: string[];
	/** The cells a record names for a change, by its number, and the asks. */
	let holding: Record<number, HeadCell[]>;
	let holdersAsked: number[];
	/** Whether the node answers nothing of who holds a change. */
	let nodeSilent: boolean;

	const heads = (): Heads =>
		createHeads(
			{
				peer: { session: "self", quest: QUEST, signature: "7M6JKG" },
				paths: { quests },
				presences: { listed: async () => everyone },
			},
			{
				exec,
				trees: () => held,
				now: () => clock,
				proposed: async (_git, repo) => {
					hostAsked.push(repo);
					return proposed;
				},
				holders: async (_self, one) => {
					holdersAsked.push(one.change);
					return nodeSilent ? undefined : (holding[one.change] ?? []);
				},
			},
		);
	const looked = async (one: Heads) => {
		one.look();
		await one.looking();
	};
	/** Another cell's presence, holding a tree on `branch`. */
	const cell = (address: string, branch: string): Presence => ({
		session: address.toLowerCase(),
		addresses: [address],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-16T05:00:00.000Z",
		trees: [{ key: branch, repo: heldTreeAt(remote.mine)?.repo ?? "", branch }],
	});

	beforeEach(async () => {
		remote = await remoteHeads();
		quests = mkdtempSync(join(tmpdir(), "heads-quests-"));
		clock = Date.parse("2026-12-16T09:00:00.000Z");
		held = [remote.mine];
		down = false;
		everyone.length = 0;
		asked.length = 0;
		proposed = [];
		hostAsked = [];
		holding = {};
		holdersAsked = [];
		nodeSilent = false;
		await remote.land(remote.theirs, "same-line", {
			"shared.txt": withLine(2, "theirs"),
		});
		await remote.land(remote.mine, "mine", {
			"shared.txt": withLine(2, "mine"),
		});
		everyone.push(cell("ABC123", "same-line"));
	});

	afterEach(() => {
		remote.dispose();
		rmSync(quests, { recursive: true, force: true });
	});

	it("says nothing until an asking has ended, then names the cell, its branch and the path", async () => {
		const one = heads();
		expect(one.said()).toBeNull();

		await looked(one);

		expect(one.said()).toContain("ABC123, on same-line: shared.txt.");
	});

	it("names the change of a clashing head no cell it hears of is on", async () => {
		everyone.length = 0;
		proposed = [{ branch: "same-line", cells: [], change: 7 }];
		const one = heads();

		await looked(one);

		expect(one.said()).toContain(
			"the cell that proposed #7, on same-line: shared.txt.",
		);
		expect(hostAsked).toEqual([heldTreeAt(remote.mine)?.repo]);
	});

	it("names the cell a record says holds that change, asked once, and keeps the telling", async () => {
		everyone.length = 0;
		proposed = [{ branch: "same-line", cells: [], change: 7 }];
		holding = { 7: [{ address: "FAR123", machine: "osprey" }] };
		const one = heads();

		await looked(one);
		clock += HEADS_ASKED_EVERY_MS;
		await looked(one);

		expect(one.said()).toContain(
			"FAR123 (on osprey), on same-line: shared.txt.",
		);
		expect(one.said()).not.toContain(UNNAMED_CELL);
		expect(holdersAsked).toEqual([7]);
		expect(overlapsOf(join(quests, QUEST))).toMatchObject([
			{ kind: "told", about: "heads", with: ["FAR123"] },
		]);
	});

	it("asks the node again of a change only where it answered nothing", async () => {
		everyone.length = 0;
		proposed = [{ branch: "same-line", cells: [], change: 7 }];
		nodeSilent = true;
		const one = heads();

		await looked(one);
		nodeSilent = false;
		for (let asking = 0; asking < 2; asking += 1) {
			clock += HEADS_ASKED_EVERY_MS;
			await looked(one);
		}

		expect(holdersAsked).toEqual([7, 7]);
		expect(one.said()).toContain(UNNAMED_CELL);
	});

	it("asks the node of two changes an asking, and of the rest at the next", async () => {
		everyone.length = 0;
		for (const branch of ["same-line-2", "same-line-3"]) {
			await remote.land(remote.theirs, branch, {
				"shared.txt": withLine(2, branch),
			});
		}
		proposed = [
			{ branch: "same-line", cells: [], change: 7 },
			{ branch: "same-line-2", cells: [], change: 8 },
			{ branch: "same-line-3", cells: [], change: 9 },
		];
		const one = heads();

		await looked(one);
		const first = [...holdersAsked];
		clock += HEADS_ASKED_EVERY_MS;
		await looked(one);

		expect(first).toEqual([7, 8]);
		expect(holdersAsked).toEqual([7, 8, 9]);
	});

	it("asks of no change whose cell it hears of already", async () => {
		proposed = [{ branch: "same-line", cells: [], change: 7 }];
		const one = heads();

		await looked(one);

		expect(one.said()).toContain("ABC123, on same-line: shared.txt.");
		expect(holdersAsked).toEqual([]);
	});

	it("weighs a host's branch before the branches of trees that were never pushed", async () => {
		everyone.length = 0;
		for (let tree = 0; tree < MOST_HEADS; tree += 1) {
			everyone.push(cell(`TREE${tree}`, `a-tree-never-pushed-${tree}`));
		}
		proposed = [{ branch: "same-line", cells: [], change: 7 }];
		const one = heads();

		await looked(one);

		expect(one.said()).toContain(
			"the cell that proposed #7, on same-line: shared.txt.",
		);
	});

	it("asks the host nothing while its head holds nothing unmerged", async () => {
		await git(remote.mine, "checkout", "--quiet", "--detach", "origin/main");
		await git(remote.mine, "checkout", "--quiet", "-B", "mine");
		const one = heads();

		await looked(one);

		expect(one.said()).toBeNull();
		expect(hostAsked).toEqual([]);
	});

	it("keeps in the quest's record, once a cell, that its harness told it", async () => {
		const one = heads();
		await looked(one);
		clock += HEADS_ASKED_EVERY_MS;
		await looked(one);

		expect(overlapsOf(join(quests, QUEST))).toMatchObject([
			{
				kind: "told",
				about: "heads",
				cell: "7M6JKG",
				session: "self",
				with: ["ABC123"],
			},
		]);
	});

	it("tells the session of a file many cells change that its head changes most, and keeps that once", async () => {
		for (const [address, branch, at] of [
			["BBB111", "eight", 8],
			["CCC222", "ten", 10],
			["DDD333", "twelve", 12],
		] as const) {
			await remote.land(remote.theirs, branch, {
				"shared.txt": withLine(at, branch),
			});
			everyone.push(cell(address, branch));
		}
		await remote.land(remote.mine, "mine", {
			"shared.txt": withLines([4, 5, 6], "mine, where git joins it"),
		});
		const one = heads();

		await looked(one);
		clock += HEADS_ASKED_EVERY_MS;
		await looked(one);

		expect(one.said()).toContain(
			"shared.txt, changed too by ABC123, BBB111, CCC222, DDD333.",
		);
		expect(
			overlapsOf(join(quests, QUEST)).filter(
				(line) => line.about === "crowded",
			),
		).toMatchObject([
			{
				kind: "told",
				session: "self",
				with: ["ABC123", "BBB111", "CCC222", "DDD333"],
			},
		]);
	});

	it("asks the remote again only once its head has moved or the asking has aged", async () => {
		const one = heads();
		await looked(one);
		await looked(one);
		expect(remoteAsked(), "a head that stands, asked of lately").toBe(1);

		await remote.land(remote.mine, "mine", {
			"shared.txt": withLine(11, "mine, where git joins it"),
		});
		await looked(one);
		expect(remoteAsked(), "a head that moved").toBe(2);
		expect(one.said()).toBeNull();

		clock += HEADS_ASKED_EVERY_MS;
		await looked(one);
		expect(remoteAsked(), "an asking a quarter of an hour old").toBe(3);
	});

	it("asks nothing for a session whose trees aren't read yet, or that holds none", async () => {
		held = undefined;
		const one = heads();
		await looked(one);
		held = [];
		await looked(one);

		expect(one.said()).toBeNull();
		expect(asked).toEqual([]);
	});

	it("keeps what it last said where the remote can't be asked", async () => {
		const one = heads();
		await looked(one);
		const said = one.said();
		down = true;
		clock += HEADS_ASKED_EVERY_MS;

		await looked(one);

		expect(said).toContain("ABC123");
		expect(one.said()).toBe(said);
	});

	it("says nothing more once the session holds the tree no longer", async () => {
		const one = heads();
		await looked(one);
		held = [];

		await looked(one);

		expect(one.said()).toBeNull();
	});

	describe("for a session that has a fence", () => {
		/** The lines run inside the fence, and the folder each fence was laid in. */
		const lines: string[] = [];
		const laid: string[] = [];
		/** A reading whose session's fence runs each line in a shell here. */
		const fenced = (lays: boolean): Heads =>
			createHeads(
				{
					peer: { session: "self", quest: QUEST, signature: "7M6JKG" },
					paths: { quests },
					presences: { listed: async () => everyone },
				},
				{
					trees: () => held,
					now: () => clock,
					fenceOf: () => async (folder) => {
						laid.push(folder);
						if (!lays) return undefined;
						const said = async (line: string) => {
							lines.push(line);
							const ran = await real("bash", ["-c", line]);
							return {
								code: ran.code,
								bytes: ran.stdout.length,
								said: ran.stdout,
							};
						};
						return { said, into: async () => ({ code: 1, bytes: 0 }) };
					},
				},
			);

		beforeEach(() => {
			lines.length = 0;
			laid.length = 0;
		});

		it("runs its trees' git inside the fence, laid once in the tree", async () => {
			const one = fenced(true);

			await looked(one);

			expect(one.said()).toContain("ABC123, on same-line: shared.txt.");
			expect(laid).toEqual([remote.mine]);
			expect(
				lines.filter((line) => line.includes("ls-remote")),
				"the remote, asked inside the fence",
			).toHaveLength(1);
		});

		it("asks nothing out here, and says nothing, where the fence can't be laid", async () => {
			const one = fenced(false);

			await looked(one);

			expect(one.said()).toBeNull();
			expect(laid).toEqual([remote.mine]);
			expect(asked).toEqual([]);
		});
	});

	describe("read from the hyphae's records", () => {
		/** Have the session's tree read as a hosted repository's, still asked of the remote here. */
		const hosted = async () => {
			const origin = join(dirname(remote.mine), "origin.git");
			const url = "https://github.com/kestrel/skiff";
			await git(remote.mine, "config", `url.${origin}.insteadOf`, url);
			await git(remote.mine, "remote", "set-url", "origin", url);
		};
		/** Have `hypha`'s record say an open change of that repository on `branch`. */
		const proposed = (hypha: string, branch: string) =>
			fileFrom(
				questHeld(quests, hypha),
				hypha,
				"osprey",
				[
					{
						url: PULL,
						stands: {
							state: "open",
							readAt: clock,
							base: "main",
							head: branch,
						},
					},
				],
				{ written: clock },
			);
		/** A cell on another machine, of which this one is told no tree. */
		const far = (address: string): Presence => ({
			session: address.toLowerCase(),
			addresses: [address],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			at: "2026-12-16T05:00:00.000Z",
			machine: "osprey",
			quest: THEIRS,
		});

		it("names a cell on another machine by the open change its hypha's record holds", async () => {
			await hosted();
			everyone.length = 0;
			everyone.push(far("FAR456"));
			proposed(THEIRS, "same-line");
			const one = heads();

			await looked(one);

			expect(one.said()).toContain(
				"FAR456 (on osprey), on same-line: shared.txt.",
			);
		});

		it("takes a branch its own hypha proposed as no other cell's", async () => {
			await hosted();
			proposed(QUEST, "same-line");
			const one = heads();

			await looked(one);

			expect(one.said()).toBeNull();
		});

		it("asks for a session that works in a tree its hypha's record names", async () => {
			held = [];
			mkdirSync(join(quests, QUEST), { recursive: true });
			writeFileSync(
				join(quests, QUEST, "README.md"),
				`${serializeQuestFrontMatter({
					id: QUEST,
					kind: "quest",
					parent: null,
					status: "active",
					priority: "active",
					rank: 1,
					started: "2026-12-16",
					updated: "2026-12-16",
					aliases: [],
					sessions: [],
					trees: [{ path: remote.mine, providerId: "git", host: hostname() }],
				})}\n# Heads\n`,
			);
			const one = heads();

			await looked(one);

			expect(one.said()).toContain("ABC123, on same-line: shared.txt.");
		});
	});
});
