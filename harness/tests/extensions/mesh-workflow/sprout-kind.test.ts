/**
 * What mesh_sprout does with the kind of work a call hands over: the
 * kind goes to mycelium as its role named as a model, only where the
 * machine the start lands on says a start there takes one, and the
 * answer says what the kind chose.
 *
 * A pi from before roles ends at once on `role/find`, so a start that
 * named one where the same start naming none began would be a start
 * lost to its kind.
 */

import { describe, expect, it } from "vitest";
import {
	kindOwed,
	type Seat,
	sproutFrom,
	sproutTool,
} from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { KIND_SAYS, WORK_KINDS } from "../../../lib/roles/index.ts";
import {
	AT_ITS_NODE,
	answering,
	inTurn,
	SPROUTED,
	STARTED,
	said,
	seat,
} from "./support/sprout.ts";

/** A seat on kestrel whose machines each say whether a start there takes a role. */
function seated(
	takes: Readonly<Record<string, boolean>>,
	from: Seat = seat(),
): Seat & { readonly asked: string[] } {
	const asked: string[] = [];
	return {
		...from,
		here: "kestrel",
		asked,
		takes: async (machine) => {
			asked.push(machine);
			return takes[machine] === true;
		},
	};
}

/** The models the arguments of a run of mycelium name. */
const models = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((arg) => arg.startsWith("--model"));

describe("the model mesh_sprout asks for", () => {
	it("asks for the kind's role where a worker's own machine takes one", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const from = seated({ kestrel: true });

		const answer = await sproutFrom(
			{ words: "tea", kind: "study" },
			"/work",
			"42P0R4",
			run,
			undefined,
			from,
		);

		expect(models(args[0]), "the model asked for").toEqual([
			"--model=role/build",
		]);
		expect(from.asked, "the machines asked of").toEqual(["kestrel"]);
		expect(args[0]?.slice(-2), "the words stay last").toEqual(["--", "tea"]);
		expect(said(answer), "what its kind chose").toContain(
			"Its kind, study, went as role/build: it runs on what the table of this machine names for that kind of work.",
		);
	});

	it("asks of the machine the call names, not the one it sits at", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const from = seated({ kestrel: true, osprey: false });

		const answer = await sproutFrom(
			{ words: "tea", kind: "find", machine: " osprey ", folder: "none" },
			"/work",
			"42P0R4",
			run,
			undefined,
			from,
		);

		expect(from.asked, "the machines asked of").toEqual(["osprey"]);
		expect(models(args[0]), "no model for a machine from before roles").toEqual(
			[],
		);
		expect(said(answer), "why its kind chose nothing").toContain(
			"Its kind, find, chose no model: no session on osprey says a start there takes a kind yet",
		);
	});

	it("names no model where its node places the start, and says how to have one", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const from = seated({ kestrel: true, skiff: true }, AT_ITS_NODE);

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			from,
		);

		expect(models(args[0]), "the model asked for").toEqual([]);
		expect(from.asked, "the machines asked of").toEqual([]);
		expect(said(answer), "how to have the kind choose").toContain(
			"Name a machine to have the kind choose.",
		);
	});

	it("asks for the role on a machine named from a person's own", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });

		await sproutFrom(
			{ words: "tea", kind: "chore", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seated({ skiff: true }, AT_ITS_NODE),
		);

		expect(models(args[0]), "the model asked for").toEqual([
			"--model=role/config",
		]);
	});

	it("names no model from a seat that can't say what a machine takes", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(models(args[0]), "the model asked for").toEqual([]);
		expect(said(answer), "why").toContain("Its kind, find, chose no model");
	});

	it("names no model and says nothing of a kind where a start made in code names none", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seated({ kestrel: true }),
		);

		expect(models(args[0]), "the model asked for").toEqual([]);
		expect(said(answer), "no word of a kind").not.toContain("kind");
	});

	// Its parser refuses before any node is asked, so nothing began: the
	// start is asked naming none, as before a kind chose one.
	it("asks once more naming no model where this machine's mycelium takes none", async () => {
		const { run, args } = inTurn([
			{
				code: 2,
				stdout: "",
				stderr: "error: unexpected argument '--model' found\n",
			},
			{ code: 0, stdout: SPROUTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seated({ kestrel: true }),
		);

		expect(args.map(models), "the model each ask named").toEqual([
			["--model=role/find"],
			[],
		]);
		expect(said(answer), "it began").toMatch(/^Asked on skiff, /u);
		expect(said(answer), "what became of its kind").toContain(
			"Its kind chose no model: this machine's mycelium is from before a sprout named one",
		);
	});

	it("says what the kind chose of a start that may have begun, and nothing of one that didn't", async () => {
		const mayHave = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			answering({ code: null, stdout: "", stderr: "", timedOut: true }).run,
			undefined,
			seated({ kestrel: true }),
		);
		const refused = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			answering({ code: 1, stdout: "", stderr: "no room for it\n" }).run,
			undefined,
			seated({ kestrel: true }),
		);

		expect(said(mayHave), "one that may have begun").toContain(
			"Its kind, find, went as role/find",
		);
		expect(said(refused), "one that began nothing").toMatch(
			/^⊘ Nothing was sprouted: no room for it/u,
		);
		expect(said(refused), "no word of a kind").not.toContain("Its kind");
	});
});

describe("mesh_sprout as a session reads it", () => {
	it("asks every call for a kind, one of the eight, in the words that were measured", () => {
		const parameters = sproutTool(false).parameters as unknown as {
			required?: string[];
			properties: { kind?: { enum?: string[]; description?: string } };
		};

		expect(parameters.required, "what a call must say").toContain("kind");
		expect(parameters.properties.kind?.enum, "the kinds").toEqual([
			...WORK_KINDS,
		]);
		expect(parameters.properties.kind?.description, "its words").toBe(
			KIND_SAYS,
		);
	});

	it("starts nothing for a call that came with no kind, and says the call that works", () => {
		const owed = kindOwed({});

		expect(owed === undefined ? "" : said(owed), "its answer").toBe(
			"⊘ Nothing was sprouted: this call names no kind of work, and the kind chooses what the new session runs on. Call mesh_sprout again as it was, with kind set to one of build, study, find, lead, chore, report, list, watch.",
		);
		expect(
			kindOwed({ kind: "role/find" }),
			"a word that is no kind",
		).toBeDefined();
		expect(kindOwed({ kind: "watch" }), "a kind").toBeUndefined();
	});
});
