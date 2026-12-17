import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	HYPHA_ACTIONS,
	isQuestAction,
} from "../../../../extensions/quest-workflow/actions.ts";
import {
	withRenamedAction,
	withTagsNamed,
} from "../../../../extensions/quest-workflow/wiring/renames.ts";
import { keptCall } from "../../../../extensions/quest-workflow/wiring/tool.ts";

/** A call as the workflow runs it, from one said in older words. */
function ran(old: Record<string, unknown>, focused = false) {
	return keptCall(withRenamedAction(old, focused) as { action: string });
}

describe("a renamed hypha action", () => {
	it("is taken under its new name when called by the old", () => {
		expect(withRenamedAction({ action: "tree-prune", cwd: "/x" })).toEqual({
			action: "tree-release",
			cwd: "/x",
		});
	});

	it("takes `workspace` as `sessions`, leaving workspace to niri", () => {
		expect(withRenamedAction({ action: "workspace" })).toEqual({
			action: "sessions",
		});
	});

	it("is offered only under its new name", () => {
		expect(HYPHA_ACTIONS).toContain("tree-release");
		expect(HYPHA_ACTIONS).not.toContain("tree-prune");
		expect(HYPHA_ACTIONS).toContain("sessions");
		expect(HYPHA_ACTIONS).not.toContain("workspace");
	});

	it("leaves every other call as it was", () => {
		const call = { action: "tree-list" };
		expect(withRenamedAction(call)).toBe(call);
		expect(withRenamedAction("tree-prune")).toBe("tree-prune");
		expect(withRenamedAction({ action: 3 })).toEqual({ action: 3 });
	});
});

describe("an action said in the mycelium's words", () => {
	it("is offered in place of the word the workflow keeps", () => {
		for (const [said, kept] of [
			["germinate", "create"],
			["inoculate", "spawn"],
			["extend", "load"],
			["retract", "unload"],
			["autolyse", "conclude"],
			["regress", "retire"],
			["regrow", "reopen"],
			["forage", "think"],
			["colonise", "draft"],
			["fruit", "build"],
			["sporulate", "conclude"],
			["abort", "retire"],
			["rebranch", "reparent"],
			["feed", "promote"],
			["starve", "demote"],
		] as const) {
			expect(HYPHA_ACTIONS, `${said} is offered`).toContain(said);
			expect(HYPHA_ACTIONS, `${kept} is not`).not.toContain(kept);
			expect(keptCall({ action: said }).action, `${said} runs`).toBe(kept);
		}
	});

	it("runs an action the workflow has, whichever word it is offered by", () => {
		for (const said of HYPHA_ACTIONS) {
			const { action } = keptCall({ action: said });
			expect(isQuestAction(action), `${said} runs ${action}`).toBe(true);
		}
	});

	it("finds by the status a row showed, as by the one a record keeps", () => {
		expect(keptCall({ action: "find", status: "growing" }).status).toBe(
			"active",
		);
		expect(keptCall({ action: "find", status: "blocked" }).status).toBe(
			"blocked",
		);
		expect(keptCall({ action: "find" })).not.toHaveProperty("status");
	});

	it("offers no act of its own for a layout or a straight priority", () => {
		for (const unsaid of [
			"spawn-tab",
			"spawn-pane",
			"spawn-window",
			"drive",
			"park",
			"defer",
		]) {
			expect(HYPHA_ACTIONS).not.toContain(unsaid);
		}
	});

	it("ends a hypha by autolyse and regress, never a focused document", () => {
		expect(
			keptCall({ action: "autolyse", id: "QEST-20261216-AAAAAA" }),
		).toEqual({
			action: "conclude",
			id: "QEST-20261216-AAAAAA",
			scope: "quest",
		});
		expect(keptCall({ action: "regress" }).scope).toBe("quest");
	});

	it("ends a document by sporulate and abort, never the hypha", () => {
		expect(keptCall({ action: "sporulate" })).toEqual({
			action: "conclude",
			scope: "document",
		});
		expect(keptCall({ action: "abort", reason: "no food" })).toEqual({
			action: "retire",
			reason: "no food",
			scope: "document",
		});
	});

	it("takes a hypha's kind, growth and leading hypha in its words", () => {
		expect(
			keptCall({
				action: "germinate",
				kind: "ramus",
				priority: "apical",
				leading: "QEST-20261216-AAAAAA",
			}),
		).toEqual({
			action: "create",
			kind: "subquest",
			priority: "driving",
			parent: "QEST-20261216-AAAAAA",
		});
		expect(keptCall({ action: "reclassify", kind: "anastomosis" }).kind).toBe(
			"sidequest",
		);
	});

	it("leaves a document's kind as it was said", () => {
		expect(keptCall({ action: "forage", kind: "research" })).toEqual({
			action: "think",
			kind: "research",
		});
	});

	it("feeds or starves a hypha straight into the growth it names", () => {
		expect(keptCall({ action: "feed", priority: "apical" }).action).toBe(
			"drive",
		);
		expect(keptCall({ action: "starve", priority: "sclerotial" }).action).toBe(
			"park",
		);
		expect(keptCall({ action: "starve", priority: "latent" }).action).toBe(
			"defer",
		);
		expect(keptCall({ action: "feed" }).action).toBe("promote");
		expect(keptCall({ action: "starve" }).action).toBe("demote");
	});
});

describe("a call still said in the words from before", () => {
	it("runs as it always did", () => {
		for (const old of [
			"create",
			"load",
			"unload",
			"reopen",
			"think",
			"draft",
			"build",
			"reparent",
			"promote",
			"demote",
			"drive",
			"park",
			"defer",
			"spawn",
			"show",
			"journal",
		]) {
			expect(ran({ action: old }).action, `${old} still runs`).toBe(old);
		}
	});

	it("is handed on in words the tool offers", () => {
		for (const old of ["create", "spawn-tab", "drive", "conclude", "retire"]) {
			const now = withRenamedAction({ action: old }) as { action: string };
			expect(HYPHA_ACTIONS, `${old} becomes ${now.action}`).toContain(
				now.action,
			);
		}
	});

	it("opens a spawn in the layout its action named", () => {
		expect(ran({ action: "spawn-pane", note: "a lane" })).toEqual({
			action: "spawn",
			layout: "pane",
			note: "a lane",
		});
		expect(ran({ action: "spawn-tab", layout: "window" }).layout).toBe(
			"window",
		);
	});

	it("takes a subquest's parent as a ramus's leading hypha", () => {
		expect(
			ran({
				action: "create",
				kind: "subquest",
				parent: "QEST-20261216-AAAAAA",
			}),
		).toEqual({
			action: "create",
			kind: "subquest",
			parent: "QEST-20261216-AAAAAA",
		});
	});

	it("ends what `conclude` and `retire` ended before the word said which", () => {
		const quest = "QEST-20261216-AAAAAA";
		const plan = "PLAN-20261216-BBBBBB";

		expect(ran({ action: "conclude", id: quest }).scope).toBe("quest");
		expect(ran({ action: "conclude", id: `${quest},${quest}` }).scope).toBe(
			"quest",
		);
		expect(ran({ action: "retire", id: plan }).scope).toBe("document");
		expect(ran({ action: "conclude" }, true).scope).toBe("document");
		expect(ran({ action: "conclude" }, false).scope).toBe("quest");
		expect(ran({ action: "conclude", scope: "quest" }, true).scope).toBe(
			"quest",
		);
		expect(ran({ action: "retire", id: quest, scope: "document" }).scope).toBe(
			"document",
		);
	});
});

describe("a hypha named by its tag", () => {
	function root(...folders: string[]): string {
		const dir = mkdtempSync(join(tmpdir(), "hyphae-"));
		for (const folder of folders) mkdirSync(join(dir, folder));
		return dir;
	}

	it("is the one whose long id ends in it", () => {
		const dir = root("QEST-20261128-F0BKO3", "QEST-20261216-O4Z7Q7");

		expect(withTagsNamed({ action: "extend", id: "F0BKO3" }, dir)).toEqual({
			action: "extend",
			id: "QEST-20261128-F0BKO3",
		});
	});

	it("is named so in a list, and as a leading hypha or a target", () => {
		const dir = root("QEST-20261128-F0BKO3", "QEST-20261216-O4Z7Q7");

		expect(
			withTagsNamed(
				{
					action: "autolyse",
					id: "F0BKO3, O4Z7Q7",
					leading: "O4Z7Q7",
					target: "F0BKO3",
				},
				dir,
			),
		).toEqual({
			action: "autolyse",
			id: "QEST-20261128-F0BKO3,QEST-20261216-O4Z7Q7",
			leading: "QEST-20261216-O4Z7Q7",
			target: "QEST-20261128-F0BKO3",
		});
	});

	it("is still named by its long id, for good", () => {
		const call = { action: "extend", id: "QEST-20261128-F0BKO3" };

		expect(withTagsNamed(call, root("QEST-20261128-F0BKO3"))).toBe(call);
	});

	it("is found by a long id under the prefix its folder doesn't carry", () => {
		const old = root("QEST-20261128-F0BKO3");
		expect(
			withTagsNamed({ action: "extend", id: "HYPH-20261128-F0BKO3" }, old),
		).toEqual({ action: "extend", id: "QEST-20261128-F0BKO3" });

		const renamed = root("HYPH-20261128-F0BKO3");
		expect(
			withTagsNamed({ action: "extend", id: "QEST-20261128-F0BKO3" }, renamed),
		).toEqual({ action: "extend", id: "HYPH-20261128-F0BKO3" });
		expect(withTagsNamed({ action: "extend", id: "F0BKO3" }, renamed)).toEqual({
			action: "extend",
			id: "HYPH-20261128-F0BKO3",
		});
	});

	it("stays as said where no hypha here, or more than one, ends in it", () => {
		const none = { action: "extend", id: "F0BKO3" };
		expect(withTagsNamed(none, root())).toBe(none);
		expect(withTagsNamed(none, "/nowhere/at/all")).toBe(none);

		const two = root("QEST-20261128-F0BKO3", "QEST-20261201-F0BKO3");
		expect(withTagsNamed(none, two)).toBe(none);
	});

	it("leaves a document's id and any other word alone", () => {
		const call = {
			action: "show",
			id: "PLAN-20261216-BBBBBB",
			title: "Design",
		};

		expect(withTagsNamed(call, root("QEST-20261128-DESIGN"))).toBe(call);
	});
});
