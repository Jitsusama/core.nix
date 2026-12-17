/**
 * The words the re-id of ended hyphae is run with: a bare run only
 * says what it would do, a run that writes is refused until it knows
 * where the node keeps its shares (found under the account's state
 * folder, or told), and the node's own word that it reads the new id
 * is read from its list of machines.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import {
	asked,
	nodesShares,
	nodeTakesHyph,
	storesOf,
} from "../../scripts/hypha-re-id.ts";

it("only says what it would do when run bare", () => {
	expect(asked([])).toEqual({ write: false, shared: [], noNode: false });
	expect(asked(["--shared", "/a", "--shared", "/b"])).toEqual({
		write: false,
		shared: ["/a", "/b"],
		noNode: false,
	});
});

it("writes once told where the node shares, or that none runs", () => {
	expect(asked(["--write", "--shared", "/a"])).toEqual({
		write: true,
		shared: ["/a"],
		noNode: false,
	});
	expect(asked(["--write", "--no-node"])).toEqual({
		write: true,
		shared: [],
		noNode: true,
	});
});

it("takes no hand's word that the node reads the new id", () => {
	expect(asked(["--write", "--node-takes-hyph"]).refused).toMatch(/^Usage: /u);
});

/** A node's list of machines, each with what it says of itself. */
function listed(...machines: object[]): string {
	return JSON.stringify({ Ok: { Machines: machines } });
}

it("reads the node's word of this machine, by its name whole or short", () => {
	const says = listed({ name: "skiff", takes_hyph: true }, { name: "kestrel" });
	expect(nodeTakesHyph(says, "skiff"), "by its name").toBe(true);
	expect(nodeTakesHyph(says, "skiff.lan"), "by its short name").toBe(true);
	expect(nodeTakesHyph(says, "kestrel"), "one that says nothing").toBe(false);
	expect(nodeTakesHyph(says, "heron"), "one not listed").toBe(false);
});

it("reads any word but true, and a list it can't read, as no", () => {
	const yes = { name: "skiff", takes_hyph: "true" };
	expect(nodeTakesHyph(listed(yes), "skiff"), "a string").toBe(false);
	expect(nodeTakesHyph(undefined, "skiff"), "no list").toBe(false);
	expect(nodeTakesHyph("not json", "skiff"), "no JSON").toBe(false);
	expect(nodeTakesHyph('{"Err":"no"}', "skiff"), "a refusal").toBe(false);
});

it("refuses to write with no word of the node's shares and none found", () => {
	expect(asked(["--write"]).refused).toMatch(
		/^Nothing is renamed: this account's state folder holds no folder of a node's shares, /u,
	);
});

it("finds each realm's shares under the account's state folder", () => {
	const state = mkdtempSync(join(tmpdir(), "re-id-state-"));
	expect(nodesShares(state), "no node's folder").toEqual([]);
	mkdirSync(join(state, "mycelium", "shared"), { recursive: true });
	mkdirSync(join(state, "mycelium", "personal", "shared"), { recursive: true });
	// A realm's folder that keeps no shares, and a file, are no shares.
	mkdirSync(join(state, "mycelium", "links"));
	writeFileSync(join(state, "mycelium", "machine.json"), "{}");
	expect(nodesShares(state)).toEqual([
		join(state, "mycelium", "shared"),
		join(state, "mycelium", "personal", "shared"),
	]);
});

it("holds to the shares it found where none is named", () => {
	expect(asked(["--write"], ["/found"])).toEqual({
		write: true,
		shared: ["/found"],
		noNode: false,
	});
	expect(asked(["--shared", "/a"], ["/found"]).shared, "named").toEqual(["/a"]);
	expect(asked(["--no-node"], ["/found"]).shared, "no node").toEqual([]);
});

it("reads the store a machine's sessions share with its node, then each realm's", () => {
	const realms = ["/data/quest-workflow", "/data/realms/work/quest-workflow"];

	expect(storesOf("/world/shared/quests", realms)).toEqual([
		"/world/shared/quests",
		"/data/quest-workflow/quests",
		"/data/realms/work/quest-workflow/quests",
	]);
	expect(storesOf(undefined, realms)).toEqual([
		"/data/quest-workflow/quests",
		"/data/realms/work/quest-workflow/quests",
	]);
	expect(storesOf("/data/quest-workflow/quests", realms)).toHaveLength(2);
});

it("refuses a word it doesn't know, and a folder beside no node", () => {
	expect(asked(["--force"]).refused).toMatch(/^Usage: /u);
	expect(asked(["--shared"]).refused).toMatch(/^Usage: /u);
	expect(asked(["--no-node", "--shared", "/a"]).refused).toMatch(/^Usage: /u);
});
