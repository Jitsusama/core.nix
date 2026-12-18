/**
 * The standing rules a quest's sessions read: the Context of the quest
 * its own README names as the one it works to, and its own where its
 * README says it stands. A mark a quest above still carries sets none.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	standingRules,
	standingRulesFor,
} from "../../../../extensions/quest-workflow/orchestration/standing-rules.ts";
import { vouchChanged } from "../../../../lib/internal/quest/documents/vouched.ts";

const MISSION = "QEST-20260101-MISSON";
const CHILD = "QEST-20260101-CHILDQ";
const GRANDCHILD = "QEST-20260101-GRANDC";
const LONER = "QEST-20260101-LONERQ";
const ROUTER = "QEST-20260101-ROUTER";
const HERMIT = "QEST-20260101-HERMIT";
const KEEPER = "QEST-20260101-KEEPER";
const CHOOSER = "QEST-20260101-CHOOSR";
const FOLLOWER = "QEST-20260101-FOLLWR";
const ELSEWHERE = "QEST-20260101-ELSEWR";
const ADRIFT = "QEST-20260101-ADRIFT";
const NOWHERE = "QEST-20260101-NOWHER";
const NARCISSUS = "QEST-20260101-NARCIS";
const STRAY = "QEST-20260101-STRAYQ";
const PICKY = "QEST-20260101-PICKYQ";

const ROUTER_BODY = "\n## 🏰 Context\n\nRoute each line to its owner.\n";

/**
 * Write `text` at `path` as the hypha tool writes a README, vouching
 * for every part of it: what a plain write changed is held back
 * (`rules-vouched.test.ts`).
 */
function toolWrote(path: string, text: string): void {
	writeFileSync(path, text);
	vouchChanged(path, undefined, text);
}

function readme(
	id: string,
	fields: Record<string, string | boolean>,
	body = "",
): string {
	const lines = Object.entries(fields).map(
		([key, value]) => `${key}: ${value}`,
	);
	return `---\nid: ${id}\nkind: quest\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01\n${lines.join("\n")}\n---\n\n# ${id}\n${body}`;
}

const MISSION_BODY = [
	"",
	"## 🧭 Purpose",
	"",
	"Replace the laptop.",
	"",
	"## 🏰 Context",
	"",
	"**Rules.** Canadian spelling. Never send Slack messages.",
	"",
	"## 🌄 Journey",
	"",
	"See attachments/journey.md.",
].join("\n");

const store: Record<string, string> = {
	[MISSION]: readme(MISSION, { orchestrator: true }, MISSION_BODY),
	[CHILD]: readme(CHILD, { parent: MISSION }),
	[GRANDCHILD]: readme(GRANDCHILD, { parent: CHILD }),
	[LONER]: readme(LONER, {}, "\n## 🏰 Context\n\nMine alone.\n"),
	[ROUTER]: readme(
		ROUTER,
		{ parent: MISSION, "context-stands": true },
		ROUTER_BODY,
	),
	[HERMIT]: readme(HERMIT, { "context-stands": true }, ROUTER_BODY),
	[KEEPER]: readme(KEEPER, { parent: MISSION }, ROUTER_BODY),
	// Under no mark, and working to an unmarked quest's Context.
	[CHOOSER]: readme(CHOOSER, { "works-to": LONER }),
	// Under the mission, and naming it as the one it works to.
	[FOLLOWER]: readme(FOLLOWER, { parent: MISSION, "works-to": MISSION }),
	// Under the mission, and working to another quest's Context.
	[ELSEWHERE]: readme(ELSEWHERE, { parent: MISSION, "works-to": LONER }),
	[ADRIFT]: readme(ADRIFT, { "works-to": NOWHERE }),
	[NARCISSUS]: readme(
		NARCISSUS,
		{ "works-to": NARCISSUS },
		"\n## 🏰 Context\n\nOnly me.\n",
	),
	[STRAY]: readme(STRAY, { parent: MISSION, "works-to": "../etc" }),
	[PICKY]: readme(
		PICKY,
		{ "works-to": LONER, "context-stands": true },
		ROUTER_BODY,
	),
};
const read = (id: string) => store[id];

describe("the standing rules a quest's session starts with", () => {
	it("are none under a quest still marked an orchestrator, whose Context no mark hands down", () => {
		expect(standingRulesFor(CHILD, read)).toBeNull();
		expect(standingRulesFor(GRANDCHILD, read)).toBeNull();
	});

	it("are none for a quest that names none, marked or not", () => {
		expect(standingRulesFor(LONER, read)).toBeNull();
		expect(standingRulesFor(MISSION, read)).toBeNull();
	});

	it("carry its own Context alone when its README says it stands, under a mark or not", () => {
		const under = standingRulesFor(ROUTER, read) ?? "";
		const alone = standingRulesFor(HERMIT, read) ?? "";

		expect([
			under.includes("Route each line to its owner."),
			under.includes("Canadian spelling."),
			alone.includes("Route each line to its owner."),
		]).toEqual([true, false, true]);
	});

	it("leave its own Context out when its README doesn't say it stands", () => {
		expect(standingRulesFor(KEEPER, read)).toBeNull();
	});
});

describe("the Context a quest's own README names as the one it works to", () => {
	it("stands for its sessions, whether or not that quest is marked or above it", () => {
		const rules = standingRulesFor(CHOOSER, read);

		expect(rules).toContain("Mine alone.");
		expect(rules).toContain(LONER);
	});

	it("is said as the quest's own choice, never as a quest above setting it", () => {
		const rules = standingRulesFor(CHOOSER, read) ?? "";

		expect(rules).toContain("`works-to`");
		expect(rules).not.toMatch(/orchestrat|below it|above/);
	});

	it("is the only Context read under a marked quest, which adds none of its own", () => {
		const rules = standingRulesFor(ELSEWHERE, read) ?? "";

		expect(rules).toContain("Mine alone.");
		expect(rules).not.toContain("Canadian spelling.");
	});

	it("is said once, as its own choice, where it names the orchestrator above it", () => {
		const rules = standingRulesFor(FOLLOWER, read) ?? "";

		expect(rules.split("Canadian spelling.")).toHaveLength(2);
		expect(rules).toContain("`works-to`");
		expect(rules).not.toMatch(/orchestrat|below it/);
	});

	it("carries the quest's own Context after it when that stands too", () => {
		const rules = standingRulesFor(PICKY, read) ?? "";

		expect([
			rules.includes("Mine alone."),
			rules.includes("Route each line to its owner."),
			rules.indexOf("Mine alone.") < rules.indexOf("Route each"),
		]).toEqual([true, true, true]);
	});

	it("says so where no README of the quest it names is on this machine", () => {
		const rules = standingRulesFor(ADRIFT, read) ?? "";

		expect(rules).toContain(NOWHERE);
		expect(rules).toContain("holds no README of it");
	});

	it("is none where a quest names itself, whose own Context stands another way", () => {
		expect(standingRulesFor(NARCISSUS, read)).toBeNull();
	});

	it("is none where it names what is no quest's id, under a marked quest or not", () => {
		expect(standingRulesFor(STRAY, read)).toBeNull();
	});
});

describe("the standing rules for the loaded quest", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "standing-rules-"));
		for (const [id, text] of Object.entries(store)) {
			mkdirSync(join(root, id));
			writeFileSync(join(root, id, "README.md"), text);
		}
	});
	afterEach(() => rmSync(root, { recursive: true, force: true }));

	it("follow an edit to the quest's own standing Context", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(ROUTER)).toContain("Route each line to its owner.");

		const path = join(root, ROUTER, "README.md");
		toolWrote(
			path,
			readme(
				ROUTER,
				{ parent: MISSION, "context-stands": true },
				ROUTER_BODY.replace("its owner", "whoever owns it"),
			),
		);
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(ROUTER)).toContain("Route each line to whoever owns it.");
	});

	it("are another quest's once that one is loaded, though no README changed", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHOOSER)).not.toContain("Route each line to its owner.");

		expect(rulesFor(ROUTER)).toContain("Route each line to its owner.");
		expect(rulesFor(LONER), "a quest that names none").toBeNull();
	});

	it("follow the quest naming a quest as the one it works to", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD), "under a mark, naming none").toBeNull();

		const path = join(root, CHILD, "README.md");
		toolWrote(path, readme(CHILD, { parent: MISSION, "works-to": LONER }));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(CHILD)).toContain("Mine alone.");
	});

	it("follow an edit to the Context of the quest it names", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHOOSER)).toContain("Mine alone.");

		const path = join(root, LONER, "README.md");
		toolWrote(path, readme(LONER, {}, "\n## 🏰 Context\n\nOurs now.\n"));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(CHOOSER)).toContain("Ours now.");
	});

	it("take up the README of the quest it names that comes after the session first asked", () => {
		rmSync(join(root, LONER), { recursive: true });
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHOOSER)).toContain("holds no README of it");

		mkdirSync(join(root, LONER));
		writeFileSync(join(root, LONER, "README.md"), store[LONER] ?? "");

		expect(rulesFor(CHOOSER)).toContain("Mine alone.");
	});

	it("follow the quest naming none any more", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(FOLLOWER)).toContain("Canadian spelling.");

		const path = join(root, FOLLOWER, "README.md");
		toolWrote(path, readme(FOLLOWER, { parent: MISSION }));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(FOLLOWER), "the mark above it sets none").toBeNull();
	});

	it("say no README is here once the one it names goes from the quests", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(FOLLOWER)).toContain("Canadian spelling.");

		rmSync(join(root, MISSION), { recursive: true });

		expect(rulesFor(FOLLOWER)).toContain("holds no README of it");
	});

	describe("on a machine its session was carried to", () => {
		let scratches: string;
		const carried = () =>
			standingRules(
				() => root,
				() => scratches,
			);
		const layCopy = (quest: string, named: string, text: string) => {
			const copy = join(scratches, ".above", quest, named);
			mkdirSync(copy, { recursive: true });
			writeFileSync(join(copy, "README.md"), text);
			return join(copy, "README.md");
		};
		beforeEach(() => {
			scratches = mkdtempSync(join(tmpdir(), "standing-rules-above-"));
			rmSync(join(root, MISSION), { recursive: true });
			layCopy(FOLLOWER, MISSION, store[MISSION] ?? "");
		});
		afterEach(() => rmSync(scratches, { recursive: true, force: true }));

		it("say no README is here where the one it names isn't and no copy is read", () => {
			const rules = standingRules(() => root)(FOLLOWER);

			expect(rules).toContain("holds no README of it");
			expect(rules).not.toContain("Canadian spelling.");
		});

		it("are read from the copy its carry brought, saying how old that is", () => {
			const rules = carried()(FOLLOWER);

			expect(rules).toContain("Canadian spelling. Never send Slack messages.");
			expect(rules).toContain("`works-to`");
			expect(rules).toContain("as old as that carry");
		});

		it("are the quests root's, said as any other, where the quest it names lives here too", () => {
			mkdirSync(join(root, MISSION));
			writeFileSync(
				join(root, MISSION, "README.md"),
				readme(
					MISSION,
					{ orchestrator: true },
					MISSION_BODY.replace("Canadian", "British"),
				),
			);

			const rules = carried()(FOLLOWER);

			expect(rules).toContain("British spelling.");
			expect(rules).not.toContain("as old as that carry");
		});

		it("follow a later carry's copy", () => {
			const rulesFor = carried();
			expect(rulesFor(FOLLOWER)).toContain("Canadian spelling.");

			const path = layCopy(
				FOLLOWER,
				MISSION,
				readme(
					MISSION,
					{ orchestrator: true },
					MISSION_BODY.replace("Canadian", "British"),
				),
			);
			const later = new Date(Date.now() + 5_000);
			utimesSync(path, later, later);

			expect(rulesFor(FOLLOWER)).toContain("British spelling.");
		});

		// A share brings a README as old as it was written elsewhere, which
		// may be the copy's own time to the millisecond.
		it("follow the quests root's README that comes after, though it is as old as the copy", () => {
			const rulesFor = carried();
			expect(rulesFor(FOLLOWER)).toContain("as old as that carry");
			const copy = join(scratches, ".above", FOLLOWER, MISSION, "README.md");
			const written = new Date("2026-01-01T00:00:00.000Z");
			utimesSync(copy, written, written);
			expect(rulesFor(FOLLOWER)).toContain("as old as that carry");

			mkdirSync(join(root, MISSION));
			const own = join(root, MISSION, "README.md");
			writeFileSync(own, store[MISSION] ?? "");
			utimesSync(own, written, written);

			expect(rulesFor(FOLLOWER)).not.toContain("as old as that carry");
		});

		it("say how old the copy is of the rules it names alone, before the quest's own", () => {
			const here = carried()(PICKY) ?? "";

			expect(here, "the quest it names lives here").not.toContain(
				"as old as that carry",
			);

			rmSync(join(root, LONER), { recursive: true });
			layCopy(PICKY, LONER, store[LONER] ?? "");
			const brought = carried()(PICKY) ?? "";

			expect(brought.indexOf("as old as that carry")).toBeGreaterThan(
				brought.indexOf("Mine alone."),
			);
			expect(brought.indexOf("as old as that carry")).toBeLessThan(
				brought.indexOf(`This hypha, ${PICKY}, sets these`),
			);
		});

		it("say nothing of a copy that sets no rules, where the quest's own Context stands", () => {
			rmSync(join(root, LONER), { recursive: true });
			layCopy(PICKY, LONER, readme(LONER, {}));

			const rules = carried()(PICKY);

			expect(rules).toContain("Route each line to its owner.");
			expect(rules).not.toContain("as old as that carry");
		});

		it("take up copies a carry lays after the session first asked", () => {
			rmSync(join(scratches, ".above"), { recursive: true });
			const rulesFor = carried();
			expect(rulesFor(FOLLOWER)).not.toContain("Canadian spelling.");

			layCopy(FOLLOWER, MISSION, store[MISSION] ?? "");

			expect(rulesFor(FOLLOWER)).toContain("Canadian spelling.");
		});

		it("read no copy brought for another quest", () => {
			writeFileSync(
				join(root, CHILD, "README.md"),
				readme(CHILD, { "works-to": MISSION }),
			);

			const rules = carried()(CHILD);

			expect(rules).toContain("holds no README of it");
			expect(rules).not.toContain("Canadian spelling.");
		});
	});

	it("are none with no quest loaded", () => {
		expect(standingRules(() => root)(null)).toBeNull();
	});
});
