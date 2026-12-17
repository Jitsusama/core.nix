/**
 * What a steered session's carry says in its own conversation, before
 * that is carried, of the quests above its own whose READMEs it
 * leaves: each named with why, so the session reads where it arrives
 * which lead's standing rules it came without.
 */

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { NOT_SHOWN } from "../../../lib/internal/carry/above-realm.ts";
import {
	doneFileOf,
	handoverOf,
	readHandover,
} from "../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questsDir } from "../../../lib/internal/paths.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { holdingTree, session } from "./support/carrying.ts";

const QUEST = "QEST-20261210-ABOVE0";
const HUB = "QEST-20261210-ABOVE1";
const LEAD = "QEST-20261210-ABOVE2";
const IDS = ["a-left", "a-none", "a-here", "a-realm", "a-thrown"];
/** The realm this machine's node is asked in, where a test names one. */
const REALM = "harbour";

const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	// A carried hold stays until its session's close lands, so each
	// test's lets go here rather than lingering in this process.
	for (const id of IDS) closeLanded(id);
	for (const quest of [QUEST, HUB, LEAD]) {
		rmSync(join(questsDir(), quest), { recursive: true, force: true });
	}
	removeAll(made);
});

/** The done file a carry of `id` writes here. */
const doneOf = (id: string) =>
	doneFileOf(handoverOf(questWorkspacesRoot(), QUEST, thisMachine()), id);

/** A quest's README naming `parent`, with whatever else `fields` say. */
function readme(id: string, parent?: string, fields = ""): string {
	return `---\nid: ${id}\nkind: quest\n${parent ? `parent: ${parent}\n` : ""}status: active\npriority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01\n${fields}---\n\n# ${id}\n`;
}

/** Writes `text` as `quest`'s README in this machine's quests. */
function put(quest: string, text: string): void {
	mkdirSync(join(questsDir(), quest), { recursive: true });
	writeFileSync(join(questsDir(), quest, "README.md"), text);
}

/** What the session is told of `lines`, each a quest left, by a carry to skiff. */
const told = (lines: readonly string[]) =>
	[
		`[Automated message, no human input: a carry leaves these READMEs.] A carry to skiff takes the README of each hypha above this one, since what a session is told of its place, its lead's standing rules and the groups above it is read from them. It takes none of 1 hypha, and reads no further up from it:`,
		...lines,
		"Where skiff holds a README of its own for it, that one is read there. Where it holds none, this session is told nothing there of that hypha's standing rules or of any hypha above it: ask its lead there for what it needs of them.",
	].join("\n");

describe("what a carry says in its conversation of the READMEs above it leaves", () => {
	it("names each hypha left and why, before its done file is written", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "a-left", home);
		const noted: { text: string; done: boolean }[] = [];

		const done = await carryThisSession(
			session("a-left", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				above: () => ({
					above: [],
					left: [{ quest: HUB, why: "it keeps its documents home" }],
				}),
				note: (text) => {
					noted.push({ text, done: existsSync(doneOf("a-left")) });
				},
			},
		);

		expect(done, "the carry went").toBe(doneOf("a-left"));
		expect(noted).toEqual([
			{
				text: told([`- ${HUB}: it keeps its documents home`]),
				done: false,
			},
		]);
	});

	it("says nothing where it leaves none", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "a-none", home);
		const noted: string[] = [];

		await carryThisSession(session("a-none", tree, file), "skiff", {
			home,
			notes: async () => [],
			loose: async () => 0,
			above: () => ({ above: [{ quest: HUB, readme: readme(HUB) }], left: [] }),
			note: (text) => {
				noted.push(text);
			},
		});

		expect(noted).toEqual([]);
	});

	// Read from this machine's own quests, as a carry with nothing given
	// reads them, each held to the realm its node is asked in: the
	// nearest README goes, the one kept home is named.
	it("names a hypha this machine's hyphae keep home, taking what is below it", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "a-here", home);
		vi.stubEnv("MYCELIUM_REALM", REALM);
		const own = `realm: ${REALM}\n`;
		put(QUEST, readme(QUEST, HUB, own));
		put(HUB, readme(HUB, LEAD, own));
		put(LEAD, readme(LEAD, undefined, `${own}documents: home\n`));
		const noted: string[] = [];

		const done = await carryThisSession(
			session("a-here", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
				},
			},
		);

		expect(readHandover(done)).toMatchObject({
			above: [{ quest: HUB, readme: readme(HUB, LEAD, own) }],
		});
		expect(noted).toEqual([told([`- ${LEAD}: it keeps its documents home`])]);
	});

	// A person's machine keeps hyphae that are none of the realm's
	// work, and any cell names what is above its own by one call.
	it("names a hypha above it of another realm, whose README stays here", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "a-realm", home);
		vi.stubEnv("MYCELIUM_REALM", REALM);
		put(QUEST, readme(QUEST, undefined, `realm: ${REALM}\nworks-to: ${HUB}\n`));
		put(HUB, readme(HUB, undefined, "realm: lighthouse\n"));
		const noted: string[] = [];

		const done = await carryThisSession(
			session("a-realm", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				note: (text) => {
					noted.push(text);
				},
			},
		);

		expect(readHandover(done)).toMatchObject({ above: [] });
		expect(noted).toEqual([told([`- ${HUB}: ${NOT_SHOWN}`])]);
	});

	// A carry never stops for what it says: its work is what matters.
	it("carries all the same where the note can't be written", async () => {
		const home = folder(made, "home");
		const { tree, file } = await holdingTree(made, QUEST, "a-thrown", home);

		const done = await carryThisSession(
			session("a-thrown", tree, file),
			"skiff",
			{
				home,
				notes: async () => [],
				loose: async () => 0,
				above: () => ({
					above: [],
					left: [{ quest: HUB, why: "it keeps its documents home" }],
				}),
				note: () => {
					throw new Error("the conversation is gone");
				},
			},
		);

		expect(existsSync(done), "its done file is written").toBe(true);
	});
});
