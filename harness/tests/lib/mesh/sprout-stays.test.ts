/**
 * A sprout that says why its session stays on the machine it starts
 * on: the word goes first of mycelium's flags, is never left out to
 * get a start, and a why that is no sentence asks nothing.
 *
 * On 18 December 2026 two sessions started on a laptop for work only
 * the laptop serves were carried off it. A start asked without the
 * word is carried as any other, so one that can't say it begins
 * nothing.
 */

import { describe, expect, it } from "vitest";
import { sprout } from "../../../lib/mesh/sprout.ts";
import {
	BEFORE_STAYS,
	sayingStays,
	staysRefused,
} from "../../../lib/mesh/sprout-stays.ts";
import { answering, inTurn, STARTED } from "./support/sprout.ts";

const WHY = "it asks root of the cloud machines by a key kept here";

describe("a sprout that says why its session stays", () => {
	it("says so first of its flags, on one line", async () => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const stays = sayingStays(run, ` ${WHY}\n`);

		await sprout({ words: "tea", once: "sprout-1" }, "/work", stays.run);

		expect(asked[0]?.args.slice(0, 5)).toEqual([
			"sprout",
			"-o",
			"json",
			`--stays=${WHY}`,
			"--once=sprout-1",
		]);
		expect(stays.unknown(), "the word was taken").toBe(false);
	});

	it("says it on every ask of the start, a second one included", async () => {
		const { run, asked } = inTurn([
			{ code: 1, stdout: "", stderr: "mycelium: no node answered\n" },
			{ code: 0, stdout: STARTED, stderr: "" },
		]);
		const stays = sayingStays(run, WHY);

		await sprout({ words: "tea" }, "/work", stays.run);
		await sprout({ words: "tea" }, "/work", stays.run);

		expect(asked.map((one) => one.args[3])).toEqual([
			`--stays=${WHY}`,
			`--stays=${WHY}`,
		]);
	});

	it("says nothing where the call gives no word", async () => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const stays = sayingStays(run, undefined);

		await sprout({ words: "tea" }, "/work", stays.run);

		expect(stays.run, "the runner as it was").toBe(run);
		expect(asked[0]?.args.join(" ")).not.toContain("--stays");
	});

	it("leaves every other program's arguments as they are", async () => {
		const { run, asked } = answering({ code: 0, stdout: "", stderr: "" });
		const stays = sayingStays(run, WHY);

		await stays.run("mycelium", ["sessions", "-o", "json"], {
			cwd: "/work",
			timeoutMs: 1000,
		});

		expect(asked[0]?.args).toEqual(["sessions", "-o", "json"]);
	});

	it.each([
		["clap's own refusal", 2, "error: unexpected argument '--stays' found\n"],
		[
			"mycelium's drawing of it",
			64,
			"mycelium: unexpected argument '--stays' found\n",
		],
	])(
		"knows this machine's mycelium took no such word, by %s",
		async (_how, code, stderr) => {
			const { run } = answering({ code, stdout: "", stderr });
			const stays = sayingStays(run, WHY);

			await sprout({ words: "tea" }, "/work", stays.run);

			expect(stays.unknown(), "it knows the word was turned away").toBe(true);
		},
	);

	it("reads another flag's refusal as no word about this one", async () => {
		const { run } = answering({
			code: 2,
			stdout: "",
			stderr: "error: unexpected argument '--behind' found\n",
		});
		const stays = sayingStays(run, WHY);

		await sprout({ words: "tea" }, "/work", stays.run);

		expect(stays.unknown(), "this word was not what it refused").toBe(false);
	});

	it("says a mycelium from before the word started nothing, and how to ask again", () => {
		expect(BEFORE_STAYS).toMatch(
			/^this machine's mycelium is from before a sprout could say why its session stays \(--stays\), so nothing was started/u,
		);
		expect(BEFORE_STAYS.length).toBeLessThan(400);
	});
});

describe("a why that asks nothing", () => {
	it.each([
		["a sentence", WHY],
		["none given", undefined],
	])("is not %s", (_, said) => {
		expect(staysRefused(said)).toBeUndefined();
	});

	it.each([
		["empty", "  \n ", "this one is empty"],
		["without a letter", "--- 12", "this one is without a letter in it"],
		["too long", "b".repeat(241), "this one is 241 characters long"],
	])("is one that is %s, saying what it is", (_, said, what) => {
		const refusal = staysRefused(said);

		expect(refusal).toContain(what);
		expect(refusal).toMatch(
			/^a sprout's `stays` is one line of 1 to 240 characters saying why its session stays where it starts/u,
		);
		expect(refusal).toMatch(/say why in a sentence, or leave the word out$/u);
	});
});
