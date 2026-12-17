/**
 * A session's carry given a roll of its log: the rolled log and its
 * parent placed in the handover, the done file naming both, and what
 * an earlier carry of the session left there in another form taken
 * out.
 */

import { mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import {
	PARENT,
	parentNamedIn,
	ROLLED_PAST,
} from "../../../../lib/internal/carry/log-rolled.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { HEADER, keeping, line, linesIn } from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261217-ROLLED";
const NAME = "2026-12-10_s-1.jsonl";

/** A carry of the session `s-1`, whose log is past the size one is rolled past, into an empty handover. */
function carrying() {
	const home = folder(made, "home");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	mkdirSync(into, { recursive: true });
	const file = join(folder(made, "sessions"), NAME);
	const whole = [
		HEADER,
		line("a", null, "x".repeat(ROLLED_PAST)),
		line("b", "a"),
	];
	writeFileSync(file, `${whole.join("\n")}\n`);
	return {
		whole,
		carry: {
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-1", cwd: home, file },
			trees: [],
		},
	};
}

describe("a session's carry given a roll of its log", () => {
	it("places the rolled log and its parent, and names the parent in its done file with its bytes", async () => {
		const { whole, carry } = carrying();

		const { file, handover } = await carryAway({
			...carry,
			rolls: keeping("b"),
		});

		const parent = `${NAME}${PARENT}.gz`;
		expect(readdirSync(carry.into).sort()).toEqual(
			[`${NAME}.gz`, parent, basename(file)].sort(),
		);
		expect(handover.sessionFile).toBe(`${NAME}.gz`);
		const bytes = statSync(join(carry.into, parent)).size;
		expect(parentNamedIn(handover)).toEqual(
			expect.objectContaining({ file: parent, bytes }),
		);
		expect(handover.sizes, "each is sized for the machine it goes to").toEqual({
			[`${NAME}.gz`]: statSync(join(carry.into, `${NAME}.gz`)).size,
			[parent]: bytes,
		});
		expect(readHandover(file)?.sessionParent).toEqual(handover.sessionParent);
		expect(linesIn(join(carry.into, parent))).toEqual(whole);
		expect(linesIn(join(carry.into, `${NAME}.gz`))).toHaveLength(3);
	});

	it("names no parent for a log it is given no roll of", async () => {
		const { carry } = carrying();

		const { file, handover } = await carryAway(carry);

		expect(readdirSync(carry.into).sort()).toEqual(
			[NAME, basename(file)].sort(),
		);
		expect("sessionParent" in handover, "the key's absence says so").toBe(
			false,
		);
	});

	it("takes out the whole log an earlier carry left once it goes rolled, and the parent once it goes whole again", async () => {
		const { carry } = carrying();
		await carryAway(carry);

		const rolled = await carryAway({ ...carry, rolls: keeping("b") });

		expect(readdirSync(carry.into).sort()).toEqual(
			[`${NAME}.gz`, `${NAME}${PARENT}.gz`, basename(rolled.file)].sort(),
		);

		const again = await carryAway(carry);

		expect(readdirSync(carry.into).sort()).toEqual(
			[NAME, basename(again.file)].sort(),
		);
	});
});
