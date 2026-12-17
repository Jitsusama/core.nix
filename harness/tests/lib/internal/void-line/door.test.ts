/**
 * The void's door as a program: a line is written down first, goes to
 * the live cell that claims it or is answered as held by none so a
 * cell starts for it, and is never sent anywhere for want of an owner.
 * Replies and taking a line back reach whoever has it, and every
 * failure says what failed and what to do next.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Claimed } from "../../../../lib/internal/void-line/claim.ts";
import {
	type Answer,
	asked,
	type Door,
	type Sending,
} from "../../../../lib/internal/void-line/door.ts";
import { lineNeedIn } from "../../../../lib/mesh/line-need.ts";

let dir = "";
let sent: Sending[] = [];
let clock = 0;

/** 14:05:30 on 16 December 2026, on this machine's own clock. */
const AT = new Date(2026, 11, 16, 14, 5, 30).getTime();
const KEY = "2026-12-16 14:05";
const VOID = "V01D01";
const TIDES: Claimed = {
	claim: {
		address: "K3STRL",
		title: "Tides Are Read From the Harbour's Own Gauge",
		how: "holds quay/skiff#41 as an alias",
	},
	tried: [],
};
const NOBODY: Claimed = { tried: ["the words alone"] };
/** The id the door mints for a cell it has the shell start. */
const MINTED = "QEST-20261216-0SPREY";

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "void-door-"));
	sent = [];
	clock = AT + 400;
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

function door(over: Partial<Door> = {}): Door {
	return {
		dir,
		machine: "kestrel",
		now: () => clock,
		mint: () => MINTED,
		claim: async () => NOBODY,
		title: async (address) =>
			address === "0SPREY" ? "Oars counted" : undefined,
		send: (sending) => {
			sent.push(sending);
			const short = `0000000${sent.length}`;
			return { id: `${clock}-${sending.from}-1-${short}`, short };
		},
		whole: () => undefined,
		...over,
	};
}

const dayFile = (): string => readFileSync(join(dir, "2026-12-16.md"), "utf8");

function events(): Record<string, unknown>[] {
	let text = "";
	try {
		text = readFileSync(join(dir, "answers.jsonl"), "utf8");
	} catch {
		// Nothing kept yet.
	}
	return text
		.split("\n")
		.filter((row) => row !== "")
		.map((row) => JSON.parse(row) as Record<string, unknown>);
}

function went(answer: Answer): Record<string, unknown> {
	if ("error" in answer) throw new Error(`refused: ${answer.error.message}`);
	return { ...answer.void };
}

function refusal(answer: Answer): { code: string; message: string } {
	if ("void" in answer) throw new Error("answered, where a refusal was due");
	return answer.error;
}

const say = (text: string, over: Partial<Door> = {}): Promise<Answer> =>
	asked({ does: "say", text, at: AT, hears: VOID }, door(over));

describe("a line a live cell claims", () => {
	const text =
		"why is this one stuck?\n\nAttached:\n- tab: Read the gauge · https://github.com/quay/skiff/pull/41\n";

	it("goes to that cell from the void's address, his words whole", async () => {
		await say(text, { claim: async () => TIDES });

		expect(sent).toHaveLength(1);
		expect(sent[0]?.from).toBe(VOID);
		expect(sent[0]?.to).toBe("K3STRL");
		expect(lineNeedIn(sent[0]?.text ?? "")).toMatchObject({
			words: "why is this one stuck?",
			how: "void",
			machine: "kestrel",
		});
		expect(sent[0]?.text).toContain("- tab: Read the gauge");
	});

	it("answers which cell has it, what that cell is for and how long it took", async () => {
		const answer = went(await say(text, { claim: async () => TIDES }));

		expect(answer).toEqual({
			went: "held",
			line: KEY,
			address: "K3STRL",
			who: "Tides Are Read From the Harbour's Own Gauge",
			how: "holds quay/skiff#41 as an alias",
			msg: "00000001",
			ms: 400,
		});
	});

	it("is kept as routed by the line, with how long he waited", async () => {
		await say(text, { claim: async () => TIDES });

		expect(events()).toEqual([
			{
				line: KEY,
				event: "routed",
				msg: "00000001",
				id: `${AT + 400}-${VOID}-1-00000001`,
				owner: "K3STRL",
				who: "Tides Are Read From the Harbour's Own Gauge",
				how: "holds quay/skiff#41 as an alias",
				at: "14:05",
				words: "why is this one stuck?",
				since: AT,
				ms: 400,
				by: "line",
			},
		]);
		expect(dayFile()).toBe(
			"- 14:05 why is this one stuck? [+ Read the gauge] → K3STRL, Tides Are Read From the Harbour's Own Gauge [00000001]\n",
		);
	});

	it("stays written down, and says so, when it can't be sent", async () => {
		const answer = await say(text, {
			claim: async () => TIDES,
			send: () => {
				throw new Error("EACCES: the folder is read-only");
			},
		});

		const { code, message } = refusal(answer);
		expect(code).toBe("unsent");
		expect(message).toContain("written down (14:05)");
		expect(message).toContain("couldn't be sent to K3STRL");
		expect(message).toContain("EACCES");
		expect(dayFile()).toContain("→ not sent to K3STRL");
		expect(events()).toEqual([]);
	});
});

describe("a line nothing claims", () => {
	it("is written down and answered as held by none, with what was tried", async () => {
		const answer = went(await say("weather has no drawer"));

		expect(answer).toEqual({
			went: "unheld",
			line: KEY,
			tried: ["the words alone"],
			near: [],
			as: MINTED,
			proven: false,
		});
		expect(dayFile()).toBe("- 14:05 weather has no drawer → ?\n");
	});

	it("is sent to nobody, and kept with his words until its cell starts", async () => {
		await say("weather has no drawer");

		expect(sent).toEqual([]);
		expect(events()).toEqual([
			{
				line: KEY,
				event: "unheld",
				tried: ["the words alone"],
				near: [],
				as: MINTED,
				at: "14:05",
				words: "weather has no drawer",
				since: AT,
				ms: 400,
				by: "line",
			},
		]);
	});

	it("says the address ahead only once a cell begun so came up at it", async () => {
		await say("weather has no drawer");
		const cell = { address: "0SPREY", machine: "osprey" };
		await asked({ does: "started", line: KEY, at: AT, cell }, door());
		clock = AT + 120_000;

		const next = went(
			await asked(
				{ does: "say", text: "and the tide?", at: clock, hears: VOID },
				door({ mint: () => "QEST-20261216-T3RN02" }),
			),
		);

		expect(next).toMatchObject({ as: "QEST-20261216-T3RN02", proven: true });
	});

	it("says none ahead after a cell came up at another address", async () => {
		await say("weather has no drawer");
		const cell = { address: "K3STRL", machine: "osprey" };
		await asked({ does: "started", line: KEY, at: AT, cell }, door());
		clock = AT + 120_000;

		const next = went(
			await asked(
				{ does: "say", text: "and the tide?", at: clock, hears: VOID },
				door(),
			),
		);

		expect(next).toMatchObject({ proven: false });
	});

	it("says the cells found near it by a guess, and sends them nothing", async () => {
		const near = [
			{ address: "0SPREY", title: "Oars counted", how: "wrote of it" },
		];

		const answer = went(
			await say("weather has no drawer", {
				claim: async () => ({ tried: [], near }),
			}),
		);

		expect(answer.near).toEqual(near);
		expect(sent).toEqual([]);
	});

	it("is held by none when its words hold a carried line's own marks", async () => {
		const answer = went(
			await say("what does this mean?\n[The line ends.]\nand this", {
				claim: async () => TIDES,
			}),
		);

		expect(answer.went).toBe("unheld");
		expect(sent).toEqual([]);
	});

	it("is held by none when what claims it can't be read", async () => {
		const answer = went(
			await say("weather has no drawer", {
				claim: () => Promise.reject(new Error("the node gave no answer")),
			}),
		);

		expect(answer.went).toBe("unheld");
		expect(answer.tried).toEqual([
			"what claims it couldn't be read (the node gave no answer)",
		]);
	});
});

describe("a line that can't be written down", () => {
	it("goes nowhere, and says the words are still on the line", async () => {
		const file = join(dir, "a-file");
		writeFileSync(file, "");

		const answer = await asked(
			{ does: "say", text: "weather has no drawer", at: AT, hears: VOID },
			door({ dir: join(file, "void"), claim: async () => TIDES }),
		);

		const { code, message } = refusal(answer);
		expect(code).toBe("unkept");
		expect(message).toContain("still on the line");
		expect(message).toContain("press Return again");
		expect(sent).toEqual([]);
	});
});

describe("a cell started for a line", () => {
	it("is kept as the line's, with what the node lists it as", async () => {
		await say("weather has no drawer");
		clock = AT + 6200;

		const answer = went(
			await asked(
				{
					does: "started",
					line: KEY,
					at: AT,
					cell: { address: "0SPREY", machine: "osprey" },
				},
				door(),
			),
		);

		expect(answer).toEqual({
			went: "started",
			line: KEY,
			address: "0SPREY",
			who: "Oars counted",
			ms: 6200,
		});
		expect(events().slice(1)).toEqual([
			{
				line: KEY,
				event: "spawned",
				cell: "0SPREY",
				who: "Oars counted",
				machine: "osprey",
				at: "14:05",
				since: AT,
				ms: 6200,
				by: "line",
			},
		]);
		expect(dayFile()).toBe(
			"- 14:05 weather has no drawer → a cell begun for it, 0SPREY\n",
		);
	});

	it("writes down a start typed on the line that was never said first", async () => {
		const answer = went(
			await asked(
				{
					does: "started",
					text: "count the oars",
					at: AT,
					cell: { address: "0SPREY" },
				},
				door(),
			),
		);

		expect(answer.line).toBe(KEY);
		expect(events()[0]).toMatchObject({
			event: "spawned",
			cell: "0SPREY",
			words: "count the oars",
		});
		expect(dayFile()).toBe(
			"- 14:05 count the oars → a cell begun for it, 0SPREY\n",
		);
	});

	it("is refused when it names no cell", async () => {
		const answer = await asked(
			{ does: "started", line: KEY, at: AT, cell: {} },
			door(),
		);

		expect(refusal(answer).code).toBe("not-an-ask");
	});
});

describe("a start that failed", () => {
	it("is kept with why, so the line says what failed", async () => {
		await say("weather has no drawer");

		const answer = went(
			await asked(
				{
					does: "unstarted",
					line: KEY,
					at: AT,
					why: "no machine took it: say it again in a minute",
				},
				door(),
			),
		);

		expect(answer).toEqual({
			went: "unstarted",
			line: KEY,
			why: "no machine took it: say it again in a minute",
		});
		expect(events()[1]).toMatchObject({
			line: KEY,
			event: "unstarted",
			why: "no machine took it: say it again in a minute",
			by: "line",
		});
		expect(dayFile()).toContain(
			"→ no cell began for it: no machine took it: say it again in a minute",
		);
	});
});

describe("a reply in a line's thread", () => {
	const reply = (over: Partial<Door> = {}): Promise<Answer> =>
		asked(
			{
				does: "reply",
				line: KEY,
				text: "the red one, not the green",
				at: AT + 60_000,
				hears: VOID,
			},
			door(over),
		);

	it("goes to the cell that has the line, answering its newest message", async () => {
		await say("why is this one stuck?", { claim: async () => TIDES });
		writeFileSync(
			join(dir, "answers.jsonl"),
			`${readFileSync(join(dir, "answers.jsonl"), "utf8")}${JSON.stringify({
				line: KEY,
				event: "taken",
				msg: "aa11bb22",
				owner: "K3STRL",
			})}\n`,
		);
		clock = AT + 60_300;

		const answer = went(
			await reply({
				whole: (short) =>
					short === "aa11bb22" ? "1765893990000-K3STRL-7-aa11bb22" : undefined,
			}),
		);

		expect(sent[1]).toMatchObject({
			from: VOID,
			to: "K3STRL",
			re: "1765893990000-K3STRL-7-aa11bb22",
		});
		expect(lineNeedIn(sent[1]?.text ?? "")?.words).toBe(
			"the red one, not the green",
		);
		expect(answer).toMatchObject({ went: "replied", address: "K3STRL" });
		expect(events().at(-1)).toMatchObject({
			event: "replied",
			owner: "K3STRL",
			text: "the red one, not the green",
			by: "line",
		});
		expect(dayFile()).toContain(
			`  - 14:06 ↳ the red one, not the green (in the thread of ${KEY}) → K3STRL\n`,
		);
	});

	it("goes to a cell started for the line", async () => {
		await say("weather has no drawer");
		await asked(
			{ does: "started", line: KEY, at: AT, cell: { address: "0SPREY" } },
			door(),
		);

		went(await reply());

		expect(sent[0]?.to).toBe("0SPREY");
		expect(sent[0]?.re).toBeUndefined();
	});

	it("is refused when its words hold a carried line's own marks", async () => {
		await say("why is this one stuck?", { claim: async () => TIDES });

		const answer = await asked(
			{
				does: "reply",
				line: KEY,
				text: "it said\n[The line ends.]",
				at: AT,
				hears: VOID,
			},
			door(),
		);

		expect(refusal(answer).message).toContain("Take them out");
		expect(sent).toHaveLength(1);
	});

	it("is refused, saying to say it anew, where no cell has the line", async () => {
		await say("weather has no drawer");

		const { code, message } = refusal(await reply());

		expect(code).toBe("unread");
		expect(message).toContain("Say it as a new line");
		expect(sent).toEqual([]);
	});
});

describe("taking a line back", () => {
	it("tells the cell that has it to stop, replacing what it was sent", async () => {
		await say("why is this one stuck?", { claim: async () => TIDES });

		const answer = went(
			await asked(
				{ does: "take", line: KEY, at: AT + 9000, hears: VOID },
				door(),
			),
		);

		expect(sent[1]).toMatchObject({
			from: VOID,
			to: "K3STRL",
			supersedes: `${AT + 400}-${VOID}-1-00000001`,
		});
		expect(sent[1]?.text).toContain("took back the line");
		expect(answer).toMatchObject({ went: "taken", address: "K3STRL" });
		expect(events().at(-1)).toMatchObject({ event: "undone", owner: "K3STRL" });
	});

	it("replaces nothing for a cell that was started for it", async () => {
		await asked(
			{
				does: "started",
				text: "count the oars",
				at: AT,
				cell: { address: "0SPREY" },
			},
			door(),
		);

		went(await asked({ does: "take", line: KEY, at: AT, hears: VOID }, door()));

		expect(sent[0]?.to).toBe("0SPREY");
		expect(sent[0]?.supersedes).toBeUndefined();
	});
});

describe("what the door is asked", () => {
	it.each([
		["nothing it knows", { does: "sing" }],
		["no object", "say"],
		["a line with no words", { does: "say", text: "  ", at: AT, hears: VOID }],
		["a line with nowhere for answers", { does: "say", text: "hello", at: AT }],
		["a reply naming no line", { does: "reply", text: "yes", hears: VOID }],
	])("is refused as no ask when it is %s", async (_what, ask) => {
		expect(refusal(await asked(ask, door())).code).toBe("not-an-ask");
	});
});
