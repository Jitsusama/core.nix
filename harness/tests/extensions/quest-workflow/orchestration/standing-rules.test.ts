/**
 * The standing rules a quest's sessions read: the Context of the quest
 * its own README names as the one it works to, an orchestrator's
 * flowing down to the quests below it until that road is taken out,
 * and its own where its README says it stands.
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
	it("are its orchestrator's Context section, and nothing else of it", () => {
		const rules = standingRulesFor(GRANDCHILD, read);

		expect(rules).toContain(MISSION);
		expect(rules).toContain("Canadian spelling. Never send Slack messages.");
		expect(rules).not.toContain("Replace the laptop.");
		expect(rules).not.toContain("journey.md");
	});

	it("are none for a quest with no orchestrator, or the orchestrator itself", () => {
		expect(standingRulesFor(LONER, read)).toBeNull();
		expect(standingRulesFor(MISSION, read)).toBeNull();
	});

	it("carry the quest's own Context after them when its README says it stands", () => {
		const rules = standingRulesFor(ROUTER, read) ?? "";

		expect([
			rules.includes("Canadian spelling."),
			rules.includes("Route each line to its owner."),
			rules.indexOf("Canadian") < rules.indexOf("Route each"),
		]).toEqual([true, true, true]);
	});

	it("carry its own Context alone when it stands with no orchestrator above", () => {
		const rules = standingRulesFor(HERMIT, read) ?? "";

		expect(rules).toContain("Route each line to its owner.");
		expect(rules).not.toContain("Canadian spelling.");
	});

	it("leave its own Context out when its README doesn't say it stands", () => {
		expect(standingRulesFor(KEEPER, read)).not.toContain("Route each line");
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

	it("stands in place of the orchestrator's, which a mark above no longer adds", () => {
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

	it("is none where it names what is no quest's id, which leaves the mark's road", () => {
		const rules = standingRulesFor(STRAY, read) ?? "";

		expect(rules).toContain("Canadian spelling.");
		expect(rules).not.toContain("../etc");
	});
});

describe("a quest that reads an orchestrator's Context by the mark above it", () => {
	it("is told how to keep it by naming that quest in its own README", () => {
		const rules = standingRulesFor(GRANDCHILD, read) ?? "";

		expect(rules).toContain(`works-to=${MISSION}`);
		expect(rules).toContain("hypha config");
	});

	it("is told that only once it hasn't: one that names it reads no such line", () => {
		expect(standingRulesFor(FOLLOWER, read)).not.toContain("works-to=");
	});

	it("is told it after the rules, so the rules still open what it reads", () => {
		const rules = standingRulesFor(CHILD, read) ?? "";

		expect(rules.indexOf("Canadian spelling.")).toBeLessThan(
			rules.indexOf("works-to="),
		);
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

	it("follow an edit to the orchestrator's Context", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD)).toContain("Canadian spelling.");

		const path = join(root, MISSION, "README.md");
		writeFileSync(
			path,
			readme(
				MISSION,
				{ orchestrator: true },
				MISSION_BODY.replace("Canadian", "British"),
			),
		);
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(CHILD)).toContain("British spelling.");
	});

	it("follow an edit to the quest's own standing Context", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(ROUTER)).toContain("Route each line to its owner.");

		const path = join(root, ROUTER, "README.md");
		writeFileSync(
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
		expect(rulesFor(CHILD)).not.toContain("Route each line to its owner.");

		expect(rulesFor(ROUTER)).toContain("Route each line to its owner.");
		expect(rulesFor(LONER), "a quest under no orchestrator").toBeNull();
	});

	it("follow the quest naming another quest as the one it works to", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD)).toContain("Canadian spelling.");

		const path = join(root, CHILD, "README.md");
		writeFileSync(path, readme(CHILD, { parent: MISSION, "works-to": LONER }));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(CHILD)).toContain("Mine alone.");
		expect(rulesFor(CHILD)).not.toContain("Canadian spelling.");
	});

	it("follow an edit to the Context of the quest it names", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHOOSER)).toContain("Mine alone.");

		const path = join(root, LONER, "README.md");
		writeFileSync(path, readme(LONER, {}, "\n## 🏰 Context\n\nOurs now.\n"));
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

	it("follow the quest moving out from under its orchestrator", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD)).toContain("Canadian spelling.");

		const path = join(root, CHILD, "README.md");
		writeFileSync(path, readme(CHILD, {}));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(CHILD)).toBeNull();
	});

	// A room is brought a quest's folder by its node's share, and the
	// folders above it may come after the session first asked.
	it("take up an orchestrator's README that comes to the quests after the session first asked", () => {
		rmSync(join(root, MISSION), { recursive: true });
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD)).toBeNull();

		mkdirSync(join(root, MISSION));
		writeFileSync(join(root, MISSION, "README.md"), store[MISSION] ?? "");

		expect(rulesFor(CHILD)).toContain("Canadian spelling.");
	});

	it("take up the README of a quest between it and its orchestrator that comes after", () => {
		rmSync(join(root, CHILD), { recursive: true });
		const rulesFor = standingRules(() => root);
		expect(rulesFor(GRANDCHILD)).toBeNull();

		mkdirSync(join(root, CHILD));
		writeFileSync(join(root, CHILD, "README.md"), store[CHILD] ?? "");

		expect(rulesFor(GRANDCHILD)).toContain("Canadian spelling.");
	});

	it("follow an edit to a README between it and its orchestrator that was there all along", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(GRANDCHILD)).toContain("Canadian spelling.");

		const path = join(root, CHILD, "README.md");
		writeFileSync(path, readme(CHILD, {}));
		const later = new Date(Date.now() + 5_000);
		utimesSync(path, later, later);

		expect(rulesFor(GRANDCHILD), "its parent left the mission").toBeNull();
	});

	it("are none once the orchestrator's README goes from the quests", () => {
		const rulesFor = standingRules(() => root);
		expect(rulesFor(CHILD)).toContain("Canadian spelling.");

		rmSync(join(root, MISSION), { recursive: true });

		expect(rulesFor(CHILD), "nothing says who leads it").toBeNull();
	});

	describe("on a machine its session was carried to", () => {
		let scratches: string;
		beforeEach(() => {
			scratches = mkdtempSync(join(tmpdir(), "standing-rules-above-"));
			rmSync(join(root, MISSION), { recursive: true });
			const copy = join(scratches, ".above", CHILD, MISSION);
			mkdirSync(copy, { recursive: true });
			writeFileSync(join(copy, "README.md"), store[MISSION] ?? "");
		});
		afterEach(() => rmSync(scratches, { recursive: true, force: true }));

		it("are none where the orchestrator's README isn't here and no copy is read", () => {
			expect(standingRules(() => root)(CHILD)).toBeNull();
		});

		it("are read from the copy its carry brought, saying how old that is", () => {
			const rules = standingRules(
				() => root,
				() => scratches,
			)(CHILD);

			expect(rules).toContain("Canadian spelling. Never send Slack messages.");
			expect(rules).toContain("as old as that carry");
		});

		it("are read from the copy brought of the quest it names as the one it works to", () => {
			const copy = join(scratches, ".above", FOLLOWER, MISSION);
			mkdirSync(copy, { recursive: true });
			writeFileSync(join(copy, "README.md"), store[MISSION] ?? "");

			const rules = standingRules(
				() => root,
				() => scratches,
			)(FOLLOWER);

			expect(rules).toContain("Canadian spelling. Never send Slack messages.");
			expect(rules).toContain("`works-to`");
			expect(rules).toContain("as old as that carry");
		});

		it("are the quests root's, said as any other, where the orchestrator lives here too", () => {
			mkdirSync(join(root, MISSION));
			writeFileSync(
				join(root, MISSION, "README.md"),
				readme(
					MISSION,
					{ orchestrator: true },
					MISSION_BODY.replace("Canadian", "British"),
				),
			);

			const rules = standingRules(
				() => root,
				() => scratches,
			)(CHILD);

			expect(rules).toContain("British spelling.");
			expect(rules).not.toContain("as old as that carry");
		});

		it("follow a later carry's copy", () => {
			const rulesFor = standingRules(
				() => root,
				() => scratches,
			);
			expect(rulesFor(CHILD)).toContain("Canadian spelling.");

			const path = join(scratches, ".above", CHILD, MISSION, "README.md");
			writeFileSync(
				path,
				readme(
					MISSION,
					{ orchestrator: true },
					MISSION_BODY.replace("Canadian", "British"),
				),
			);
			const later = new Date(Date.now() + 5_000);
			utimesSync(path, later, later);

			expect(rulesFor(CHILD)).toContain("British spelling.");
		});

		// A share brings a README as old as it was written elsewhere, which
		// may be the copy's own time to the millisecond.
		it("follow the quests root's README that comes after, though it is as old as the copy", () => {
			const rulesFor = standingRules(
				() => root,
				() => scratches,
			);
			expect(rulesFor(CHILD)).toContain("as old as that carry");
			const copy = join(scratches, ".above", CHILD, MISSION, "README.md");
			const written = new Date("2026-01-01T00:00:00.000Z");
			utimesSync(copy, written, written);
			expect(rulesFor(CHILD)).toContain("as old as that carry");

			mkdirSync(join(root, MISSION));
			const own = join(root, MISSION, "README.md");
			writeFileSync(own, store[MISSION] ?? "");
			utimesSync(own, written, written);

			expect(rulesFor(CHILD)).not.toContain("as old as that carry");
		});

		it("say how old the copy is of the orchestrator's rules alone, before the quest's own", () => {
			const rules =
				standingRules(
					() => root,
					() => scratches,
				)(ROUTER) ?? "";

			expect(rules, "the copy was brought for another quest").not.toContain(
				"as old as that carry",
			);

			const copy = join(scratches, ".above", ROUTER, MISSION);
			mkdirSync(copy, { recursive: true });
			writeFileSync(join(copy, "README.md"), store[MISSION] ?? "");
			const carried =
				standingRules(
					() => root,
					() => scratches,
				)(ROUTER) ?? "";

			expect(carried.indexOf("as old as that carry")).toBeGreaterThan(
				carried.indexOf("Canadian spelling."),
			);
			expect(carried.indexOf("as old as that carry")).toBeLessThan(
				carried.indexOf(`This hypha, ${ROUTER}, sets these`),
			);
		});

		it("say nothing of a copy that sets no rules, where the quest's own Context stands", () => {
			const copy = join(scratches, ".above", ROUTER, MISSION);
			mkdirSync(copy, { recursive: true });
			writeFileSync(
				join(copy, "README.md"),
				readme(MISSION, { orchestrator: true }),
			);

			const rules = standingRules(
				() => root,
				() => scratches,
			)(ROUTER);

			expect(rules).toContain("Route each line to its owner.");
			expect(rules).not.toContain("as old as that carry");
		});

		it("take up copies a carry lays after the session first asked", () => {
			rmSync(join(scratches, ".above"), { recursive: true });
			const rulesFor = standingRules(
				() => root,
				() => scratches,
			);
			expect(rulesFor(CHILD)).toBeNull();

			const copy = join(scratches, ".above", CHILD, MISSION);
			mkdirSync(copy, { recursive: true });
			writeFileSync(join(copy, "README.md"), store[MISSION] ?? "");

			expect(rulesFor(CHILD)).toContain("Canadian spelling.");
		});

		it("read no copy brought for another quest", () => {
			expect(
				standingRules(
					() => root,
					() => scratches,
				)(GRANDCHILD),
			).toBeNull();
		});
	});

	it("are none with no quest loaded", () => {
		expect(standingRules(() => root)(null)).toBeNull();
	});
});
