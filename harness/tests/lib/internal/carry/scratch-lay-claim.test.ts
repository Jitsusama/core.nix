/**
 * The claim one laying of a session's scratch holds against another:
 * a pi's turn and the machine's node each ask `pi-carry lays` when
 * the last part lands, and the second must wait for the first to end
 * rather than lay over it.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import {
	claimOf,
	layingClaimed,
} from "../../../../lib/internal/carry/scratch-lay-claim.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-claims";
/** Long enough ago that nothing still freshens a claim of then. */
const LONG_AGO = new Date(Date.now() - 600_000);

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch with its arrivals' folder, and where its claim lies. */
function scratchHere(): string {
	const scratch = folder(made, "scratch");
	mkdirSync(join(scratch, "arrivals"));
	return claimOf(scratch, SESSION);
}

describe("a laying's claim on a session's scratch", () => {
	it("lies among the scratch's arrivals, named for the session", () => {
		expect(claimOf("/held/QEST-1", SESSION)).toBe(
			`/held/QEST-1/arrivals/${SESSION}.laying`,
		);
	});

	it("is taken where nobody holds it and gone once given back", async () => {
		const claim = scratchHere();

		const back = await layingClaimed(claim);
		const held = existsSync(claim);
		back();

		expect(held, "while it is held").toBe(true);
		expect(existsSync(claim), "once given back").toBe(false);
	});

	it("is waited for while another holds it, and taken once that one gives it back", async () => {
		const claim = scratchHere();
		const first = await layingClaimed(claim);
		let took = false;

		const second = layingClaimed(claim, { pauseMs: 5 }).then((back) => {
			took = true;
			return back;
		});
		await later(120);
		const before = took;
		first();
		const back = await second;

		expect(before, "taken while the first held it").toBe(false);
		expect(existsSync(claim), "held by the second").toBe(true);
		back();
		expect(existsSync(claim), "once the second gave it back").toBe(false);
	});

	it("is kept fresh while it is held, however long ago it was taken", async () => {
		const claim = scratchHere();
		const back = await layingClaimed(claim, { everyMs: 10 });
		utimesSync(claim, LONG_AGO, LONG_AGO);

		await later(150);
		const age = Date.now() - statSync(claim).mtimeMs;
		back();

		expect(age, "milliseconds since it was freshened").toBeLessThan(5_000);
	});

	it("is taken over where nothing has freshened it, as one a killed laying left", async () => {
		const claim = scratchHere();
		writeFileSync(claim, "left-by-another");
		utimesSync(claim, LONG_AGO, LONG_AGO);

		const back = await layingClaimed(claim, { pauseMs: 5 });

		expect(readFileSync(claim, "utf8")).not.toBe("left-by-another");
		back();
		expect(existsSync(claim), "once given back").toBe(false);
	});

	it("leaves a claim another took over where it stands, given back late", async () => {
		const claim = scratchHere();
		const back = await layingClaimed(claim);
		writeFileSync(claim, "taken-over");

		back();

		expect(readFileSync(claim, "utf8")).toBe("taken-over");
	});

	it("holds nothing up where it can't be written: the laying goes on unclaimed", async () => {
		const claim = claimOf(join(folder(made, "none"), "absent"), SESSION);

		const back = await layingClaimed(claim);

		expect(existsSync(claim), "a claim written").toBe(false);
		expect(() => back()).not.toThrow();
	});
});
