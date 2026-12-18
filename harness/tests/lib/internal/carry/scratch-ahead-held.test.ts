/**
 * The hold one process keeps on a session's passes ahead
 * (lib/internal/carry/scratch-ahead-held.ts): one at a time, kept
 * fresh for as long as it is held, taken over once nothing freshens
 * it, and let go only by whoever still holds it.
 */

import { lstatSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import {
	HELD_FOR_MS,
	heldAlone,
} from "../../../../lib/internal/carry/scratch-ahead-held.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A record nothing holds yet, and the file a hold on it is. */
function record() {
	const kept = join(folder(made, "state"), "kept.json");
	return { kept, hold: `${kept}.held` };
}

/** This clock, `ms` on. */
const onBy = (ms: number) => Date.now() + ms;

/** Dates the file at `file` a while before anything here would keep it fresh. */
function aged(file: string): void {
	const long = (Date.now() - 10 * HELD_FOR_MS) / 1000;
	utimesSync(file, long, long);
}

describe("a hold on a session's passes", () => {
	it("is one process's at a time, until it lets go", () => {
		const { kept } = record();

		const first = heldAlone(kept);

		expect(first).toBeTypeOf("function");
		expect(heldAlone(kept), "a second").toBeUndefined();
		expect(heldAlone(kept, onBy(HELD_FOR_MS - 5_000)), "soon").toBeUndefined();
		first?.();
		const next = heldAlone(kept);
		expect(next, "once let go").toBeTypeOf("function");
		next?.();
	});

	it("is kept fresh for as long as it is held", async () => {
		const { kept, hold } = record();
		const letGo = heldAlone(kept, Date.now(), 10);
		aged(hold);

		await later(200);

		expect(Date.now() - lstatSync(hold).mtimeMs).toBeLessThan(5_000);
		letGo?.();
	});

	it("is taken over once nothing freshened it, and its first holder's letting go leaves the taker's", () => {
		const { kept } = record();
		const first = heldAlone(kept);

		const taker = heldAlone(kept, onBy(2 * HELD_FOR_MS));
		first?.();

		expect(taker, "taken over").toBeTypeOf("function");
		expect(heldAlone(kept), "the taker still holds").toBeUndefined();
		taker?.();
		const next = heldAlone(kept);
		expect(next, "once the taker lets go").toBeTypeOf("function");
		next?.();
	});

	it("isn't taken over by two that find it stale together", () => {
		const { kept, hold } = record();
		writeFileSync(hold, "a process that died");
		aged(hold);
		writeFileSync(`${hold}.taking`, "another taking it over now");

		expect(heldAlone(kept), "while another takes it over").toBeUndefined();
	});

	it("is taken over on the ask after one that found a taking-over left by a process that died", () => {
		const { kept, hold } = record();
		writeFileSync(hold, "a process that died");
		aged(hold);
		writeFileSync(`${hold}.taking`, "a taker that died too");
		aged(`${hold}.taking`);

		const first = heldAlone(kept);
		const second = heldAlone(kept);

		expect(first, "the ask that found it").toBeUndefined();
		expect(second, "the next").toBeTypeOf("function");
		second?.();
	});
});
