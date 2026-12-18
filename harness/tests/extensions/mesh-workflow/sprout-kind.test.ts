/**
 * What mesh_sprout does with the kind of work a call hands over: the
 * kind goes to mycelium as a word and never as a model, since the
 * machine the start lands on chooses what it runs on, and the answer
 * says what became of the kind.
 *
 * A mycelium or a node from before a sprout said a kind refuses the
 * word and begins nothing, so the same start is asked again without
 * it: no start is lost to its kind.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	kindOwed,
	sproutFrom,
	sproutTool,
} from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { registerTools } from "../../../extensions/mesh-workflow/tools.ts";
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

/** The words of a run of mycelium that say a kind. */
const kinds = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((arg) => arg.startsWith("--kind"));

/** The words of a run of mycelium that name a model. */
const models = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((arg) => arg.startsWith("--model"));

const WENT =
	"Its kind, find, went with it: the machine it lands on starts it on what its own table names for that kind of work, or on what it starts any session on where its harness is from before kinds.";

const UNSAID =
	"Its kind, find, went unsaid: this machine's mycelium or its node takes no kind of work yet, so it was asked saying none and runs on what its machine starts a session on.";

describe("the kind mesh_sprout hands on", () => {
	it.each([
		["a worker's session that names nothing", {}, seat(), SPROUTED],
		[
			"a worker's session that names a folder",
			{ folder: "none" },
			seat(),
			SPROUTED,
		],
		[
			"a worker's session that names a machine",
			{ machine: "osprey" },
			seat(),
			SPROUTED,
		],
		["a session at its own node", {}, AT_ITS_NODE, STARTED],
	])(
		"goes as the word the call said from %s, naming no model",
		async (_from, where, from, stdout) => {
			const { run, args } = answering({ code: 0, stdout, stderr: "" });

			const answer = await sproutFrom(
				{ words: "tea", kind: "find", ...where },
				"/work",
				"42P0R4",
				run,
				undefined,
				from,
			);

			expect(kinds(args[0]), "the kind said").toEqual(["--kind=find"]);
			expect(models(args[0]), "the model named").toEqual([]);
			expect(args[0]?.slice(-2), "the words stay last").toEqual(["--", "tea"]);
			expect(said(answer), "what became of its kind").toContain(WENT);
		},
	);

	it("goes as the kind said and not the role it folds to", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		await sproutFrom(
			{ words: "tea", kind: "study" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(kinds(args[0]), "the kind said").toEqual(["--kind=study"]);
	});

	it("says no kind and nothing of one where a start made in code names none", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(kinds(args[0]), "the kind said").toEqual([]);
		expect(said(answer), "no word of a kind").not.toContain("kind");
	});

	// Its parser refuses before any node is asked, so nothing began: the
	// start is asked saying none, as before a call said a kind.
	it.each([
		[
			"in its own mark",
			64,
			"\u2715 unexpected argument '--kind' found tip: a similar argument exists: '--in'\n  try  mycelium sprout --help\n",
		],
		["as clap says it", 2, "error: unexpected argument '--kind' found\n"],
	])(
		"asks once more saying no kind where this machine's mycelium refuses the flag %s",
		async (_how, code, stderr) => {
			const { run, args } = inTurn([
				{ code, stdout: "", stderr },
				{ code: 0, stdout: SPROUTED, stderr: "" },
			]);

			const answer = await sproutFrom(
				{ words: "tea", kind: "find" },
				"/work",
				"42P0R4",
				run,
				undefined,
				seat(),
			);

			expect(args.map(kinds), "the kind each ask said").toEqual([
				["--kind=find"],
				[],
			]);
			expect(said(answer), "it began").toMatch(/^Asked on skiff, /u);
			expect(said(answer), "what became of its kind").toContain(UNSAID);
			expect(said(answer), "no word that it went").not.toContain(
				"went with it",
			);
		},
	);

	// A node reads no ask it knows no field of, so nothing began there
	// either.
	it("asks once more saying no kind where its node refuses the field", async () => {
		const { run, args } = inTurn([
			{
				code: 1,
				stdout:
					'{"Err":"unknown field `kind`, expected one of `words`, `folder`, `on`"}\n',
				stderr: "",
			},
			{ code: 0, stdout: SPROUTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(args.map(kinds), "the kind each ask said").toEqual([
			["--kind=find"],
			[],
		]);
		expect(said(answer), "it began").toMatch(/^Asked on skiff, /u);
		expect(said(answer), "what became of its kind").toContain(UNSAID);
	});

	// Each refusal begins nothing, whichever comes first: a mycelium that
	// takes no name at its node's own socket, then a node that takes no
	// kind, still starts the work.
	it("starts the work where its name is refused first and its kind after", async () => {
		const { run, args } = inTurn([
			{
				code: 64,
				stdout: "",
				stderr:
					"mycelium sprout: --once names a sprout a worker's session asks, which the node's own socket takes no name for\n",
			},
			{
				code: 1,
				stdout:
					'{"Err":"unknown field `kind`, expected one of `words`, `folder`, `on`"}\n',
				stderr: "",
			},
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(args.map(kinds), "the kind each ask said").toEqual([
			["--kind=find"],
			["--kind=find"],
			[],
		]);
		expect(
			args.map((ask) => ask.filter((word) => word.startsWith("--once")).length),
			"the asks made under a name",
		).toEqual([1, 0, 0]);
		expect(said(answer), "it began").not.toContain("Nothing was sprouted");
		expect(said(answer), "what became of its kind").toContain(UNSAID);
	});

	// Asked again saying none, its kind never left, whatever became of
	// the start: a session must not think it may have gone with it.
	it.each([
		[
			"its node refused the field",
			{
				code: 1,
				stdout:
					'{"Err":"unknown field `kind`, expected one of `words`, `folder`, `on`"}\n',
				stderr: "",
			},
		],
		[
			"this machine's mycelium refused the flag",
			{
				code: 64,
				stdout: "",
				stderr:
					"✕ unexpected argument '--kind' found\n\n  tip: a similar argument exists: '--in'\n",
			},
		],
	])(
		"says a kind went unsaid where %s and the start then only may have begun",
		async (_who, refusal) => {
			const { run } = inTurn([
				refusal,
				{ code: null, stdout: "", stderr: "", timedOut: true },
			]);

			const mayHave = await sproutFrom(
				{ words: "tea", kind: "find" },
				"/work",
				"42P0R4",
				run,
				undefined,
				seat(),
			);

			expect(said(mayHave), "what became of its kind").toContain(UNSAID);
			expect(said(mayHave), "no word that it went").not.toContain(
				"went with it",
			);
		},
	);

	it("says a kind went unsaid where mycelium asked its node once more without it", async () => {
		const { run, args } = answering({
			code: 0,
			stdout: SPROUTED,
			stderr:
				"mycelium sprout: the node here is from before a sprout said its kind of work, so it is asked once more without it\n",
		});

		const answer = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(args, "how often it was asked").toHaveLength(1);
		expect(said(answer), "what became of its kind").toContain(UNSAID);
	});

	it("asks no second time where the start is refused for another reason, and says nothing of its kind", async () => {
		const { run, args } = inTurn([
			{ code: 1, stdout: "", stderr: "no room for it\n" },
			{ code: 0, stdout: SPROUTED, stderr: "" },
		]);

		const refused = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(args, "how often it was asked").toHaveLength(1);
		expect(said(refused), "one that began nothing").toMatch(
			/^⊘ Nothing was sprouted: no room for it/u,
		);
		expect(said(refused), "no word of a kind").not.toContain("Its kind");
	});

	it("says nothing of the kind of a start that only may have begun", async () => {
		const mayHave = await sproutFrom(
			{ words: "tea", kind: "find" },
			"/work",
			"42P0R4",
			answering({ code: null, stdout: "", stderr: "", timedOut: true }).run,
			undefined,
			seat(),
		);

		expect(said(mayHave), "no word of a kind").not.toContain("Its kind");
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

	it("is refused by the tool a session calls, before anything is read or asked", async () => {
		interface Tool {
			name: string;
			execute: (
				id: string,
				params: unknown,
			) => Promise<{ content: { type: string; text: string }[] }>;
		}
		const tools = new Map<string, Tool>();
		// The fake implements only what registerTools calls.
		const pi = {
			registerTool: (tool: Tool) => tools.set(tool.name, tool),
			on: () => undefined,
			sendMessage: () => undefined,
			events: { on: () => () => {}, emit: () => {} },
		};
		registerTools(pi as unknown as ExtensionAPI, () => undefined);

		// Called with no session's context: a call that got past the
		// refusal would fail reading one.
		const answer = await tools
			.get("mesh_sprout")
			?.execute("t1", { words: "why it fell" });

		expect(answer?.content[0]?.text).toContain(
			"Nothing was sprouted: this call names no kind of work",
		);
	});
});
