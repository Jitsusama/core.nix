/**
 * What the kind of work a spawn names chooses for its new session:
 * the kind's role as its model, where the spawn names no model and
 * starts a fresh pi on this machine, whose pi holds the role, and
 * otherwise what the spawn would have started it on, with why. A pi
 * that holds no role ends at once on one, and the asking session's
 * own registry says which it holds. A role whose row names nothing
 * that pi can ask chooses nothing either: it would fall to a default
 * the machine may not name.
 */

import { describe, expect, it } from "vitest";
import {
	modelWords,
	spawnKindRefused,
	spawnOnKind,
} from "../../../../extensions/quest-workflow/verbs/spawn-model.ts";
import { shippedRoles } from "../../../../lib/roles/index.ts";

/** The table the package ships, as a machine with no rows of its own reads it. */
const shipped = async () => ({ table: shippedRoles() });

/** What a spawn's kind chooses on a machine that runs the shipped table. */
const chooses = (
	...[asked, runsOn, lands, models]: Parameters<typeof spawnOnKind>
) => spawnOnKind(asked, runsOn, lands, models, shipped);

/** What the spawn would run on with no kind said: the asking session's. */
const asking = {
	ok: true as const,
	model: { provider: "anthropic", id: "claude-opus-5-5" },
	thinkingLevel: "high",
};

const fresh = { fresh: true };

/** A registry whose pi can start a session on each of `held`. */
const holding = (...held: { provider: string; id: string }[]) => ({
	getAvailable: () => held,
});

/** The registry of a pi given the roles as models. */
const roles = holding(
	asking.model,
	{ provider: "role", id: "build" },
	{ provider: "role", id: "find" },
	{ provider: "role", id: "watch" },
);

/** The registry of a pi from before a role was a model. */
const none = holding(asking.model);

describe("the model a spawn's kind chooses", () => {
	it("is the kind's role, at its table's effort and not the asking session's", async () => {
		const on = await chooses({ kind: "study" }, asking, fresh, roles);

		expect(modelWords(on.runs), "what pi is started on").toBe("role/build");
		expect(on.said, "what the answer says").toBe(
			"Its kind, study, went as role/build: it runs on what this machine's table names for that kind of work.",
		);
	});

	it("keeps an effort the spawn itself names", async () => {
		const named = { ...asking, thinkingLevel: "low" };

		const on = await chooses(
			{ kind: "find", thinking: "low" },
			named,
			fresh,
			roles,
		);

		expect(modelWords(on.runs), "what pi is started on").toBe("role/find:low");
		expect(on.said, "what the answer says").toContain(
			"It thinks at low, as the spawn named.",
		);
	});

	it("names no role on another machine, whose pi nothing here speaks for", async () => {
		const away = await chooses(
			{ kind: "find" },
			asking,
			{ fresh: true, machine: "osprey" },
			roles,
		);

		expect(modelWords(away.runs), "what pi is started on").toBe(
			"anthropic/claude-opus-5-5:high",
		);
		expect(away.said, "why").toBe(
			"Its kind, find, chose no model: nothing here says the pi on osprey holds a role as a model, and one that holds none ends at once on role/find, so it runs on what the spawn would have started it on.",
		);
	});

	it("names no role where this machine's pi holds none", async () => {
		const on = await chooses({ kind: "watch" }, asking, fresh, none);

		expect(on.runs, "what it runs on").toBe(asking);
		expect(on.said, "why").toBe(
			"Its kind, watch, chose no model: this machine's pi holds no role as a model and would end at once on role/watch, so it runs on what the spawn would have started it on.",
		);
	});

	it("names no role its pi holds none of, though it holds another", async () => {
		const on = await chooses(
			{ kind: "report" },
			asking,
			fresh,
			holding({ provider: "role", id: "find" }),
		);

		expect(on.runs, "what it runs on").toBe(asking);
		expect(on.said, "why").toContain("would end at once on role/report");
	});

	// Such a role falls to the machine's default, and fails its first
	// request where settings name none: the asking session's model answers.
	it.each([
		["whose row is empty, as watching ships", "watch", roles],
		[
			"whose row names only models its pi can't ask",
			"find",
			holding({ provider: "role", id: "find" }),
		],
	])("names no role %s", async (_which, kind, models) => {
		const on = await chooses({ kind }, asking, fresh, models);

		expect(on.runs, "what it runs on").toBe(asking);
		expect(on.said, "why").toBe(
			`Its kind, ${kind}, chose no model: this machine's table names no model for role/${kind} that its pi can ask, so it runs on what the spawn would have started it on.`,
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
			const on = await chooses(asked, asking, lands, roles);

			expect(on.runs, "what it runs on").toBe(asking);
			expect(on.said, "what the answer says").toBe(
				`Its kind, find, chose no model: ${why}.`,
			);
		},
	);

	it.each([
		["none", {}],
		["a blank one", { kind: "  " }],
	])(
		"leaves a spawn that names %s as it was, saying nothing",
		async (_which, asked) => {
			const on = await chooses(asked, asking, fresh, roles);

			expect(on, "what it runs on").toEqual({ runs: asking });
		},
	);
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
		expect(
			spawnKindRefused({ kind: "  ", command: "pi" }),
			"a blank kind",
		).toBeUndefined();
	});
});
