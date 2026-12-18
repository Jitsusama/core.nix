/**
 * An ask of a session this machine's node holds only a relayed record
 * of, in /needs and in what person_needs reads: drawn as one answered
 * on the machine its session runs on, with no choice drawn and no
 * answer sent, and gone to only where this machine opens windows.
 */
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { needsCommand } from "../../../extensions/mesh-workflow/needs-command.ts";
import {
	waitingRecords,
	whatWaits,
	whatWaitsText,
} from "../../../extensions/mesh-workflow/tools/person.ts";

const NOW = Date.parse("2026-12-17T15:00:00Z");

/** A cell on tern asking with two choices, as the node lists it. */
const CELL = JSON.stringify({
	name: "TERN01",
	id: "s-tern",
	machine: "tern",
	title: "Lay the keel",
	standing: "needs-you",
	asks: "Which timber?",
	asked: "Which timber does the keel take?",
	choices: [{ label: "Oak" }, { label: "Ash" }],
	asks_since: "2026-12-17T13:00:00.000Z",
});

/** The node's list of that cell's session, `presence` laid on its own. */
function sessions(presence: Record<string, unknown> = {}): string {
	const session = {
		id: "s-tern",
		address: "TERN01",
		machine: "tern",
		state: "idle",
		presence: { quest: "QEST-20261210-TERN01", ...presence },
	};
	return JSON.stringify({ Ok: { Sessions: [session] } });
}

/** The session held only as a record relayed from tern. */
const RELAYED = sessions({ relayedFrom: "tern" });

/** The node faked: it lists the cell, and `listing`'s sessions. */
function nodeSays(listing: string, ran: string[][] = []): ExtensionAPI["exec"] {
	return async (command, args) => {
		ran.push([command, ...args]);
		const stdout =
			args[0] === "sessions" ? listing : args[0] === "cells" ? CELL : "";
		return { stdout, stderr: "", code: 0, killed: false };
	};
}

/** What a run of /needs did. */
interface Ran {
	readonly ran: string[][];
	readonly told: string[];
	readonly rows: string[];
	/** Each thing he was asked to confirm: its title, then its words. */
	readonly confirmed: string[][];
}

/** /needs run where he picks the first row and says yes to what it asks. */
async function run(
	listing: string,
	env: NodeJS.ProcessEnv = { WAYLAND_DISPLAY: "wayland-1" },
): Promise<Ran> {
	const ran: string[][] = [];
	const told: string[] = [];
	const rows: string[] = [];
	const confirmed: string[][] = [];
	await needsCommand({
		exec: nodeSays(listing, ran),
		looks: undefined,
		ui: {
			select: async (_title: string, options: string[]) => {
				rows.push(...options);
				return options[0];
			},
			confirm: async (title: string, words: string) => {
				confirmed.push([title, words]);
				return true;
			},
			notify: (message: string) => {
				told.push(message);
			},
		},
		now: () => NOW,
		machine: "osprey",
		env,
	});
	return { ran, told, rows, confirmed };
}

/** The link that goes to the cell's window on tern. */
const WINDOW = ["xdg-open", "mycelium:cell/TERN01@tern/go"];

describe("an ask of a session relayed from another machine, in /needs", () => {
	it("is drawn as answered on that machine, and goes to its window with no choice drawn", async () => {
		const { rows, confirmed, ran } = await run(RELAYED);

		expect(rows).toEqual([
			"1. TERN01, waiting 2 h: needs your answer · on tern: Which timber? (Lay the keel)",
		]);
		expect(confirmed).toEqual([
			[
				"Go to TERN01 (Lay the keel)?",
				"Which timber does the keel take?\n\nYou answer it on tern, in its window.",
			],
		]);
		expect(ran).toContainEqual(WINDOW);
	});

	it("says on its row that this machine opens no window, and a pick does nothing", async () => {
		const { rows, confirmed, ran, told } = await run(RELAYED, {});

		expect(rows).toEqual([
			"1. TERN01, waiting 2 h: needs your answer · on tern, not opened from here: Which timber? (Lay the keel)",
		]);
		expect(confirmed).toEqual([]);
		expect(ran).not.toContainEqual(WINDOW);
		// The list's own warning of a part unread, and no word of the pick.
		expect(told).toEqual([
			"Your look list couldn't be read: this session keeps no look list",
		]);
	});

	it("draws an ask of the node's own session as it did, with what it offers", async () => {
		const { rows, confirmed } = await run(sessions());

		expect(rows).toEqual([
			"1. TERN01 on tern, waiting 2 h: Which timber? (Lay the keel)",
		]);
		expect(confirmed[0]?.[1]).toBe(
			"Which timber does the keel take?\n\nIt offers: Oak · Ash. You answer it in its window.",
		);
	});

	it("draws every ask as it did where the node's sessions can't be read", async () => {
		const { rows } = await run('{"Err":"no node"}');

		expect(rows[0]).toBe(
			"1. TERN01 on tern, waiting 2 h: Which timber? (Lay the keel)",
		);
	});
});

describe("an ask of a session relayed from another machine, as a session reads it", () => {
	it("says where it is answered, and holds no choice", async () => {
		const waits = await whatWaits(nodeSays(RELAYED), undefined, NOW);

		expect(whatWaitsText(waits, NOW)).toContain(
			"- TERN01, waiting 2 h: needs your answer · on tern: Which timber? (Lay the keel)",
		);
		expect(waitingRecords(waits)[0]).toEqual({
			type: "need",
			name: "TERN01",
			title: "Lay the keel",
			asks: "Which timber?",
			asked: "Which timber does the keel take?",
			askedSince: "2026-12-17T13:00:00.000Z",
			machine: "tern",
			session: "s-tern",
			answeredOn: "tern",
		});
	});
});
