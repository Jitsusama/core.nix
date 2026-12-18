import { parseArgs } from "node:util";
import { describe, expect, it } from "vitest";
import {
	ASKED_WRONGLY,
	asksForHelp,
	CARRY_HELP,
	carryWords,
	LAYS_AWAITS,
	NO_BEGINNING,
} from "../../../../lib/internal/carry/help.ts";

/** The widest a help line may be, as core's command standard holds. */
const COLUMNS = 72;

describe("pi-carry's help", () => {
	it("opens with its name and keeps each line within 72 columns", () => {
		expect(CARRY_HELP).toMatch(/^pi-carry /);
		const wide = CARRY_HELP.split("\n").filter((line) => line.length > COLUMNS);
		expect(wide).toEqual([]);
	});

	it("names each form the script reads, with each flag it takes", () => {
		const usages = [
			"QUEST --to MACHINE [--session ID --parked [--hypha]]\n",
			"arrive QUEST --from MACHINE --session ID\n",
			"      [--by ADDRESS --why REASON] [--say where,fence]\n",
			"arrive QUEST --from MACHINE --session ID --parked\n",
			"where QUEST --from MACHINE --session ID\n",
			"fence QUEST --from MACHINE --session ID\n",
			"settle QUEST --session ID [--tree PATH | --landed]\n",
			"settle QUEST --retire ID [--claimed-at MOMENT]\n",
			"lands HYPHA --session ID\n",
			"shed HYPHA\n",
			"begins --session ID\n",
			"takes\n",
			"trees-ahead HYPHA --session ID --from MACHINE [--dropped]\n",
			"left [--session ID]\n",
			"lays --session ID\n",
			"ahead HYPHA --session ID --to MACHINE\n",
			"      [--whole | --landed PASS]\n",
			"ahead HYPHA --session ID --from MACHINE [--dropped]\n",
		];
		for (const usage of usages) {
			const line = usage.startsWith(" ") ? usage : `  pi-carry ${usage}`;
			expect(CARRY_HELP).toContain(`\n${line}`);
		}
		const forms = [
			"--to",
			"arrive",
			"where",
			"fence",
			"settle",
			"lands",
			"shed",
			"begins",
			"takes",
			"trees-ahead",
			"left",
			"lays",
			"ahead",
		];
		for (const form of forms) {
			expect(CARRY_HELP).toMatch(new RegExp(`\\n  ${form} +\\S`));
		}
	});

	it("says each code it exits with, as the script gives them", () => {
		expect(CARRY_HELP).toContain(
			"It exits 0 when done, 1 when it couldn't do all it was asked, a line\n" +
				`saying why, and ${ASKED_WRONGLY} when asked wrongly. Begins exits ${NO_BEGINNING}, a line\n` +
				"saying why, where a carried session's record leads to no one folder.\n" +
				`Lays exits ${LAYS_AWAITS} where what the scratch lacks hasn't all landed, and\n` +
				"1 where it was read and not laid; either way its last line says which.\n",
		);
	});

	it("says by what rule an answer of begins is taken", () => {
		expect(CARRY_HELP).toContain(
			"Its answer is taken only when it exits 0 and\nprints one line that is a whole path.\n",
		);
	});

	it("is asked for by --help or -h anywhere before --", () => {
		expect(asksForHelp(["--help"]), "--help alone asks").toBe(true);
		const late = ["arrive", "QEST-20261107-CARRY3", "-h"];
		expect(asksForHelp(late), "-h after a form's words asks").toBe(true);
	});

	it("isn't asked for by a carry's own words", () => {
		const carry = ["QEST-20261107-CARRY3", "--to", "far-machine"];
		expect(asksForHelp(carry), "a carry's words don't ask").toBe(false);
		expect(asksForHelp([]), "no words don't ask").toBe(false);
	});

	it("carries a one-word value, and answers what parseArgs refuses", () => {
		const arrive = ["arrive", "QEST-20261107-CARRY3", "--from", "far"];
		const asked = (...more: string[]) => asksForHelp([...arrive, ...more]);
		// As mycelium sends a reason: one word, which parseArgs carries.
		const reason = asked("--by=WCJQSG", "--why=--help");
		expect(reason, "--why=--help is a reason").toBe(false);
		expect(asked("--why=-h"), "--why=-h is a reason").toBe(false);
		// parseArgs refuses a dash-led value as the next word, so help loses
		// nothing it would have carried.
		expect(asked("--why", "--help"), "a lone --help asks").toBe(true);
	});

	it("rests on parseArgs refusing a dash-led value as the next word", () => {
		const parsed = (...args: string[]) =>
			parseArgs({
				args,
				options: { why: { type: "string" } },
				allowPositionals: true,
			});
		for (const help of ["--help", "-h"]) {
			expect(() => parsed("--why", help)).toThrow(/ambiguous/);
			expect(parsed(`--why=${help}`).values.why).toBe(help);
		}
	});

	it("isn't asked for past --", () => {
		const past = asksForHelp(["--", "--help"]);
		expect(past, "--help past -- is a word").toBe(false);
	});
});

describe("pi-carry's words", () => {
	const QUEST = "QEST-20261107-CARRY3";

	it("reads --landed bare for a settle, wherever it stands", () => {
		const after = carryWords(["settle", QUEST, "--session", "s1", "--landed"]);
		expect(after.values.landed, "said last").toBe(true);
		expect(after.positionals).toEqual(["settle", QUEST]);
		// Read with a value it would take the form's own word as its pass.
		const before = carryWords(["--landed", "settle", QUEST, "--session", "s1"]);
		expect(before.values.landed, "said first").toBe(true);
		expect(before.positionals).toEqual(["settle", QUEST]);
		expect(before.values.session).toBe("s1");
	});

	it("reads --landed with its pass for a pass ahead", () => {
		const words = ["ahead", QUEST, "--session", "s1", "--to", "far"];
		const asked = carryWords([...words, "--landed", "3"]);
		expect(asked.values.landed).toBe("3");
		expect(asked.positionals).toEqual(["ahead", QUEST]);
		const first = carryWords(["--landed", "3", ...words]);
		expect(first.values.landed).toBe("3");
		expect(first.positionals).toEqual(["ahead", QUEST]);
	});

	it("leaves a settle's stray pass among its words, to be refused there", () => {
		const asked = carryWords(["settle", QUEST, "--landed", "3"]);
		expect(asked.values.landed, "bare, the pass a word").toBe(true);
		expect(asked.positionals).toEqual(["settle", QUEST, "3"]);
	});

	it("refuses --landed bare for every form but a settle", () => {
		const ahead = ["ahead", QUEST, "--session", "s1", "--to", "far"];
		expect(() => carryWords([...ahead, "--landed"])).toThrow(/--landed/);
		expect(() => carryWords(["left", "--landed"])).toThrow(/--landed/);
		expect(() => carryWords([QUEST, "--to", "far", "--landed"])).toThrow(
			/--landed/,
		);
	});

	it("refuses a flag no form takes, and reads each say", () => {
		expect(() => carryWords(["left", "--never"])).toThrow(/--never/);
		const arrive = ["arrive", QUEST, "--from", "far", "--session", "s1"];
		const asked = carryWords([...arrive, "--say", "where", "--say", "fence"]);
		expect(asked.values.say).toEqual(["where", "fence"]);
		expect(asked.values.landed).toBeUndefined();
	});

	// A pi-carry that passed either word over would start the pi it was
	// said to spare, so each is a flag of its own and takes no value.
	it("reads --parked and --hypha bare, on an arrival and on a carry", () => {
		const arrive = ["arrive", QUEST, "--from", "far", "--session", "s1"];
		const carry = [QUEST, "--to", "far", "--session", "s1"];

		expect(carryWords([...arrive, "--parked"]).values).toMatchObject({
			parked: true,
		});
		expect(carryWords(arrive).values.parked).toBeUndefined();
		expect(carryWords([...carry, "--parked", "--hypha"]).values).toMatchObject({
			parked: true,
			hypha: true,
		});
		expect(
			carryWords([...arrive, "--parked", "s2"]).positionals,
			"a word after it is no value of its own",
		).toEqual(["arrive", QUEST, "s2"]);
	});
});
