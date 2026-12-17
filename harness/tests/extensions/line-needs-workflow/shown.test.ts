/**
 * What shows a session to be of the realm it is in: a starter's word
 * in its own presence, on no hypha or on one that names no other
 * realm, or a hypha whose README names that realm and says a starter
 * chose it, and why a session that only took the realm its machine
 * starts in is shown by no hypha that names the realm and no more.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	ownHere,
	shownOf,
} from "../../../extensions/line-needs-workflow/shown.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { presence } from "../../support/worker-node.ts";

const QUEST = "QEST-20261216-SKIFF1";
const SESSION = "019b2f1e-0000-7000-8000-00000000000a";

/** A hypha's README whose front matter says `fields` after its id. */
const readme = (fields = "") =>
	`---\nid: ${QUEST}\n${fields}kind: quest\nstatus: active\n---\n\n# Mend the Skiff's Rudder\n`;

describe("whether a session is shown to be of its realm", () => {
	/** Why a session that only took its machine's realm is shown by nothing. */
	const ONLY_TOOK =
		"no starter chose the realm tern for this session, which only took the realm its machine starts in";
	/** Why the hypha of such a session doesn't show it either. */
	const NOR_ITS_HYPHA = `${ONLY_TOOK}, nor does its hypha's README say one chose it`;

	it("is where its presence says a starter chose its realm and it extends no hypha", () => {
		expect(shownOf("tern", { chosenBy: "launcher" })).toEqual({
			shown: true,
		});
	});

	it("is on a hypha whose README names that realm, or none", () => {
		for (const fields of ["", "realm: tern\n"]) {
			const own = { chosenBy: "inoculate", hypha: { readme: readme(fields) } };

			expect(shownOf("tern", own), fields).toEqual({ shown: true });
		}
	});

	// The node shuts such a session out on the line as it stands,
	// closed or not, so a realm said twice or oddly cased is another.
	it("isn't, though a starter chose its realm, where its hypha's README says the realm unsurely", () => {
		for (const fields of ["realm: Tern\n", "realm: tern\nrealm: skiff\n"]) {
			const own = { chosenBy: "launcher", hypha: { readme: readme(fields) } };

			expect(shownOf("tern", own), fields).toMatchObject({ shown: false });
		}
	});

	it("isn't where it only took its machine's realm and extends no hypha", () => {
		expect(shownOf("tern", {})).toEqual({ shown: false, why: ONLY_TOOK });
	});

	// A hypha is stamped at its making with the realm of the session
	// that made it, one that only took that realm among them, so the
	// realm's name alone shows nothing of how a session came to it.
	it("isn't where it only took its machine's realm, though its hypha's README names that realm", () => {
		const own = { hypha: { readme: readme("realm: tern\n") } };

		expect(shownOf("tern", own)).toEqual({
			shown: false,
			why: NOR_ITS_HYPHA,
		});
	});

	// The count keeps the first 160 characters of a why
	// (lib/internal/firings/kept.ts), and a realm's name is short.
	it("says a why the count keeps whole, for a realm named in twenty letters", () => {
		const realm = "t".repeat(20);
		const own = { hypha: { readme: readme(`realm: ${realm}\n`) } };

		const shown = shownOf(realm, own);

		expect(shown).toMatchObject({ shown: false });
		expect(shown.shown ? 0 : shown.why.length).toBeLessThanOrEqual(160);
	});

	it("is by its hypha, where the README names that realm and says a starter chose it", () => {
		const fields = "realm: tern\nrealm-chosen-by: launcher\n";

		expect(shownOf("tern", { hypha: { readme: readme(fields) } })).toEqual({
			shown: true,
		});
	});

	it("isn't by a hypha that says a starter chose its realm, where that realm is none, another or unsure", () => {
		for (const realm of [
			"",
			"realm: skiff\n",
			"realm: Tern\n",
			"realm: tern\nrealm: tern\n",
		]) {
			const fields = `${realm}realm-chosen-by: launcher\n`;
			const own = { hypha: { readme: readme(fields) } };

			expect(shownOf("tern", own), fields).toEqual({
				shown: false,
				why: NOR_ITS_HYPHA,
			});
		}
	});

	it("isn't by a hypha that says how its realm came unsurely", () => {
		for (const came of [
			"realm-chosen-by: The Launcher\n",
			"realm-chosen-by:\n",
			"realm-chosen-by: launcher\nrealm-chosen-by: sprout\n",
			" realm-chosen-by: launcher\n",
		]) {
			const fields = `realm: tern\n${came}`;
			const own = { hypha: { readme: readme(fields) } };

			expect(shownOf("tern", own), fields).toMatchObject({ shown: false });
		}
	});

	it("isn't where it only took its machine's realm, whatever its hypha's README says or can't", () => {
		for (const hypha of [
			{},
			{ readme: readme() },
			{ readme: readme("realm: skiff\n") },
		]) {
			expect(shownOf("tern", { hypha })).toEqual({
				shown: false,
				why: NOR_ITS_HYPHA,
			});
		}
	});

	it("isn't, though a starter chose its realm, where its hypha's README names another", () => {
		const own = {
			chosenBy: "launcher",
			hypha: { readme: readme("realm: skiff\n") },
		};

		expect(shownOf("tern", own)).toEqual({
			shown: false,
			why: "a starter chose the realm tern for this session, but its hypha's README names another realm",
		});
	});

	it("isn't, though a starter chose its realm, where its hypha's README can't be read", () => {
		expect(shownOf("tern", { chosenBy: "launcher", hypha: {} })).toEqual({
			shown: false,
			why: "a starter chose the realm tern for this session, but its hypha's README can't be read to show it names no other realm",
		});
	});

	// The count keeps the why, and a hypha's own words are none of its.
	it("says why in words that hold nothing of the hypha's", () => {
		const own = { hypha: { readme: readme("realm: skiff\n") } };
		const said = JSON.stringify([
			shownOf("tern", own),
			shownOf("tern", { ...own, chosenBy: "launcher" }),
		]);

		expect(said).not.toMatch(/skiff|Rudder|QEST-/);
	});
});

describe("what shows a session, read on its machine as a line arrives", () => {
	let root = "";
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "line-needs-shown-"));
		mkdirSync(join(root, "quests", QUEST), { recursive: true });
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});
	const at = () => ({
		presences: join(root, "presence"),
		quests: join(root, "quests"),
	});
	/** Lay the session's presence, saying `more` beside what every one says. */
	const present = async (more: object, session = SESSION) => {
		const presences = createPresences(at().presences);
		presences.publish({ ...presence(session), ...more });
		await presences.settle();
	};

	it("holds the starter's word its own presence says", async () => {
		await present({ realmChosenBy: "launcher" });

		expect(await ownHere(SESSION, undefined, at())).toEqual({
			chosenBy: "launcher",
		});
	});

	it("holds no word where its presence says none, or none is there", async () => {
		expect(await ownHere(SESSION, undefined, at())).toEqual({});

		await present({});

		expect(await ownHere(SESSION, undefined, at())).toEqual({});
	});

	it("holds no word from another session's presence", async () => {
		await present(
			{ realmChosenBy: "launcher" },
			"019b2f1e-0000-7000-8000-00000000000b",
		);

		expect(await ownHere(SESSION, undefined, at())).toEqual({});
	});

	// A node writes the presence of a session elsewhere under the same
	// id, naming its machine: that is no word of this machine's start.
	it("holds no word from a presence its node wrote of the session on another machine", async () => {
		await present({ realmChosenBy: "launcher", machine: "osprey" });

		expect(await ownHere(SESSION, undefined, at())).toEqual({});
	});

	it("holds no word that is out of a starter's shape", async () => {
		await present({ realmChosenBy: "The Launcher" });

		expect(await ownHere(SESSION, undefined, at())).toEqual({});
	});

	it("holds its hypha's README as it stands on disk, where a starter chose its realm", async () => {
		const text = readme("realm: skiff\n");
		writeFileSync(join(root, "quests", QUEST, "README.md"), text);
		await present({ realmChosenBy: "launcher" });

		expect(await ownHere(SESSION, QUEST, at())).toEqual({
			chosenBy: "launcher",
			hypha: { readme: text },
		});
	});

	it("holds a hypha with no README where that can't be read", async () => {
		await present({ realmChosenBy: "launcher" });

		expect(await ownHere(SESSION, QUEST, at())).toEqual({
			chosenBy: "launcher",
			hypha: {},
		});
	});

	// Its hypha may say a starter chose the realm for it.
	it("holds the hypha of a session whose realm nobody chose too", async () => {
		const text = readme("realm: tern\nrealm-chosen-by: launcher\n");
		writeFileSync(join(root, "quests", QUEST, "README.md"), text);

		expect(await ownHere(SESSION, QUEST, at())).toEqual({
			hypha: { readme: text },
		});
	});
});
