/**
 * What code a session runs, as a presence holds it: one line each, cut
 * and with no secret, its time an ISO time, and read back from disk
 * only where it reads as said.
 */

import { describe, expect, it } from "vitest";
import {
	CODE_CHARS,
	codeSaid,
	codeToSay,
} from "../../../lib/mesh/presence-code.ts";

const noon = Date.parse("2026-12-07T17:00:00.000Z");
const since = "2026-12-07T17:00:00.000Z";

/** What a start on the code under test takes, as every presence it writes says. */
const takes = ["role"];

describe("what code a session runs, as its presence says it", () => {
	it("says what it runs, whether it follows, why and since when", () => {
		expect(codeToSay({ runs: "aaaa", at: noon })).toEqual({
			runs: "aaaa",
			since,
			takes,
		});
		expect(
			codeToSay({
				runs: "aaaa",
				follow: "cannot",
				why: "its extension links moved (the-proxy)",
				at: noon,
			}),
		).toEqual({
			runs: "aaaa",
			follow: "cannot",
			why: "its extension links moved (the-proxy)",
			since,
			takes,
		});
	});

	it("says when its runtime loaded beside since when it has stood so", () => {
		expect(
			codeToSay({
				runs: "aaaa",
				follow: "following",
				at: noon,
				loaded: noon - 68_800,
			}),
		).toEqual({
			runs: "aaaa",
			follow: "following",
			since,
			loaded: "2026-12-07T16:58:51.200Z",
			takes,
		});
	});

	it.each([
		["past the furthest date", 9e15],
		["in a year of more than four digits", 3e14],
		["before the year 0000", -7e13],
		["not a number", Number.NaN],
	])("leaves out a load %s, and says the rest", (_which, loaded) => {
		expect(codeToSay({ runs: "aaaa", at: noon, loaded })).toEqual({
			runs: "aaaa",
			since,
			takes,
		});
	});

	it.each([
		["past the furthest date", 9e15],
		["in a year of more than four digits", 3e14],
		["before the year 0000", -7e13],
		["not a number", Number.NaN],
	])("says nothing of code whose time is %s", (_which, at) => {
		expect(codeToSay({ runs: "aaaa", at })).toBeUndefined();
	});

	it("reads a load back from disk, and leaves out one that is no time", () => {
		expect(
			codeSaid({
				runs: "aaaa",
				since,
				loaded: "2026-12-07T11:58:51.200-05:00",
			}),
		).toEqual({
			code: { runs: "aaaa", since, loaded: "2026-12-07T16:58:51.200Z" },
		});
		expect(codeSaid({ runs: "aaaa", since, loaded: "this morning" })).toEqual({
			code: { runs: "aaaa", since },
		});
		expect(codeSaid({ runs: "aaaa", since, loaded: 7 })).toEqual({
			code: { runs: "aaaa", since },
		});
	});

	it("holds each of its words to one line of a presence's length, secrets out of sight", () => {
		const token = `ghp_${"a1B2".repeat(9)}`;

		const said = codeToSay({
			runs: `aaaa\n${"b".repeat(CODE_CHARS * 2)}`,
			follow: "waiting",
			why: `its holder said\nno, with ${token} ${"c".repeat(CODE_CHARS * 2)}`,
			at: noon,
		});

		// Two hundred characters, and the mark of a cut.
		expect(said?.runs).toBe(`aaaa ${"b".repeat(CODE_CHARS - 5)}...`);
		expect(said?.why).toMatch(/^its holder said no, with .+ c+\.\.\.$/);
		expect([...(said?.why ?? "")]).toHaveLength(CODE_CHARS + 3);
		expect(JSON.stringify(said)).not.toContain(token);
	});

	it("says nothing where what runs is no words or its time is no time", () => {
		expect(codeToSay({ runs: " \n ", at: noon })).toBeUndefined();
		expect(codeToSay({ runs: "aaaa", at: 9e15 })).toBeUndefined();
		expect(
			codeToSay({ runs: "aaaa", follow: "waiting", why: " ", at: noon }),
		).toEqual({ runs: "aaaa", follow: "waiting", since, takes });
	});

	// Whoever starts a session on a machine goes by what its sessions
	// say a start there takes (sprout-kind.ts): a role named as a model
	// ends a pi from before roles at once.
	it("says a start on it takes a role, and reads that back from disk", () => {
		const said = codeToSay({ runs: "aaaa", at: noon });

		expect(said?.takes, "what it says").toEqual(["role"]);
		expect(
			codeSaid(JSON.parse(JSON.stringify(said))).code?.takes,
			"read back",
		).toEqual(["role"]);
	});

	it("reads what a start takes as short words, each once, and none from an older session", () => {
		const read = (takes: unknown) =>
			codeSaid({ runs: "aaaa", since, takes }).code;

		expect(read(undefined), "a session from before the word").toEqual({
			runs: "aaaa",
			since,
		});
		expect(
			read(["role", 7, "role", "Two Words", "x".repeat(40), "kind-2"])?.takes,
			"words alone, each once",
		).toEqual(["role", "kind-2"]);
		expect(read([]), "an empty list").toEqual({ runs: "aaaa", since });
		expect(read("role"), "a word that is no list").toEqual({
			runs: "aaaa",
			since,
		});
		expect(
			read(Array.from({ length: 40 }, (_, at) => `w${at}`))?.takes,
			"a long list",
		).toHaveLength(16);
	});

	it("is read back from disk as it was said", () => {
		expect(
			codeSaid({
				runs: "aaaa",
				follow: "waiting",
				why: "another session on this machine is reloading",
				since: "2026-12-07T12:00:00-05:00",
			}),
		).toEqual({
			code: {
				runs: "aaaa",
				follow: "waiting",
				why: "another session on this machine is reloading",
				since,
			},
		});
		expect(codeSaid({ runs: "aaaa", since })).toEqual({
			code: { runs: "aaaa", since },
		});
	});

	it("is held to one line of a presence's length as it is read from disk, secrets out of sight", () => {
		const token = `ghp_${"a1B2".repeat(9)}`;

		const read = codeSaid({
			runs: `aaaa\n${"b".repeat(CODE_CHARS * 2)}`,
			follow: "cannot",
			why: `its holder said\nno, with ${token} ${"c".repeat(CODE_CHARS * 2)}`,
			since,
		});

		expect(read.code?.runs).toBe(`aaaa ${"b".repeat(CODE_CHARS - 5)}...`);
		expect(read.code?.why).toMatch(/^its holder said no, with .+ c+\.\.\.$/);
		expect([...(read.code?.why ?? "")]).toHaveLength(CODE_CHARS + 3);
		expect(JSON.stringify(read)).not.toContain(token);
	});

	it("reads nothing from what is no code, and leaves out what is no state or reason", () => {
		expect(codeSaid(undefined)).toEqual({});
		expect(codeSaid("aaaa")).toEqual({});
		expect(codeSaid({ runs: "", since })).toEqual({});
		expect(codeSaid({ runs: 7, since })).toEqual({});
		expect(codeSaid({ runs: "aaaa" })).toEqual({});
		expect(codeSaid({ runs: "aaaa", since: "2026-12-07T17:00:00" })).toEqual(
			{},
		);
		expect(
			codeSaid({ runs: "aaaa", follow: "sideways", why: 7, since }),
		).toEqual({ code: { runs: "aaaa", since } });
	});
});
