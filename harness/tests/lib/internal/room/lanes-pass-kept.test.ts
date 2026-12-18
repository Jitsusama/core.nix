/**
 * What outlasts a folder set aside, at the sweep's pass: the keeps
 * and the rows of who asked a folder back are judged once a pass,
 * after its folders, said in its line, and never by a pass that
 * stands down or whose list couldn't be written.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type KeptPassed,
	type LanesPassAsk,
	lanesLine,
	lanesPass,
} from "../../../../lib/internal/room/lanes-pass.ts";
import { removeAll } from "../carry/support/machines.ts";
import { pass, type Room, roomIn } from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A pass over a room whose keeps a stand-in judges, answering `passed`, and how often it was asked. */
function passKeeping(
	at: Room,
	passed: KeptPassed | Error,
	over: Partial<LanesPassAsk> = {},
) {
	const asked: LanesPassAsk["standsDown"][] = [];
	const { ask } = pass(at, {
		asides: {
			place: join(at.trees, ".pi-work", ".lanes-aside"),
			goes: async () => ({ went: false, came: "kept aside: never asked" }),
			kept: async (standsDown) => {
				asked.push(standsDown);
				if (passed instanceof Error) throw passed;
				return passed;
			},
		},
		...over,
	});
	return { ask, asked };
}

const KEPT = "/room/trees/.pi-work/.lanes-kept";
const NONE: KeptPassed = {
	place: KEPT,
	keeps: { stand: 2, named: [], waiting: 1, gone: [], stayed: [] },
	rows: { dropped: ["/room/trees/abc123-1205082752-3b885b54"] },
};

describe("the keeps and the rows of who asked a folder back, at the sweep's pass", () => {
	it("are judged once, given how the pass is asked whether it stands down, and said in its line after the folders set aside", async () => {
		const at = roomIn(made);
		const { ask, asked } = passKeeping(at, NONE);

		const passed = await lanesPass(ask);

		expect(asked).toEqual([ask.standsDown]);
		expect(passed.keeps).toEqual(NONE);
		expect(lanesLine(passed)).toContain(
			`gone now after their quiet days, holding 0 bytes), 2 keeps of their git work stood in ${KEPT} (0 past the 30 days they are kept for named now, which a pass a day or more after this one takes; 1 named before, not yet through a day of this machine's running; 0 taken now, holding 0 bytes; 0 past them that stay); 1 rows dropped of who asked back a folder that lies nowhere now: /room/trees/abc123-1205082752-3b885b54, 1 of living sessions`,
		);
	});

	it("are not judged by a pass that stands down", async () => {
		const at = roomIn(made);
		const { ask, asked } = passKeeping(at, NONE, {
			standsDown: async () => "the person is on a call",
		});

		const passed = await lanesPass(ask);

		expect(asked).toEqual([]);
		expect(passed.keeps).toBeUndefined();
		expect(lanesLine(passed)).not.toContain("keeps of their git work");
	});

	it("are not judged where the pass's list couldn't be written", async () => {
		const at = roomIn(made);
		const { ask, asked } = passKeeping(at, NONE);
		mkdirSync(ask.listAt, { recursive: true });

		const passed = await lanesPass(ask);

		expect(passed.unwritten).toContain("its list couldn't be written");
		expect(asked).toEqual([]);
	});

	it("fail no pass where they can't be judged: its line says why", async () => {
		const at = roomIn(made);
		const { ask } = passKeeping(at, new Error("EIO: the disk gave up"));

		const passed = await lanesPass(ask);

		expect(passed.listed).toBe(4);
		expect(lanesLine(passed)).toContain(
			"the keeps of their git work couldn't be judged (EIO: the disk gave up), 1 of living sessions",
		);
	});

	it("are said by no line of a pass that was given none to judge", async () => {
		const at = roomIn(made);

		const passed = await lanesPass(pass(at).ask);

		expect(passed.keeps).toBeUndefined();
		expect(lanesLine(passed)).not.toContain("keeps of their git work");
	});
});
