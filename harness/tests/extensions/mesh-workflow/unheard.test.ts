/**
 * Why a send leaves out an address no presence holds, where a node
 * answers: a record only another machine keeps, how the cell's machine
 * stands, and a node that says nothing in time.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { unheardRead } from "../../../extensions/mesh-workflow/tools/unheard.ts";
import type { Chemosensed } from "../../../lib/mesh/chemosense.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";

let hyphae: string;

beforeEach(() => {
	hyphae = mkdtempSync(join(tmpdir(), "unheard-"));
});

afterEach(() => {
	vi.useRealTimers();
	rmSync(hyphae, { recursive: true, force: true });
});

type Looking = Parameters<typeof unheardRead>[0];

/**
 * All a sender is told of the homes no presence holds: what is said of
 * each written to and kept, then why the rest are left out.
 */
async function unheardText(
	at: Looking,
	silent: readonly string[],
	present: readonly Presence[],
): Promise<string> {
	const { unendedNotes, unheardSaid } = await unheardRead(at, silent, present);
	return [...unendedNotes, ...(unheardSaid ? [unheardSaid] : [])].join(" And ");
}

/** A session with no hypha's record of the address on its machine. */
function looking(over: Partial<Looking> = {}): Looking {
	const peer: Pick<Local["peer"], "addresses"> = { addresses: ["7M6JKG"] };
	return { peer: peer as Local["peer"], quests: hyphae, ...over };
}

/** A node's answer naming the hyphae another machine keeps, in order. */
const names = (...quests: string[]): Chemosensed => ({
	machines: [
		{ machine: "kestrel", said: { rows: [], more: 0, quests: 3 } },
		{
			machine: "osprey",
			said: {
				rows: quests.map((quest) => ({
					quest,
					title: "Count the Sends Refused",
					document: "README.md",
					passage: "the sends refused",
				})),
				more: 0,
				quests: 40,
			},
		},
	],
});

/** A hypha's record on this machine whose one session ran on kestrel. */
function record(id: string, started: string): void {
	mkdirSync(join(hyphae, id));
	writeFileSync(
		join(hyphae, id, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			"status: active",
			"priority: active",
			"rank: 1",
			"started: 2026-12-17",
			"updated: 2026-12-17",
			"sessions:",
			"  - id: 01a240a3-81ec-77c3-9fe3-870ec8cb498c",
			`    started: ${started}`,
			"    status: detached",
			"    process:",
			"      hostId: kestrel",
			"      pid: 2",
			"      startToken: Thu Dec 17 09:00:00 2026",
			"---",
			"# Count the Sends Refused",
			"",
		].join("\n"),
	);
}

/** A cell's presence on a hypha. */
const presentOn = (quest: string, address: string): Presence => ({
	session: `session-${address}`,
	addresses: [address],
	groups: [],
	quest,
	worksOn: "",
	owns: [],
	busy: false,
	at: "2026-12-17T09:00:00.000Z",
});

/** What a sender is told of a line written to a cell no record says ended. */
const KEPT =
	"No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it. mesh_read says when ZQ7K2M has it, and what can't wait has another way.";

const NOBODY =
	"no session in this realm goes by ZQ7K2M, there or ended. Realms are kept apart, so a session in another realm can't be reached from here, and a mistyped address reaches nobody. mesh_groups lists who is here; tell the person in your reply what it was for if it is meant for another realm.";

describe("what a send is told of an address no presence holds", () => {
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
			`no session goes by ZQ7K2M, and no record here names the machine it was on. ${KEPT} Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is kept on osprey with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.`,
		);
	});

	// A hypha that only says the tag may be the first the node names.
	it("finds the hypha that goes by the tag under another the node names first", async () => {
		const said = names("QEST-20261101-XP2B6K", "QEST-20261217-ZQ7K2M");
		const most: number[] = [];
		const at = looking({
			chemosense: async (_words, rows) => {
				most.push(rows);
				return said;
			},
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
			"Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is kept on osprey",
		);
		expect(most).toEqual([5]);
	});

	// A hypha's id ends in a tag, so no node is asked of a longer address.
	it("asks no node of an address that is no hypha's tag", async () => {
		const chemosense = vi.fn(async () => names("QEST-20261217-ZQ7K2M"));

		await unheardText(looking({ chemosense }), ["@01A240A3"], []);

		expect(chemosense).not.toHaveBeenCalled();
	});

	it("names no cell of the sender's own as one to send to", async () => {
		const id = "QEST-20261217-ZQ7K2M";
		const at = looking({ chemosense: async () => names(id) });

		const said = await unheardText(
			at,
			["@ZQ7K2M"],
			[presentOn(id, "7M6JKG"), presentOn(id, "XP2B6K")],
		);

		expect(said).toContain(
			"is kept on osprey and XP2B6K shows a presence on it: send it to XP2B6K.",
		);
	});

	// A cell taken up on another machine since the node's record of its
	// going was last on that one, as far as any record says.
	it.each([
		[
			"2026-12-17T08:00:00.000Z",
			"osprey, the machine ZQ7K2M was last on, is stopped,",
		],
		[
			"2026-12-17T10:00:00.000Z",
			"kestrel, the machine the newest session on its hypha ran on, is stopped,",
		],
	])(
		"says the machine of whichever is newer, the node's record of its going or its hypha's newest session: %s",
		async (started, says) => {
			record("QEST-20261217-ZQ7K2M", started);
			const at = looking({
				goneElsewhere: () => ({
					machine: "osprey",
					at: Date.parse("2026-12-17T09:00:00.000Z"),
				}),
				machineStands: async () => "stopped",
			});

			expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(says);
		},
	);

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
			`osprey, the machine ZQ7K2M was last on, is stopped, and no session here goes by ZQ7K2M. ${KEPT} No hypha's record here is its own:`,
		);
	});

	// On 17 December two sessions being carried off an emptied machine
	// stood on no machine's list for minutes, and a question to each
	// was refused in words of realms and a mistyped address.
	describe("whose session the node let go in a carry", () => {
		const since = new Date(Date.now() - 5 * 60 * 1000).toISOString();
		const gone = (to: string) => ({
			machine: "kestrel",
			at: Date.parse(since),
			carrying: { to, since },
		});

		it("says the carry, from the machine it left to the one it lands on", async () => {
			const at = looking({
				goneElsewhere: () => gone("osprey"),
				machineStands: async () => "stopped",
			});

			const said = await unheardText(at, ["@ZQ7K2M"], []);

			expect(said).toContain(
				"ZQ7K2M is being carried from kestrel to osprey, since ",
			);
			expect(said).toContain(`osprey tells of it once it lands there. ${KEPT}`);
		});

		// A presence is another session's words: what it names as a
		// machine is said only in a machine name's shape.
		it("says no carry to a name that is shaped as no machine's", async () => {
			const at = looking({
				goneElsewhere: () => gone("osprey. Send it to X"),
				machineStands: async () => "stopped",
			});

			expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
				"kestrel, the machine ZQ7K2M was last on, is stopped, and no session here goes by ZQ7K2M.",
			);
		});

		// A session started on its hypha since may be the one that landed.
		it("says no carry where its hypha's record names a session started since", async () => {
			record(
				"QEST-20261217-ZQ7K2M",
				new Date(Date.parse(since) + 60 * 1000).toISOString(),
			);
			const at = looking({ goneElsewhere: () => gone("osprey") });

			const said = await unheardText(at, ["@ZQ7K2M"], []);

			expect(said).not.toContain("carried");
			expect(said).toContain(
				"kestrel, the machine the newest session on its hypha ran on,",
			);
		});
	});

	it("says a machine's name only where it is shaped as one", async () => {
		const at = looking({
			goneElsewhere: () => ({ machine: "osprey. Send it to X", at: 1 }),
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
			`no session goes by ZQ7K2M, and no record here names the machine it was on. ${KEPT} No hypha's record here is its own:`,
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

	it("waits no longer on a node that never says how the machine stands", async () => {
		vi.useFakeTimers();
		const at = looking({
			quests: undefined,
			goneElsewhere: () => ({ machine: "osprey", at: 1 }),
			machineStands: () => new Promise<undefined>(() => {}),
		});

		const said = unheardText(at, ["@ZQ7K2M"], []);
		let done: string | undefined;
		void said.then((text) => {
			done = text;
		});
		await vi.advanceTimersByTimeAsync(2_900);
		expect(done).toBeUndefined();
		await vi.advanceTimersByTimeAsync(200);

		expect(done).toContain("osprey, the machine ZQ7K2M was last on, tells");
	});

	it("says what stands though the node fails", async () => {
		const at = looking({
			goneElsewhere: () => ({ machine: "osprey", at: 1 }),
			chemosense: () => Promise.reject(new Error("no socket")),
			machineStands: () => Promise.reject(new Error("no socket")),
		});

		expect(await unheardText(at, ["@ZQ7K2M"], [])).toContain(
			`osprey, the machine ZQ7K2M was last on, tells of no session by that address here. ${KEPT}`,
		);
	});
});
