/**
 * The taints a sprout says its work tolerates: each key goes to
 * mycelium as a flag of its own, a key that is not one plain word
 * begins nothing, and a start that says a key is never asked without
 * it.
 *
 * A machine that takes only work tolerating a key refuses a start
 * that names it in words ending `ask again with --tolerate KEY`. One
 * machine counted five such refusals in four sessions in a day, and a sprout asked from pi could say no key.
 */

import { describe, expect, it } from "vitest";
import { type Ran, sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import {
	keysAskedFor,
	keysRefused,
} from "../../../lib/mesh/sprout-tolerates.ts";
import { answering, STARTED } from "./support/sprout.ts";

/** A start on skiff, a machine that declares two taints. */
const ON_SKIFF = { words: "tea", on: "skiff" };

/** What the command says of a node from before a sprout said what it tolerates. */
const OLDER =
	"the node here is older than a sprout's --tolerate, so nothing was started: without the word it would weigh each machine as for work that tolerates nothing. What mends it is a build of mycelium here that reads the word, this command's build or a later, which is for whoever keeps this machine to bring about. Until then no call asked of the node here sprouts a lane that tolerates a taint: a session that meets this tells its orchestrator, as a finding";

/** A node's refusal `why`, as mycelium writes one it was answered. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

describe("the keys a sprout says its work tolerates", () => {
	it("go each as a flag of its own, joined to its key, in the order said", () => {
		expect(
			sproutArguments({ ...ON_SKIFF, tolerates: ["stepping", "on-loan"] }),
		).toEqual([
			"sprout",
			"-o",
			"json",
			"--on=skiff",
			"--tolerate=stepping",
			"--tolerate=on-loan",
			"--",
			"tea",
		]);
	});

	it.each([
		["none", {}],
		["an empty list", { tolerates: [] }],
	])("leave the command as it was where the sprout says %s", (_how, keys) => {
		expect(sproutArguments({ ...ON_SKIFF, ...keys })).toEqual([
			"sprout",
			"-o",
			"json",
			"--on=skiff",
			"--",
			"tea",
		]);
	});

	it("go as said, whatever they name: the node judges a key, and no list here holds one", () => {
		expect(
			sproutArguments({ ...ON_SKIFF, tolerates: ["a-key-of-tomorrow-9"] }),
		).toContain("--tolerate=a-key-of-tomorrow-9");
	});
});

describe("a key that is not one plain word", () => {
	it.each([
		["two words", "stepping on-loan"],
		["a flag", "--on=kestrel"],
		["a key that opens with a hyphen", "-stepping"],
		["a key and a value", "stepping=yes"],
		["nothing", ""],
		["a word with a space before it", " stepping"],
		["a word past letters, digits and hyphens", "step_ping"],
	])("begins nothing, mycelium never run: %s", async (_how, key) => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });

		const answer = await sprout(
			{ ...ON_SKIFF, tolerates: ["stepping", key] },
			"/work",
			run,
		);

		expect(answer).toMatchObject({
			ok: false,
			nothingAsked: true,
			reason: expect.stringMatching(
				/^key 2 of tolerates is not one plain word, of letters, digits and hyphens alone and opening with a letter or a digit, so nothing was asked\. /u,
			),
		});
		expect(asked).toEqual([]);
	});

	it("is refused in words that end on the ask that works", () => {
		expect(keysRefused(["-x"])).toMatch(
			/Ask again with each key as the refusal that named it wrote it, or with tolerates left out, which tolerates nothing\.$/u,
		);
	});

	it.each([
		["one plain word", ["stepping"]],
		["words with hyphens and digits", ["on-loan", "lacks-feed", "9lives"]],
		["none", undefined],
	])("is not %s", (_how, keys) => {
		expect(keysRefused(keys)).toBeUndefined();
	});
});

describe("a sprout that says a key, asked of a node from before the word", () => {
	it("says the command's words whole, and is asked no other way", async () => {
		const { run, asked } = answering(refusing(OLDER));

		const answer = await sprout(
			{ ...ON_SKIFF, tolerates: ["stepping"], once: "sprout-1" },
			"/work",
			run,
		);

		expect(answer).toEqual({
			ok: false,
			reason: OLDER,
			toleratesUnread: true,
		});
		expect(asked).toHaveLength(1);
	});

	it("keeps those words whole though they grow past what a refusal is quoted in", async () => {
		const longer = `${OLDER}; ${"and so on ".repeat(60)}to its end`;

		const answer = await sprout(
			{ ...ON_SKIFF, tolerates: ["stepping"] },
			"/work",
			answering(refusing(longer)).run,
		);

		expect(answer).toMatchObject({ reason: longer, toleratesUnread: true });
	});

	it("reads the same words as the node's own where the sprout said no key", async () => {
		const answer = await sprout(
			{ ...ON_SKIFF, once: "sprout-1" },
			"/work",
			answering(refusing(OLDER)).run,
		);

		expect(answer).toMatchObject({ ok: false, nothingStarted: true });
		expect(answer).not.toHaveProperty("toleratesUnread");
	});

	it("reads them as the node's own where they only close what another machine said", async () => {
		const answer = await sprout(
			{ ...ON_SKIFF, tolerates: ["stepping"] },
			"/work",
			answering(refusing(`skiff said: ${OLDER}`)).run,
		);

		expect(answer).not.toHaveProperty("toleratesUnread");
	});
});

describe("a sprout that says a key, on a machine whose mycelium is from before the flag", () => {
	it.each([
		[
			"clap's own refusal",
			2,
			"error: unexpected argument '--tolerate' found\n",
		],
		[
			"mycelium's drawing of it",
			64,
			"mycelium: unexpected argument '--tolerate' found\n",
		],
	])(
		"begins nothing, by %s, and is never asked without its keys",
		async (_how, code, stderr) => {
			const { run, asked } = answering({ code, stdout: "", stderr });

			const answer = await sprout(
				{ ...ON_SKIFF, tolerates: ["stepping"], once: "sprout-1" },
				"/work",
				run,
			);

			expect(answer).toEqual({
				ok: false,
				nothingAsked: true,
				reason:
					"this machine's mycelium is from before a sprout said what its work tolerates (--tolerate), so nothing was asked and nothing began: a start that says a key is never asked without it, since it would be weighed as work that tolerates nothing. Ask again naming no machine and no key, which lets the node choose a machine that takes the work as it is",
			});
			expect(asked).toHaveLength(1);
		},
	);
});

describe("the keys a refusal ends by saying to ask again with", () => {
	it("are read in the order it names them", () => {
		expect(
			keysAskedFor(
				"nowhere: skiff takes only work that tolerates stepping, since not yet keyed and at main, and on-loan, since lent for a day: ask again with --tolerate stepping --tolerate on-loan",
			),
		).toEqual(["stepping", "on-loan"]);
	});

	it("are read where another machine's node relays the refusal", () => {
		expect(
			keysAskedFor(
				"skiff doesn't take it now: skiff takes only work that tolerates stepping, since not yet keyed and at main: ask again with --tolerate stepping",
			),
		).toEqual(["stepping"]);
	});

	it.each([
		[
			"a refusal no flag asks past",
			"nowhere: kestrel is out of reach; no flag asks past that, and work that names no machine goes wherever one takes it",
		],
		[
			"words that go on after the flags",
			"nowhere: skiff takes only work that tolerates stepping: ask again with --tolerate stepping; then --on kestrel",
		],
		[
			"a flag whose key is no plain word",
			"nowhere: skiff minds a key: ask again with --tolerate --on=kestrel",
		],
		[
			"a flag beside one that names no key",
			"nowhere: skiff minds a key: ask again with --tolerate stepping --on kestrel",
		],
	])("are none of %s", (_how, refusal) => {
		expect(keysAskedFor(refusal)).toEqual([]);
	});
});
