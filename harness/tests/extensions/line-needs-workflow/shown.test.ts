/**
 * What shows a session to be of the realm it is in: a starter's word
 * in its own presence, or its hypha's README naming that realm, each
 * read as the session's node reads it, and why a session that only
 * took the realm its machine starts in is shown by neither.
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
	it("is by its hypha, where the README names that realm to the letter", () => {
		const own = { hypha: { readme: readme("realm: tern\n") } };

		expect(shownOf("tern", own)).toEqual({ shown: true, by: "hypha" });
	});

	it("is by its starter, where its presence says one chose its realm and it extends no hypha", () => {
		expect(shownOf("tern", { chosenBy: "launcher" })).toEqual({
			shown: true,
			by: "starter",
		});
	});

	it("is by its starter on a hypha whose README names no realm", () => {
		const own = { chosenBy: "inoculate", hypha: { readme: readme() } };

		expect(shownOf("tern", own)).toEqual({ shown: true, by: "starter" });
	});

	it("isn't where it only took its machine's realm and extends no hypha", () => {
		expect(shownOf("tern", {})).toEqual({
			shown: false,
			why: "no starter chose the realm tern for this session, which only took the realm its machine starts in, and it extends no hypha that names it",
		});
	});

	it("isn't where it only took its machine's realm and its hypha names none, another, or the realm unsurely", () => {
		const why =
			"no starter chose the realm tern for this session, which only took the realm its machine starts in, and its hypha's README doesn't name it";

		for (const fields of [
			"",
			"realm: skiff\n",
			"realm: Tern\n",
			'realm: "tern"\n',
			"realm: tern\nrealm: tern\n",
			" realm: tern\n",
		]) {
			const own = { hypha: { readme: readme(fields) } };

			expect(shownOf("tern", own), fields).toEqual({ shown: false, why });
		}
	});

	it("isn't where it only took its machine's realm and its hypha's README can't be read", () => {
		expect(shownOf("tern", { hypha: {} })).toMatchObject({
			shown: false,
			why: expect.stringContaining("doesn't name it"),
		});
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

	it("holds its hypha's README as it stands on disk", async () => {
		const text = readme("realm: tern\n");
		writeFileSync(join(root, "quests", QUEST, "README.md"), text);

		expect(await ownHere(SESSION, QUEST, at())).toEqual({
			hypha: { readme: text },
		});
	});

	it("holds a hypha with no README where that can't be read", async () => {
		expect(await ownHere(SESSION, QUEST, at())).toEqual({ hypha: {} });
	});
});
