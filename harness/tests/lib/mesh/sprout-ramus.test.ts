/**
 * A sprout that names the ramus its lane extends: the words mycelium
 * is run with, and which answers say that nothing began.
 *
 * On 18 December 2026 a ramus germinated on one cloud machine was not
 * on the machine its lane stood on, whose extend of it was refused, so
 * a piece of a hypha's work made a hypha of its own. A sprout now names
 * the ramus and asks that the lane's machine be given it first. A
 * refusal that began nothing is met by the same sprout naming no
 * hypha, and no other refusal is: a node may refuse after a session
 * began, and then the ramus stays given.
 */

import { describe, expect, it } from "vitest";
import { sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import { beganNothing } from "../../../lib/mesh/sprout-ramus.ts";
import { answering } from "./support/sprout.ts";

const RAMUS = "QEST-20261218-R4MU5A";

/** A worker's sprout that names a ramus and asks that it be given. */
const NAMING = {
	words: "tea",
	worker: true,
	once: "sprout-1",
	quest: RAMUS,
	give: true,
} as const;

/** A node's refusal as `mycelium sprout -o json` prints it, ending well. */
const refusing = (why: string) =>
	answering({
		code: 0,
		stdout: `${JSON.stringify({ Err: why })}\n`,
		stderr: "",
	});

describe("the words a sprout names its ramus by", () => {
	it("names the hypha and asks that it be given", () => {
		expect(sproutArguments(NAMING)).toEqual([
			"sprout",
			"-o",
			"json",
			"--once=sprout-1",
			`--quest=${RAMUS}`,
			"--give",
			"--",
			"tea",
		]);
	});

	it("names it alone where no gift is asked, as at a node's own socket", () => {
		const args = sproutArguments({ words: "tea", quest: RAMUS });

		expect(args).toContain(`--quest=${RAMUS}`);
		expect(args).not.toContain("--give");
	});

	it("names no id for a hypha to be made under beside it, since mycelium takes one or the other", () => {
		const args = sproutArguments({ ...NAMING, madeAs: "QEST-20261218-M1NT3D" });

		expect(args.filter((arg) => arg.startsWith("--quest-as"))).toEqual([]);
	});

	it("asks no gift of a sprout that names no hypha", () => {
		const args = sproutArguments({ words: "tea", worker: true, give: true });

		expect(args).not.toContain("--give");
		expect(args.filter((arg) => arg.startsWith("--quest"))).toEqual([]);
	});
});

describe("a sprout naming a ramus that began nothing", () => {
	it.each([
		["clap's own refusal", 2, "error: unexpected argument '--give' found\n"],
		[
			"mycelium's drawing of it",
			64,
			"mycelium: unexpected argument '--give' found\n",
		],
		[
			"a mycelium from before a sprout named a hypha",
			64,
			"mycelium: unexpected argument '--quest' found\n",
		],
	])(
		"is said where this machine's mycelium takes neither word, by %s, and never asks without them",
		async (_name, code, stderr) => {
			const { run, asked } = answering({ code, stdout: "", stderr });

			const answer = await sprout(NAMING, "/", run);

			expect(answer).toEqual({
				ok: false,
				reason:
					"this machine's mycelium is from before a sprout could name the hypha its session extends and ask that it be given, so nothing was asked and nothing began",
				nothingAsked: true,
			});
			expect(beganNothing(answer), "nothing began of it").toBe(true);
			expect(
				asked,
				"it is asked once, never naming the hypha alone",
			).toHaveLength(1);
		},
	);

	it.each([
		[
			"a node from before the word",
			"the node here is older than --give, so nothing was started: `mycelium sprout -- WORDS`, with no --quest and no --give, starts a lane that makes a hypha of its own",
		],
		[
			"a node that can't give the ramus, as one that sent that machine its most on its own word",
			`skiff can't give tern hypha ${RAMUS} to write, so nothing was started: a sprout that names no hypha starts a session that makes a hypha of its own`,
		],
		[
			"a node's own socket",
			"skiff gives no hypha on a sprout at its own socket, so nothing was started: ask again without `give`, and its session is told the hypha all the same",
		],
		[
			"a ramus a session already extends",
			`skiff starts no second session on hypha ${RAMUS}, which 42P0R4 extends, so nothing was started: germinate a ramus of it`,
		],
	])("is said by %s, in the clause that says so", async (_name, why) => {
		const { run } = refusing(why);

		const answer = await sprout(NAMING, "/", run);

		expect(answer).toMatchObject({ ok: false, nothingStarted: true });
		expect(beganNothing(answer), "the clause says nothing began").toBe(true);
	});

	it("is not said of a refusal without that clause, since a node may refuse after a session began", async () => {
		const { run } = refusing("tern has no seat free for another lane");

		const answer = await sprout(NAMING, "/", run);

		expect(answer).toMatchObject({ ok: false, nothingStarted: true });
		expect(beganNothing(answer), "a session may have begun").toBe(false);
	});

	it("is not said of a start sent on that went unanswered, which may have begun", async () => {
		const { run } = refusing(
			`tern took the start of hypha ${RAMUS}, so nothing was started: the link dropped before it answered`,
		);

		const answer = await sprout(NAMING, "/", run);

		expect(answer).toMatchObject({ ok: false, mayLand: true });
		expect(beganNothing(answer), "the start may yet land").toBe(false);
	});

	it("is not said of an ask nothing answered in time", async () => {
		const { run } = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});

		expect(
			beganNothing(await sprout(NAMING, "/", run)),
			"an ask unanswered may have begun a lane",
		).toBe(false);
	});

	it("is not said of a lane that began", async () => {
		const { run } = answering({
			code: 0,
			stdout: JSON.stringify({
				Ok: { Sprouted: { held: "221afaaf", machine: "tern" } },
			}),
			stderr: "",
		});

		expect(
			beganNothing(await sprout(NAMING, "/", run)),
			"a lane that began is no refusal",
		).toBe(false);
	});
});
