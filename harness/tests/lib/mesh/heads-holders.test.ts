/**
 * The cells that hold a change a host named: which hyphae a node is
 * asked of, and what of a machine's file names a cell.
 */

import { describe, expect, it } from "vitest";
import type { Chemosensed } from "../../../lib/mesh/chemosense.ts";
import {
	branchWords,
	changeHolders,
	type HolderAsk,
	holdsChange,
	MOST_HYPHAE_ASKED,
} from "../../../lib/mesh/heads-holders.ts";
import type { Hypha } from "../../../lib/mesh/hyphae.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { presence as published } from "./presence/support/presences.ts";

const REPO = "github:kestrel/skiff";
const MINE = "QEST-20261201-MINE01";
const THEIRS = "QEST-20261201-THEIRS";
const OTHERS = "QEST-20261201-OTHERS";
const NOON = Date.parse("2026-12-17T12:00:00Z");
const HEAD = { branch: "tern/mend-the-keel", change: 7 };

/** A machine's file of the changes a hypha proposed, as its harness writes it. */
const fileOf = (
	hypha: string,
	machine: string,
	changes: readonly { number: number; head: string; repo?: string }[],
) =>
	JSON.stringify({
		v: 1,
		quest: hypha,
		machine,
		written: new Date(NOON).toISOString(),
		more: 0,
		changes: changes.map((one) => ({
			url: `https://github.com/${one.repo ?? "kestrel/skiff"}/pull/${one.number}`,
			state: "open",
			readAt: NOON,
			base: "main",
			head: one.head,
		})),
	});

/** A session on `hypha`, on `machine` where one is named. */
const on = (session: string, hypha: string, machine?: string): Presence =>
	published({
		session,
		addresses: [session.toUpperCase()],
		quest: hypha,
		...(machine === undefined ? {} : { machine }),
	});

/** A node's answer that these hyphae's records say the words, on one machine. */
const naming = (...hyphae: string[]): Chemosensed => ({
	machines: [
		{
			machine: "kestrel",
			said: {
				rows: hyphae.map((quest) => ({
					quest,
					document: "README.md",
					passage: "mend the keel",
				})),
				more: 0,
				quests: 9,
			},
		},
	],
});

/** A node that answers `sensed` and keeps these files, with what it was asked. */
const node = (sensed: Chemosensed, files: Record<string, string> = {}) => {
	const words: string[][] = [];
	const read: string[] = [];
	const ask: HolderAsk = {
		sense: async (asked) => {
			words.push([...asked]);
			return sensed;
		},
		read: async (hypha, document): Promise<Hypha> => {
			const name = `${hypha}/${document}`;
			read.push(name);
			const said = files[name];
			return said === undefined
				? { refused: "no such document" }
				: { record: { id: hypha, documents: [], more: 0 }, document: { said } };
		},
	};
	return { ask, words, read };
};

const self = { session: "self", hypha: MINE };
const everyone = [
	on("self", MINE, "skiff"),
	on("far", THEIRS, "osprey"),
	on("near", THEIRS, "osprey"),
	on("other", OTHERS, "tern"),
];

/** The cells found to hold the change, by what `asked` reaches. */
const holders = (asked: HolderAsk, present: readonly Presence[] = everyone) =>
	changeHolders(asked, self, REPO, HEAD, present, NOON);

describe("the words a node is asked for a branch", () => {
	it("asks its name after the slash whole, and in parts where a node takes no word so long", () => {
		expect([
			branchWords("tern/mend-the-keel"),
			branchWords("mend-the-keel"),
			branchWords("tern/mend-the-keel-and-every-plank-above-the-waterline"),
		]).toEqual([
			["mend-the-keel"],
			["mend-the-keel"],
			["mend", "the", "keel", "and", "every", "plank", "above", "waterline"],
		]);
	});
});

describe("whether a machine's file holds a change", () => {
	const at = { hypha: THEIRS, machine: "osprey" };
	/** Whether a file of these changes, written as `as`, holds the head. */
	const held = (
		changes: Parameters<typeof fileOf>[2],
		as: { hypha: string; machine: string } = at,
	) => holdsChange(fileOf(as.hypha, as.machine, changes), at, HEAD, REPO, NOON);

	it("holds one of the repository by that number on that branch, and no other", () => {
		expect([
			held([{ number: 7, head: "tern/mend-the-keel" }]),
			held([{ number: 17, head: "tern/mend-the-keel" }]),
			held([{ number: 7, head: "tern/mend-the-mast" }]),
			held([{ number: 7, head: "tern/mend-the-keel", repo: "osprey/skiff" }]),
		]).toEqual([true, false, false, false]);
	});

	it("holds nothing where the file is another hypha's, another machine's or no file", () => {
		const one = [{ number: 7, head: "tern/mend-the-keel" }];

		expect([
			held(one, { hypha: OTHERS, machine: "osprey" }),
			held(one, { hypha: THEIRS, machine: "tern" }),
			holdsChange("not a file", at, HEAD, REPO, NOON),
		]).toEqual([false, false, false]);
	});
});

describe("the cells that hold a change a host named", () => {
	const theirs = `${THEIRS}/attachments/changes-from-osprey.json`;
	const others = `${OTHERS}/attachments/changes-from-tern.json`;

	it("names the cells on the hypha whose machine's file holds the change", async () => {
		const kept = node(naming(OTHERS, THEIRS), {
			[others]: fileOf(OTHERS, "tern", [{ number: 3, head: "tern/a-mast" }]),
			[theirs]: fileOf(THEIRS, "osprey", [
				{ number: 7, head: "tern/mend-the-keel" },
			]),
		});

		expect(await holders(kept.ask)).toEqual([
			{ address: "FAR", machine: "osprey" },
			{ address: "NEAR", machine: "osprey" },
		]);
		expect(kept.words).toEqual([["mend-the-keel"]]);
		expect(kept.read).toEqual([others, theirs]);
	});

	it("names nobody where a record says the branch's name and no file holds the change", async () => {
		const kept = node(naming(OTHERS, THEIRS), {
			[theirs]: fileOf(THEIRS, "osprey", [{ number: 8, head: "tern/a-mast" }]),
		});

		expect(await holders(kept.ask)).toEqual([]);
	});

	it("asks of no hypha that is its own, or that no session it hears of is on", async () => {
		const kept = node(naming(MINE, "QEST-20261201-NOBODY", THEIRS));

		await holders(kept.ask);

		expect(kept.read).toEqual([theirs]);
	});

	it("asks for no file of a cell whose machine it isn't told", async () => {
		const kept = node(naming(THEIRS));

		expect(await holders(kept.ask, [on("near", THEIRS)])).toEqual([]);
		expect(kept.read).toEqual([]);
	});

	it("says nothing of who holds it where its node answers nothing, and asks for no file", async () => {
		const kept = node({ unanswered: "its node said nothing" });

		expect(await holders(kept.ask)).toBeUndefined();
		expect(kept.read).toEqual([]);
	});

	it("asks of a bounded count of hyphae", async () => {
		const many = Array.from(
			{ length: MOST_HYPHAE_ASKED + 3 },
			(_, index) => `QEST-20261201-MANY${String(index).padStart(2, "0")}`,
		);
		const kept = node(naming(...many));

		await holders(
			kept.ask,
			many.map((hypha, index) => on(`many${index}`, hypha, "osprey")),
		);

		expect(kept.read).toHaveLength(MOST_HYPHAE_ASKED);
	});
});
