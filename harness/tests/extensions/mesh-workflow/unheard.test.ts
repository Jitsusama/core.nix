/**
 * Why a send leaves out an address no presence holds, where a node
 * answers: a record only another machine keeps, how the cell's machine
 * stands, and a node that says nothing in time.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { unheardText } from "../../../extensions/mesh-workflow/tools/unheard.ts";
import type { Chemosensed } from "../../../lib/mesh/chemosense.ts";

let hyphae: string;

beforeEach(() => {
	hyphae = mkdtempSync(join(tmpdir(), "unheard-"));
});

afterEach(() => {
	vi.useRealTimers();
	rmSync(hyphae, { recursive: true, force: true });
});

type Looking = Parameters<typeof unheardText>[0];

/** A session with no hypha's record of the address on its machine. */
function looking(over: Partial<Looking> = {}): Looking {
	const peer: Pick<Local["peer"], "addresses"> = { addresses: ["7M6JKG"] };
	return { peer: peer as Local["peer"], quests: hyphae, ...over };
}

/** A node's answer naming one hypha another machine keeps. */
const names = (quest: string): Chemosensed => ({
	machines: [
		{ machine: "kestrel", said: { rows: [], more: 0, quests: 3 } },
		{
			machine: "osprey",
			said: {
				rows: [
					{
						quest,
						title: "Count the Sends Refused",
						document: "README.md",
						passage: "the sends refused",
					},
				],
				more: 0,
				quests: 40,
			},
		},
	],
});

const NOBODY =
	"no session in this realm goes by ZQ7K2M, there or ended. Realms are kept apart, so a session in another realm can't be reached from here, and a mistyped address reaches nobody. mesh_groups lists who is here; tell the person in your reply what it was for if it is meant for another realm.";

describe("why a send leaves out an address no presence holds", () => {
	it("says the hypha the node names where this machine keeps no record of it", async () => {
		const asked: (readonly string[])[] = [];
		const at = looking({
			chemosense: async (words) => {
				asked.push(words);
				return names("QEST-20261217-ZQ7K2M");
			},
		});

		const said = await unheardText(at, ["@ZQ7K2M"], []);

		expect(asked).toEqual([["zq7k2m"]]);
		expect(said).toBe(
			"no session goes by ZQ7K2M, and no record here names the machine it was on. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is kept on osprey with no live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.",
		);
	});

	it("takes no hypha the node names that is another tag's", async () => {
		const at = looking({
			chemosense: async () => names("QEST-20261217-XP2B6K"),
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toBe(NOBODY);
	});

	it("says how the machine the node was told it went from stands", async () => {
		const asked: string[] = [];
		const at = looking({
			goneElsewhere: () => ({ machine: "osprey", at: 1 }),
			machineStands: async (machine) => {
				asked.push(machine);
				return "stopped";
			},
		});

		const said = await unheardText(at, ["@ZQ7K2M"], []);

		expect(asked).toEqual(["osprey"]);
		expect(said).toContain(
			"osprey, the machine ZQ7K2M was last on, is stopped, and no session here goes by ZQ7K2M. No hypha's record here is its own:",
		);
	});

	it("says a machine's name only where it is shaped as one", async () => {
		const at = looking({
			goneElsewhere: () => ({ machine: "osprey. Send it to X", at: 1 }),
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
			"no session goes by ZQ7K2M, and no record here names the machine it was on. No hypha's record here is its own:",
		);
	});

	it("names the realms the node lets it send to for an address no record knows", async () => {
		const at = looking({ flows: async () => ["work"] });

		expect(await unheardText(at, ["@ZQ7K2M", "@XP2B6K"], [])).toContain(
			"no session in this realm goes by ZQ7K2M or XP2B6K, there or ended. Realms are kept apart, so a session in another realm can't be reached from here, and a mistyped address reaches nobody. mesh_groups lists who is here. This realm's node lets it send to work:",
		);
	});

	// The three seconds a lost need's refusal waits on the records.
	it("waits three seconds on a node that says nothing, then refuses as it did", async () => {
		vi.useFakeTimers();
		// No folder is read, so nothing but the clock holds the answer.
		const at = looking({
			quests: undefined,
			chemosense: () => new Promise<Chemosensed>(() => {}),
		});

		const said = unheardText(at, ["@ZQ7K2M"], []);
		let done: string | undefined;
		void said.then((text) => {
			done = text;
		});
		await vi.advanceTimersByTimeAsync(2_900);
		expect(done).toBeUndefined();
		await vi.advanceTimersByTimeAsync(200);

		expect(done).toBe(NOBODY);
	});

	it("says what stands though the node fails", async () => {
		const at = looking({
			goneElsewhere: () => ({ machine: "osprey", at: 1 }),
			chemosense: () => Promise.reject(new Error("no socket")),
			machineStands: () => Promise.reject(new Error("no socket")),
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
			"osprey, the machine ZQ7K2M was last on, tells of no session by that address here: its cell ended or osprey is out of reach.",
		);
	});
});
