/**
 * A new hypha's session told once of its nearest neighbours: read at
 * the first prompt its own presence says its work, kept as one line of
 * the hypha's record, said for a few hours and never made twice.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	createNeighbours,
	NEIGHBOURS_SAID_FOR_MS,
	type Neighbours,
} from "../../../extensions/mesh-workflow/peer/overlap/neighbours.ts";
import type { Working } from "../../../lib/mesh/neighbours.ts";
import { overlapsOf } from "../../../lib/mesh/overlap.ts";

const QUEST = "QEST-20261216-OWN001";

/** A live cell on a hypha of its own, by its address and title. */
const cell = (address: string, title: string): Working => ({
	session: address.toLowerCase(),
	addresses: [address],
	quest: `QEST-20261216-${address}`,
	worksOn: `${title}: what it is for.`,
});

const OWN = cell("OWN001", "Sweep Takes Back Trees Set Aside Whole");
const NEAR = cell("NEAR01", "Sweep Takes Back Unused Trees");
const ELSEWHERE = [
	cell("FILL01", "Calendar Readers Feed Meetings"),
	cell("FILL02", "Portal Draws Windows Faster"),
	cell("FILL03", "Signing Keys Rotate Nightly"),
	cell("FILL04", "Launcher Lists Bluetooth Radios"),
	cell("FILL05", "Benchmarks Count Linked Machines"),
	cell("FILL06", "Margin Cat Rides Workspaces"),
];

describe("a new hypha's reading of its neighbours", () => {
	let quests: string;
	let clock: number;
	let quest: string | undefined;
	const everyone: Working[] = [];

	const neighbours = (): Neighbours =>
		createNeighbours(
			{
				peer: { session: "own001", quest, signature: "OWN001" },
				paths: { quests },
				presences: { listed: async () => everyone },
			},
			{ now: () => clock },
		);
	const told = () =>
		overlapsOf(join(quests, QUEST)).filter((line) => line.about === "outcome");

	beforeEach(() => {
		quests = mkdtempSync(join(tmpdir(), "neighbours-quests-"));
		clock = Date.parse("2026-12-16T09:00:00.000Z");
		quest = QUEST;
		everyone.length = 0;
		everyone.push(OWN, NEAR, ...ELSEWHERE);
	});

	afterEach(() => {
		rmSync(quests, { recursive: true, force: true });
	});

	it("names the cell whose title reads close, and keeps one line of it", async () => {
		const one = neighbours();
		expect(one.said()).toBeNull();

		await one.refresh();

		expect(one.said()).toContain("NEAR01 («Sweep Takes Back Unused Trees»).");
		expect(told()).toMatchObject([
			{
				kind: "told",
				quest: QUEST,
				cell: "OWN001",
				session: "own001",
				with: ["NEAR01"],
			},
		]);
	});

	it("keeps a line naming nobody where no title reads close, and says nothing", async () => {
		everyone.splice(1, 1);
		const one = neighbours();

		await one.refresh();

		expect(one.said()).toBeNull();
		expect(told()).toMatchObject([{ kind: "told", with: [] }]);
	});

	it("is never read a second time: a cell that starts later is not added", async () => {
		const one = neighbours();
		await one.refresh();
		everyone.push(cell("LATER1", "Sweep Takes Back Trees Nobody Uses"));

		await one.refresh();

		expect(one.said()).not.toContain("LATER1");
		expect(told()).toHaveLength(1);
	});

	it("says the same to the session started again, from the line kept", async () => {
		await neighbours().refresh();
		const again = neighbours();

		await again.refresh();

		expect(again.said()).toContain("NEAR01");
		expect(told()).toHaveLength(1);
	});

	it("stops naming a cell that ended", async () => {
		const one = neighbours();
		await one.refresh();
		everyone.splice(1, 1, { ...NEAR, ended: "2026-12-16T09:30:00.000Z" });

		await one.refresh();

		expect(one.said()).toBeNull();
	});

	it("stands six hours and then goes", async () => {
		const one = neighbours();
		await one.refresh();

		clock += NEIGHBOURS_SAID_FOR_MS - 1;
		await one.refresh();
		expect(one.said()).toContain("NEAR01");

		clock += 1;
		await one.refresh();
		expect(one.said()).toBeNull();
	});

	it("waits, keeping no line, until its own presence says its work", async () => {
		everyone.shift();
		const one = neighbours();

		await one.refresh();

		expect(one.said()).toBeNull();
		expect(told()).toEqual([]);

		everyone.unshift(OWN);
		await one.refresh();

		expect(one.said()).toContain("NEAR01");
	});

	it("tells nothing, and keeps no line, on a hypha that began days ago", async () => {
		clock = Date.parse("2026-12-19T09:00:00.000Z");
		const one = neighbours();

		await one.refresh();

		expect(one.said()).toBeNull();
		expect(told()).toEqual([]);
	});

	it("tells nothing to a session on no hypha", async () => {
		quest = undefined;
		const one = neighbours();

		await one.refresh();

		expect(one.said()).toBeNull();
	});
});
