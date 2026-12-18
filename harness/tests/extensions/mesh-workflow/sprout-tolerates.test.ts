/**
 * mesh_sprout's `tolerates`: the keys of the taints a start's work
 * tolerates go to the node as the call says them, and a refusal that
 * names the keys to ask again with is answered with the call that
 * says them.
 *
 * A machine that takes only work tolerating a key refuses a start
 * that names it in words ending `ask again with --tolerate KEY`. One
 * machine counted five such refusals in four sessions in a day, and the tool took no such word, so each session
 * was told of a call it could not make.
 */

import { describe, expect, it } from "vitest";
import {
	sproutFrom,
	sproutTool,
} from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { RamusRoad } from "../../../extensions/mesh-workflow/tools/sprout-ramus.ts";
import type { Ran, RunProgram } from "../../../lib/mesh/sprout.ts";
import {
	AT_ITS_NODE,
	answering,
	inTurn,
	SPROUTED,
	STARTED,
	said,
	seat,
} from "./support/sprout.ts";

/** A worker's start that began. */
const BEGAN: Ran = { code: 0, stdout: SPROUTED, stderr: "" };

/** A node's refusal `why`, as `mycelium sprout -o json` prints it. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

/** How a node refuses a start naming a machine that declares two taints. */
const TWO_TAINTS =
	"nowhere: skiff takes only work that tolerates stepping, since not yet keyed and at main, and on-loan, since lent for a day: ask again with --tolerate stepping --tolerate on-loan";

/** How it refuses one that tolerates the first of them already. */
const ONE_TAINT =
	"nowhere: skiff takes only work that tolerates on-loan, since lent for a day: ask again with --tolerate on-loan";

/** What the command says of a node from before a sprout said what it tolerates. */
const OLDER =
	"the node here is older than a sprout's --tolerate, so nothing was started: without the word it would weigh each machine as for work that tolerates nothing. What mends it is a build of mycelium here that reads the word, this command's build or a later, which is for whoever keeps this machine to bring about. Until then no call asked of the node here sprouts a lane that tolerates a taint: a session that meets this tells its orchestrator, as a finding";

/** What the answer to a refusal that names keys says of what tolerating costs. */
const COSTS =
	"Each key goes to the node as said, which judges it. A machine declares a taint to keep work off it, and work that tolerates one may be stopped or moved while its machine is stepped, so say a key only for work that can be begun again.";

/** What it says of the other way, where the call named a machine. */
const OR_NO_MACHINE =
	"Or call it with machine left out, which lets the node choose a machine that takes the work as it is; from a session on a cloud machine that call leaves folder out too, or names a repository by its host.";

/** A call on skiff, with what else a case says. */
const onSkiff = (more: Partial<Parameters<typeof sproutFrom>[0]> = {}) => ({
	words: "tea",
	folder: "areas/rows",
	machine: "skiff",
	...more,
});

/** What the tool declares of the parameter `name`, in its own words. */
function declared(name: "tolerates" | "name"): string {
	const { properties } = sproutTool(false).parameters as unknown as {
		properties: Record<string, { description: string }>;
	};
	return properties[name]?.description ?? "";
}

/** The words of a run of mycelium that say a key its work tolerates. */
const tolerated = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((arg) => arg.startsWith("--tolerate"));

/** Asks `params` from a worker's seat, mycelium answering `ran`. */
async function asked(params: Parameters<typeof sproutFrom>[0], ran: Ran) {
	const { run, args } = answering(ran);
	const answer = await sproutFrom(
		params,
		"/home/tern",
		"42P0R4",
		run,
		undefined,
		seat(),
	);
	return { answer, args, text: said(answer) };
}

describe("the keys a call of mesh_sprout says its work tolerates", () => {
	it("go to mycelium each as a flag of its own, in the order said", async () => {
		const { args } = await asked(
			onSkiff({ tolerates: ["stepping", "on-loan"] }),
			BEGAN,
		);

		expect(tolerated(args[0])).toEqual([
			"--tolerate=stepping",
			"--tolerate=on-loan",
		]);
		expect(args).toHaveLength(1);
	});

	it.each([
		["none", {}],
		["an empty list", { tolerates: [] }],
	])(
		"leave the command as it was where the call says %s",
		async (_how, keys) => {
			const { args } = await asked(onSkiff(keys), BEGAN);

			expect(args).toEqual([
				[
					"sprout",
					"-o",
					"json",
					"--in=areas/rows",
					"--on=skiff",
					"--once=sprout-17-4bca",
					"--",
					"tea",
				],
			]);
		},
	);

	it("go as said whatever they name, since the node judges a key and the tool holds no list of them", async () => {
		const { args, text } = await asked(
			onSkiff({ tolerates: ["a-key-of-tomorrow-9"] }),
			BEGAN,
		);

		expect(tolerated(args[0])).toEqual(["--tolerate=a-key-of-tomorrow-9"]);
		expect(text).toMatch(/^Sprouted on skiff/u);
	});

	it("go with a start its node places, and at a node's own socket", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });

		await sproutFrom(
			{ words: "tea", tolerates: ["stepping"] },
			"/work",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(args[0]).toContain("--need=cloud");
		expect(tolerated(args[0])).toEqual(["--tolerate=stepping"]);
	});

	it("are declared with what tolerating costs, and that the node judges them", () => {
		const description = declared("tolerates");

		expect(description).toContain(
			"work that tolerates one may be stopped or moved while its machine is stepped, so say a key only for work that can be begun again",
		);
		expect(description).toContain(
			"Each goes to the node as said, in order, and the node judges it",
		);
	});
});

describe("a key that is not one plain word", () => {
	it.each([
		["two words", "stepping on-loan"],
		["a flag", "--on=kestrel"],
		["a key and a value", "stepping=yes"],
	])("starts nothing, mycelium never run: %s", async (_how, key) => {
		const { answer, args, text } = await asked(
			onSkiff({ tolerates: [key] }),
			BEGAN,
		);

		expect(text).toBe(
			"⊘ Nothing was sprouted: key 1 of tolerates is not one plain word, of letters, digits and hyphens alone and opening with a letter or a digit, so nothing was asked. Ask again with each key as the refusal that named it wrote it, or with tolerates left out, which tolerates nothing.",
		);
		expect(answer.details).toEqual({});
		expect(args).toEqual([]);
	});

	it("germinates no ramus for a call that gives a title", async () => {
		const wanted: string[] = [];
		const ramus: RamusRoad = {
			wanted: async (title) => {
				wanted.push(title);
				return { none: true };
			},
			back: async () => ({ back: true }),
		};
		const { run, args } = answering(BEGAN);

		const answer = await sproutFrom(
			onSkiff({ title: "Brew the tea", tolerates: ["-x"] }),
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			{ ...seat(), ramus },
		);

		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: key 1 of tolerates/u,
		);
		expect(wanted).toEqual([]);
		expect(args).toEqual([]);
	});
});

describe("a start refused in words that end on the keys to ask again with", () => {
	it("is answered the node's words, then the call that says each key, or the one that names no machine", async () => {
		const { answer, args, text } = await asked(onSkiff(), refusing(TWO_TAINTS));

		expect(text).toBe(
			`⊘ Nothing was sprouted: ${TWO_TAINTS}. That is another ask, and from here it is mesh_sprout called as this call was, with tolerates: ["stepping", "on-loan"] and no name. ${COSTS} ${OR_NO_MACHINE}`,
		);
		expect(answer.details).toEqual({});
		expect(args, "asked once").toHaveLength(1);
	});

	it("names the keys the call said already before those the refusal adds", async () => {
		const { text } = await asked(
			onSkiff({ tolerates: ["stepping"] }),
			refusing(ONE_TAINT),
		);

		expect(text).toContain(
			'with tolerates: ["stepping", "on-loan"] and no name.',
		);
	});

	it("says nothing of naming no machine where the call named none", async () => {
		const { run } = inTurn([refusing(ONE_TAINT), refusing(ONE_TAINT)]);

		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(said(answer)).toContain('with tolerates: ["on-loan"] and no name.');
		expect(said(answer)).not.toContain("machine left out");
	});

	it("keeps a name the call brought, for the ask it was an earlier answer's of", async () => {
		const { answer, text } = await asked(
			onSkiff({ name: "sprout-9-aaaa" }),
			refusing(TWO_TAINTS),
		);

		expect(text).toMatch(
			/or names a repository by its host\. This ask came under name: "sprout-9-aaaa", an earlier answer's: ask under it again only with what that earlier ask named, so a lane it began is joined and none begun twice\.$/u,
		);
		expect(answer.details).toEqual({ name: "sprout-9-aaaa" });
	});

	it("is answered as it came where its refusal names no key", async () => {
		const why =
			"nowhere: skiff is out of reach; no flag asks past that, and work that names no machine goes wherever one takes it";

		const { text } = await asked(onSkiff(), refusing(why));

		expect(text).toBe(
			`⊘ Nothing was sprouted: ${why}. If you ask again, call mesh_sprout with the same words, folder, machine and tolerates, and name: "sprout-17-4bca", so a lane this ask did begin is joined and none begun twice.`,
		);
	});
});

describe("a call that says a key, asked of a node from before the word", () => {
	it("is answered the command's words whole, with no name to ask again under", async () => {
		const { answer, args, text } = await asked(
			onSkiff({ tolerates: ["stepping"] }),
			refusing(OLDER),
		);

		expect(text).toBe(`⊘ Nothing was sprouted: ${OLDER}`);
		expect(answer.details).toEqual({});
		expect(args, "asked once").toHaveLength(1);
	});

	it("is asked no second time as plain work where it named no machine", async () => {
		const { run, args } = answering(refusing(OLDER));

		const answer = await sproutFrom(
			{ words: "tea", tolerates: ["stepping"] },
			"/work",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(said(answer)).toBe(`⊘ Nothing was sprouted: ${OLDER}`);
		expect(args, "asked once").toHaveLength(1);
	});
});

describe("the name a call asks again under", () => {
	it("is declared to hold the keys as it holds the words, the folder and the machine", () => {
		expect(declared("name")).toContain(
			"with the same words, folder, machine and tolerates",
		);
	});

	it("joins a start that may have begun only with the same keys, as its answer says", async () => {
		const { text } = await asked(onSkiff({ tolerates: ["stepping"] }), {
			code: 0,
			stdout: JSON.stringify({
				Err: "the link to skiff dropped before it answered",
			}),
			stderr: "",
		});

		expect(text).toMatch(
			/To ask again, call mesh_sprout with the same words, folder, machine and tolerates, and name: "sprout-17-4bca"\.$/u,
		);
	});
});

describe("a piece asked as a ramus that says a key", () => {
	const RAMUS = "QEST-20261218-R4MU5A";
	const CANT_GIVE = `skiff can't give tern hypha ${RAMUS} to write, so nothing was started: a sprout that names no hypha starts a session that makes a hypha of its own`;

	/** Brews the tea as a ramus tolerating stepping, mycelium answering `rans` in turn. */
	async function brewed(rans: readonly Ran[]) {
		const { run, args } = inTurn(rans);
		const taken: string[] = [];
		const taking: RunProgram = async (program, words, options) =>
			words.includes("--help")
				? { code: 0, stdout: "  --quest <ID>\n  --give\n", stderr: "" }
				: run(program, words, options);
		const ramus: RamusRoad = {
			wanted: async () => ({
				ramus: RAMUS,
				under: "QEST-20261217-L34D0A",
				made: true,
			}),
			back: async (id) => {
				taken.push(id);
				return { back: true };
			},
		};
		const answer = await sproutFrom(
			onSkiff({ title: "Brew the tea", tolerates: ["stepping"] }),
			"/home/tern",
			"42P0R4",
			taking,
			undefined,
			{ ...seat(), ramus },
		);
		return { args, taken, text: said(answer) };
	}

	it("carries the key with the ramus it names", async () => {
		const { args } = await brewed([BEGAN]);

		expect(args[0]).toContain(`--quest=${RAMUS}`);
		expect(tolerated(args[0])).toEqual(["--tolerate=stepping"]);
	});

	it("carries it too where the piece is asked again as a cell of its own", async () => {
		const { args } = await brewed([refusing(CANT_GIVE), BEGAN]);

		expect(args).toHaveLength(2);
		expect(args[1]?.join(" ")).not.toContain("--quest");
		expect(tolerated(args[1])).toEqual(["--tolerate=stepping"]);
	});

	it("is asked no other way of a node from before the word, and its ramus stands", async () => {
		const { args, taken, text } = await brewed([refusing(OLDER), BEGAN]);

		expect(args, "asked once").toHaveLength(1);
		expect(taken).toEqual([]);
		expect(text).toMatch(
			new RegExp(`^⊘ Nothing was sprouted: ${OLDER.slice(0, 60)}`, "u"),
		);
		expect(text).toContain("the piece was asked no other way");
	});
});
