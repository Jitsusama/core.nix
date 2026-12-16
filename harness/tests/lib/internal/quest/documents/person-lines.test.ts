/**
 * The lines the person typed that a quest holds whole, and the state
 * its cell sets beside each.
 */

import { createHash } from "node:crypto";
import {
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	cameSaidOf,
	countLines,
	type KeptLine,
	keepLine,
	linesSaid,
	parseLines,
	readLines,
	renderLine,
	setLineState,
	stateSaid,
} from "../../../../../lib/internal/quest/documents/person-lines.ts";

let questDir: string;

beforeEach(() => {
	questDir = mkdtempSync(join(tmpdir(), "person-lines-"));
	writeFileSync(join(questDir, "README.md"), "# Mend the Skiff's Rudder\n");
});

afterEach(() => {
	rmSync(questDir, { recursive: true, force: true });
});

const sum = (words: string) =>
	createHash("sha256").update(words, "utf8").digest("hex");

/** A line typed to a session of the quest, with `words` and what differs. */
function line(words: string, over: Partial<KeptLine> = {}): KeptLine {
	return {
		sha: sum(words),
		at: "2026-12-16T04:25:10.000Z",
		how: "typed",
		typedTo: { address: "K3STRL", session: "session-a" },
		machine: "kestrel",
		came: "within",
		kept: "2026-12-16T04:25:14.000Z",
		words,
		...over,
	};
}

const at = (iso: string) => ({ machine: "tern", now: () => new Date(iso) });
const here = at("2026-12-16T04:25:14.000Z");

/** The files of lines the quest holds, the atomic writer's folder aside. */
const files = () =>
	readdirSync(join(questDir, "attachments", "journey"))
		.filter((name) => name.endsWith(".md"))
		.sort();

describe("a line a quest holds", () => {
	it("is kept whole in this machine's file for the day, and read back", () => {
		const typed = line("the rudder still sticks at full lock");

		expect(keepLine(questDir, typed, here), "a line kept the first time").toBe(
			true,
		);

		expect(files()).toEqual(["lines-2026-12-16-from-tern.md"]);
		expect(readLines(questDir).lines).toEqual([typed]);
	});

	it("keeps who the mesh says sent a carried line, and says it beside the session it names", () => {
		const words = "who keeps the tide table?";
		const own = line(words, { came: { need: "9c41d2aa" }, sentBy: "K3STRL" });
		const other = line("and the lamp oil?", {
			came: { need: "9c41d2ab" },
			sentBy: "0SPR3Y",
		});

		keepLine(questDir, own, here);
		keepLine(questDir, other, here);

		expect(readLines(questDir).lines).toEqual([own, other]);
		expect(cameSaidOf(own)).toBe(
			"typed to K3STRL on kestrel, carried here by need 9c41d2aa, which that session sent",
		);
		expect(cameSaidOf(other)).toBe(
			"typed to K3STRL on kestrel, carried here by need 9c41d2ab, which 0SPR3Y sent",
		);
		expect(cameSaidOf(line(words, { came: { need: "9c41d2aa" } }))).toBe(
			"typed to K3STRL on kestrel, carried here by need 9c41d2aa",
		);
	});

	it("keeps no sender that would not stay one field of its entry", () => {
		const typed = line("who keeps the tide table?", {
			came: { need: "9c41d2aa" },
			sentBy: "0SPR3Y\n- by: within",
		});

		keepLine(questDir, typed, here);

		const [held] = readLines(questDir).lines;
		expect(held?.came).toEqual({ need: "9c41d2aa" });
		expect(held?.sentBy, "a sender of two rows").toBeUndefined();
	});

	it("keeps its words as typed: lines, fences and headings of its own", () => {
		const words = [
			"where did this get lost?",
			"",
			"````text",
			"## Line of my own",
			"- at: never",
			"````",
			"   and trailing space kept   ",
		].join("\n");
		const typed = line(words, { came: { need: "9c41d2aa" } });

		keepLine(questDir, typed, here);
		keepLine(questDir, line("a second line"), here);

		expect(readLines(questDir).lines.map((held) => held.words)).toEqual([
			words,
			"a second line",
		]);
		expect(readLines(questDir).lines[0]).toEqual(typed);
	});

	it("is held once, however often it is kept", () => {
		const typed = line("mend the mast");

		keepLine(questDir, typed, here);
		const again = keepLine(
			questDir,
			{ ...typed, came: "unjudged" },
			at("2026-12-17T09:00:00.000Z"),
		);

		expect(again, "the same words kept a second time").toBe(false);
		expect(files()).toEqual(["lines-2026-12-16-from-tern.md"]);
		expect(readLines(questDir).lines).toEqual([typed]);
	});

	it("is refused where its words don't make the sum it names", () => {
		const kept = keepLine(
			questDir,
			{ ...line("mend the mast"), words: "mend the keel" },
			here,
		);

		expect(kept, "a line whose words changed").toBe(false);
		expect(readLines(questDir).lines).toEqual([]);
	});

	it("is kept in no folder that is no quest's", () => {
		rmSync(join(questDir, "README.md"));

		expect(
			keepLine(questDir, line("mend the mast"), here),
			"a line kept where no README stands",
		).toBe(false);
	});

	it("is read from every machine's file, the oldest typed first", () => {
		const late = line("mend the keel", { at: "2026-12-16T09:00:00.000Z" });
		const early = line("mend the mast", { at: "2026-12-15T09:00:00.000Z" });

		keepLine(questDir, late, { ...here, machine: "osprey" });
		keepLine(questDir, early, here);

		expect(files()).toEqual([
			"lines-2026-12-16-from-osprey.md",
			"lines-2026-12-16-from-tern.md",
		]);
		expect(readLines(questDir).lines).toEqual([early, late]);
	});

	it("is passed over where a hand changed its words in the file", () => {
		const typed = line("mend the mast");
		const text = renderLine(typed).replace("mend the mast", "mend the keel");

		expect(parseLines(text).lines).toEqual([]);
	});
});

describe("the state a quest's cell sets beside a line", () => {
	const live = {
		state: "live" as const,
		machine: "kestrel",
		read: "2026-12-17T10:00:00Z",
		check: "rudder-check --full-lock",
	};

	it("names its line by the start of its sum, and never writes its words", () => {
		const typed = line("the rudder still sticks at full lock");
		keepLine(questDir, typed, here);

		const set = setLineState(
			questDir,
			typed.sha.slice(0, 8),
			live,
			at("2026-12-17T10:01:00.000Z"),
		);

		expect(set).toEqual({ line: typed });
		const state = readLines(questDir).states.get(typed.sha);
		expect(state).toEqual({
			...live,
			sha: typed.sha,
			set: "2026-12-17T10:01:00.000Z",
		});
		const day = readFileSync(
			join(questDir, "attachments/journey/lines-2026-12-17-from-tern.md"),
			"utf8",
		);
		expect(day).not.toContain("the rudder still sticks");
	});

	it("is the newest one set, whichever file holds it", () => {
		const typed = line("mend the mast");
		keepLine(questDir, typed, here);
		const dropped = { state: "dropped" as const, why: "sold", by: "Joel" };

		setLineState(questDir, typed.sha, live, at("2026-12-18T10:00:00.000Z"));
		setLineState(questDir, typed.sha, dropped, {
			...at("2026-12-17T10:00:00.000Z"),
			machine: "osprey",
		});

		expect(readLines(questDir).states.get(typed.sha)).toMatchObject(live);
	});

	it.each([
		["a start too short to name one", "9c41", "six characters or more"],
		["a start no line here has", "0123456789ab", "holds no line"],
	])("is refused for %s", (_what, start, why) => {
		keepLine(questDir, line("mend the mast"), here);

		expect(setLineState(questDir, start, live, here)).toEqual({
			refused: expect.stringContaining(why),
		});
		expect(readLines(questDir).states.size).toBe(0);
	});
});

describe("what a quest's page says of its lines", () => {
	it("says nothing where it holds none", () => {
		expect(linesSaid(countLines(readLines(questDir)))).toBeUndefined();
	});

	it("counts what is live, said live with no check, dropped, and nothing", () => {
		const words = ["mast", "keel", "sail", "oars"].map((part) =>
			line(`mend the ${part}`),
		);
		for (const typed of words) keepLine(questDir, typed, here);
		const [mast, keel, sail] = words.map((typed) => typed.sha);
		setLineState(
			questDir,
			mast ?? "",
			{
				state: "live",
				machine: "kestrel",
				read: "2026-12-17T10:00:00Z",
				check: "mast-check",
			},
			here,
		);
		setLineState(questDir, keel ?? "", { state: "live" }, here);
		setLineState(
			questDir,
			sail ?? "",
			{ state: "dropped", why: "sold", by: "Joel" },
			here,
		);

		const held = readLines(questDir);
		const count = countLines(held);

		expect(count).toEqual({
			held: 4,
			live: 1,
			unread: 1,
			dropped: 1,
			nothing: 1,
		});
		expect(linesSaid(count)).toBe(
			"Lines of the person's: 4 held whole, 1 with nothing live against them, 1 live, 1 said live with no check read, 1 dropped.",
		);
		expect(words.map((typed) => stateSaid(held.states.get(typed.sha)))).toEqual(
			[
				"live on kestrel, read 2026-12-17T10:00:00Z by: mast-check",
				"said live, with no check read",
				"dropped by Joel's word: sold",
				"nothing live",
			],
		);
	});
});
