/**
 * What the kind of work a spawn names chooses for its new session:
 * the kind's role as its model, where the spawn names no model, starts
 * a fresh pi and lands where a start takes a role, and otherwise what
 * the spawn would have started it on, with why.
 */

import { describe, expect, it } from "vitest";
import {
	modelWords,
	spawnKindRefused,
	spawnOnKind,
} from "../../../../extensions/quest-workflow/verbs/spawn-model.ts";

/** What the spawn would run on with no kind said: the asking session's. */
const asking = {
	ok: true as const,
	model: { provider: "anthropic", id: "claude-opus-5-5" },
	thinkingLevel: "high",
};

const fresh = { fresh: true };
const yes = async () => true;
const no = async () => false;

describe("the model a spawn's kind chooses", () => {
	it("is the kind's role, at its table's effort and not the asking session's", async () => {
		const on = await spawnOnKind(
			{ kind: "study" },
			asking,
			fresh,
			yes,
			"skiff",
		);

		expect(modelWords(on.runs), "what pi is started on").toBe("role/build");
		expect(on.said, "what the answer says").toBe(
			"Its kind, study, went as role/build: it runs on what the table of this machine names for that kind of work.",
		);
	});

	it("keeps an effort the spawn itself names", async () => {
		const named = { ...asking, thinkingLevel: "low" };

		const on = await spawnOnKind(
			{ kind: "find", thinking: "low" },
			named,
			fresh,
			yes,
			"skiff",
		);

		expect(modelWords(on.runs), "what pi is started on").toBe("role/find:low");
		expect(on.said, "what the answer says").toContain(
			"It thinks at low, as the spawn named.",
		);
	});

	it("asks of the machine the session lands on", async () => {
		const asked: string[] = [];
		const takes = async (machine: string) => {
			asked.push(machine);
			return machine === "skiff";
		};

		const here = await spawnOnKind(
			{ kind: "find" },
			asking,
			fresh,
			takes,
			"skiff",
		);
		const away = await spawnOnKind(
			{ kind: "find" },
			asking,
			{ fresh: true, machine: "osprey" },
			takes,
			"skiff",
		);

		expect(asked, "the machines asked of").toEqual(["skiff", "osprey"]);
		expect(modelWords(here.runs), "here").toBe("role/find");
		expect(modelWords(away.runs), "on a machine from before roles").toBe(
			"anthropic/claude-opus-5-5:high",
		);
		expect(away.said, "why").toContain(
			"no session on osprey says a start there takes a kind yet",
		);
	});

	it.each([
		[
			"the spawn names a model",
			{ kind: "find", model: "anthropic/claude-opus-5-5" },
			fresh,
			"the spawn names one, which wins",
		],
		[
			"a session is taken up again",
			{ kind: "find" },
			{ fresh: false },
			"a session taken up again keeps the model it was started on",
		],
		[
			"another agent is started in pi's place",
			{ kind: "find" },
			{ fresh: true, swapped: "pi-claude" },
			"pi-claude is started there in pi's place, which keeps its own",
		],
	])(
		"chooses nothing where %s, and says why",
		async (_where, asked, lands, why) => {
			let consulted = false;
			const on = await spawnOnKind(
				asked,
				asking,
				lands,
				async () => {
					consulted = true;
					return true;
				},
				"skiff",
			);

			expect(on.runs, "what it runs on").toBe(asking);
			expect(on.said, "what the answer says").toBe(
				`Its kind, find, chose no model: ${why}.`,
			);
			expect(consulted, "whether any machine was asked of").toBe(false);
		},
	);

	it("leaves a spawn that names no kind as it was, saying nothing", async () => {
		const on = await spawnOnKind({}, asking, fresh, yes, "skiff");

		expect(on, "what it runs on").toEqual({ runs: asking });
	});

	it("runs on what it would have where the machine takes no role", async () => {
		const on = await spawnOnKind({ kind: "watch" }, asking, fresh, no, "skiff");

		expect(on.runs, "what it runs on").toBe(asking);
		expect(on.said, "why").toContain("Its kind, watch, chose no model");
	});
});

describe("a spawn whose kind can't be taken", () => {
	it("opens nothing for a word that is no kind of work, and says the kinds", () => {
		expect(spawnKindRefused({ kind: "research" }), "its refusal").toBe(
			"Nothing was opened: this call names a kind that is none, and the kind chooses what the new session runs on. Call hypha inoculate again as it was, with kind set to one of build, study, find, lead, chore, report, list, watch.",
		);
	});

	it("opens nothing for a kind beside a command of the caller's own", () => {
		expect(
			spawnKindRefused({ kind: "find", command: "pi --continue" }),
			"its refusal",
		).toMatch(/^kind can't go with command, .* Nothing was opened\.$/u);
	});

	it("takes a kind, and a spawn that says none", () => {
		expect(spawnKindRefused({ kind: " find " }), "a kind").toBeUndefined();
		expect(spawnKindRefused({ command: "pi" }), "no kind").toBeUndefined();
	});
});
