import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
	aKind,
	endsWhat,
	isHyphaTool,
	isTag,
	keptAction,
	keptKind,
	keptPriority,
	keptStatus,
	saidActions,
	saidId,
	saidKind,
	saidPriority,
	saidSeal,
	saidStage,
	saidStanding,
	saidStatus,
	tagOf,
} from "../../../lib/core/quest/said.ts";

/**
 * The hypha one case's ramus leads from, named once so that the line
 * it is said in holds no run a secret scanner takes for a key.
 */
const LEADING = "QEST-20261128-F0BKO3";

describe("the file the said words are kept in", () => {
	it("holds a word for every kind, priority, status and stage a record keeps, and no other", () => {
		const held: unknown = JSON.parse(
			readFileSync(
				new URL("../../../data/hypha-said.json", import.meta.url),
				"utf8",
			),
		);

		// Mycelium keeps a copy of these pairs; a pair changed here changes
		// there in the same change, or the repository's check is red.
		expect(held).toEqual({
			kind: { quest: "hypha", subquest: "ramus", sidequest: "anastomosis" },
			priority: {
				driving: "apical",
				active: "vegetative",
				queued: "primordial",
				bench: "sclerotial",
				someday: "latent",
			},
			status: {
				active: "growing",
				concluded: "autolysed",
				retired: "regressed",
			},
			stage: {
				think: "foraging",
				draft: "colonising",
				build: "fruiting",
				concluded: "sporulated",
				retired: "aborted",
			},
		});
	});
});

describe("the mycelium's words for what the workflow keeps", () => {
	it("names a quest a hypha, a subquest a ramus and a sidequest an anastomosis", () => {
		expect(saidKind("quest")).toBe("hypha");
		expect(saidKind("subquest")).toBe("ramus");
		expect(saidKind("sidequest")).toBe("anastomosis");
		expect(aKind("quest")).toBe("a hypha");
		expect(aKind("sidequest")).toBe("an anastomosis");
	});

	it("takes a kind by its word or the one a record keeps, in any case", () => {
		expect(keptKind("hypha")).toBe("quest");
		expect(keptKind(" Ramus ")).toBe("subquest");
		expect(keptKind("anastomosis")).toBe("sidequest");
		expect(keptKind("sidequest")).toBe("sidequest");
		expect(keptKind("plan")).toBeUndefined();
		expect(keptKind(undefined)).toBeUndefined();
	});

	it("says a hypha's growth from its front to its rest", () => {
		expect(
			(["driving", "active", "queued", "bench", "someday"] as const).map(
				saidPriority,
			),
		).toEqual(["apical", "vegetative", "primordial", "sclerotial", "latent"]);
		expect(keptPriority("apical")).toBe("driving");
		expect(keptPriority("bench")).toBe("bench");
		expect(keptPriority("urgent")).toBeUndefined();
	});

	it("says where a document and a hypha stand", () => {
		expect(
			["think", "draft", "build", "concluded", "retired"].map(saidStage),
		).toEqual(["foraging", "colonising", "fruiting", "sporulated", "aborted"]);
		expect(saidStage("idle")).toBe("idle");
		expect(saidStatus("concluded")).toBe("autolysed");
		expect(saidStatus("retired")).toBe("regressed");
		expect(saidStatus("blocked")).toBe("blocked");
	});

	it("says where a hypha stands in the words the tool takes back", () => {
		expect(
			saidStanding({
				kind: "subquest",
				status: "active",
				priority: "driving",
				parent: LEADING,
			}),
		).toBe(
			`kind: ramus  status: growing  priority: apical  leading: ${LEADING}`,
		);
		expect(
			saidStanding({
				kind: "quest",
				status: "paused",
				priority: "unranked",
				parent: null,
			}),
		).toBe("kind: hypha  status: paused  priority: unranked  leading: none");
	});

	it("keeps a status by the record's word, whichever word a filter says", () => {
		expect(
			["growing", "active", "autolysed", "Regressed", "paused"].map(keptStatus),
		).toEqual(["active", "active", "concluded", "retired", "paused"]);
	});

	it("keeps an action by the workflow's word, whatever word said it", () => {
		expect(keptAction("germinate")).toBe("create");
		expect(keptAction("create")).toBe("create");
		expect(keptAction("journal")).toBe("journal");
		expect(saidActions("create")).toEqual(["germinate"]);
		expect(saidActions("journal")).toEqual(["journal"]);
	});

	it("says by its word whether an ending is a hypha's or a document's", () => {
		expect(saidActions("conclude")).toEqual(["autolyse", "sporulate"]);
		expect(saidActions("retire")).toEqual(["regress", "abort"]);
		expect(endsWhat("autolyse")).toBe("quest");
		expect(endsWhat("regress")).toBe("quest");
		expect(endsWhat("sporulate")).toBe("document");
		expect(endsWhat("abort")).toBe("document");
		expect(endsWhat("conclude")).toBeUndefined();
		expect(saidSeal("conclude")).toBe("autolyse");
		expect(saidSeal("retire")).toBe("regress");
	});

	it("knows the tool by its name and the one it had", () => {
		expect(["hypha", "quest", "work"].filter(isHyphaTool)).toEqual([
			"hypha",
			"quest",
		]);
	});
});

describe("a hypha's tag", () => {
	it("is the six letters and digits its long id ends in", () => {
		expect(tagOf("QEST-20261128-F0BKO3")).toBe("F0BKO3");
		expect(tagOf("HYPH-20261128-F0BKO3")).toBe("F0BKO3");
		expect(tagOf("F0BKO3")).toBe("F0BKO3");
		expect(saidId("QEST-20261128-F0BKO3")).toBe("F0BKO3");
		expect(saidId("PLAN-20261128-F0BKO3")).toBe("PLAN-20261128-F0BKO3");
	});

	it("is no document's id, and no other word", () => {
		expect(tagOf("PLAN-20261128-F0BKO3")).toBeUndefined();
		expect(tagOf("f0bko3")).toBeUndefined();
		expect(
			["F0BKO3", "QEST-20261128-F0BKO3", "F0BKO", "f0bko3"].filter(isTag),
		).toEqual(["F0BKO3"]);
	});
});
