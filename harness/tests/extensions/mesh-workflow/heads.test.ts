/**
 * A session told where its unmerged head clashes with another cell's:
 * asked beside its runs, said at the next prompt, kept once a cell in
 * its quest's record, and asked of the remote no more than is due.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	createHeads,
	HEADS_ASKED_EVERY_MS,
	type Heads,
} from "../../../extensions/mesh-workflow/peer/overlap/heads.ts";
import { type Exec, spawnExec } from "../../../lib/core/exec/index.ts";
import { overlapsOf } from "../../../lib/mesh/overlap.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { heldTreeAt } from "../../../lib/mesh/scope.ts";
import {
	type RemoteHeads,
	remoteHeads,
	withLine,
} from "./support/remote-heads.ts";

const QUEST = "QEST-20261021-7M6JKG";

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

	const heads = (): Heads =>
		createHeads(
			{
				peer: { session: "self", quest: QUEST, signature: "7M6JKG" },
				paths: { quests },
				presences: { listed: async () => everyone },
			},
			{ exec, trees: () => held, now: () => clock },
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
});
