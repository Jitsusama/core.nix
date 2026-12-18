/**
 * What a done file says of landing its session parked, as the machine
 * it lands on reads it: only `landsParked: true` asks one, and a
 * `parked` any part of which doesn't hold up asks none. A fenced
 * command can write a done file, so each field is held to its kind and
 * a bound.
 */

import { describe, expect, it } from "vitest";
import { parkedSaidIn } from "../../../../lib/internal/carry/parked-said.ts";

const SESSION = "01a19111-pi-parked";

/** What a park kept, as the machine a session left writes it. */
const kept = (more: Record<string, unknown> = {}) => ({
	addresses: ["HU14ZQ", "E4AE09BF"],
	parkedAt: "2026-12-18T14:00:00.000Z",
	...more,
});

/** A park that kept a will: when it wakes, who signs it and when it last heard. */
const willed = (more: Record<string, unknown> = {}) =>
	kept({
		wakesAt: "2026-12-18T18:00:00.000Z",
		willCell: "HU14ZQ",
		willSince: Date.parse("2026-12-18T13:59:00.000Z"),
		...more,
	});

/** A done file as an arrival reads one, saying `more` of landing parked. */
const doneSaying = (more: Record<string, unknown>) => ({
	session: SESSION,
	quest: "QEST-20261218-PARKED",
	cwd: "~/work",
	trees: [],
	...more,
});

/** A done file that says its session left at rest, its park having kept `parked`. */
const done = (parked: unknown) => doneSaying({ landsParked: true, parked });

/** Why a done file whose `parked` is `said` isn't read. */
function unread(said: unknown): string | undefined {
	const read = parkedSaidIn(done(said));
	return read.lands === "unread" ? read.why : `read as ${read.lands}`;
}

describe("a done file's word that its session left at rest", () => {
	it("lands parked with what its park kept, each field as it was written", () => {
		const said = kept({
			afterMs: 1_800_000,
			goesOn: true,
			wakesAt: "2026-12-18T18:00:00.000Z",
			warm: `${SESSION}.warm.json.gz`,
			warmBytes: 4096,
			pendingWarms: `${SESSION}.warms-pending.jsonl`,
			pendingWarmsBytes: 120,
			flags: ["--model", "opus", "--thinking", "high"],
		});

		expect(parkedSaidIn(done(said))).toEqual({
			lands: "parked",
			parked: {
				addresses: ["HU14ZQ", "E4AE09BF"],
				parkedAt: "2026-12-18T14:00:00.000Z",
				afterMs: 1_800_000,
				goesOn: true,
				wakesAt: "2026-12-18T18:00:00.000Z",
				warm: { file: `${SESSION}.warm.json.gz`, bytes: 4096 },
				pendingWarms: {
					file: `${SESSION}.warms-pending.jsonl`,
					bytes: 120,
				},
				flags: ["--model", "opus", "--thinking", "high"],
			},
		});
	});

	// The will's three words are said together or not at all; a pack
	// from before the two newer ones says the time alone.
	it("lands parked with the will its timed wake was kept with, or with the time alone", () => {
		const wakesAt = "2026-12-18T18:00:00.000Z";
		const read = (said: unknown) => {
			const lands = parkedSaidIn(done(said));
			return lands.lands === "parked"
				? { wakesAt: lands.parked.wakesAt, will: lands.parked.will }
				: lands;
		};

		expect(read(willed())).toEqual({
			wakesAt,
			will: {
				cell: "HU14ZQ",
				since: Date.parse("2026-12-18T13:59:00.000Z"),
			},
		});
		expect(read(kept({ wakesAt }))).toEqual({ wakesAt, will: undefined });
	});

	it("lands parked on the least a park keeps, with no flags to give again", () => {
		expect(parkedSaidIn(done(kept()))).toEqual({
			lands: "parked",
			parked: {
				addresses: ["HU14ZQ", "E4AE09BF"],
				parkedAt: "2026-12-18T14:00:00.000Z",
				flags: [],
			},
		});
	});

	it("keeps of its flags only those that choose its model, each as two words", () => {
		const flags = [
			"--no-extensions",
			"--model=anthropic/claude-opus-5:high",
			"--models",
			"opus*,sonnet-4.5",
			"--tools",
			"read",
		];

		expect(parkedSaidIn(done(kept({ flags })))).toMatchObject({
			lands: "parked",
			parked: {
				flags: [
					"--model",
					"anthropic/claude-opus-5:high",
					"--models",
					"opus*,sonnet-4.5",
				],
			},
		});
	});

	it("never reads the wake file of the machine it left", () => {
		const read = parkedSaidIn(done(kept({ wake: "/run/holds/abc.wake" })));

		expect(read.lands, "a wake beside the rest still lands parked").toBe(
			"parked",
		);
		expect(
			JSON.stringify(read),
			"and the file of another machine's holder is nowhere in what is read",
		).not.toContain("abc.wake");
	});

	it.each([
		["no word at all", {}],
		["false", { landsParked: false }],
		["a word that isn't true", { landsParked: "true" }],
		["one", { landsParked: 1 }],
	])("lands awake, as every arrival before, on %s", (_what, says) => {
		const read = parkedSaidIn(doneSaying({ ...says, parked: kept() }));

		expect(read, "whatever a parked beside it holds").toEqual({
			lands: "awake",
		});
	});

	it("lands awake on what is no done file", () => {
		expect([undefined, null, "done", []].map(parkedSaidIn)).toEqual(
			[1, 2, 3, 4].map(() => ({ lands: "awake" })),
		);
	});

	it.each([
		["no parked object", undefined, "names no parked object"],
		["a parked that is a list", [kept()], "names no parked object"],
		["no addresses", kept({ addresses: [] }), "addresses"],
		["an address that is no word", kept({ addresses: ["A", 7] }), "addresses"],
		[
			"an address holding a line's end",
			kept({ addresses: ["A\nB"] }),
			"addresses",
		],
		[
			"more addresses than are read",
			kept({ addresses: Array.from({ length: 65 }, (_, at) => `A${at}`) }),
			"addresses",
		],
		["no parkedAt", kept({ parkedAt: undefined }), "parkedAt"],
		["a parkedAt that is no time", kept({ parkedAt: "yesterday" }), "parkedAt"],
		[
			"a parkedAt with no zone",
			kept({ parkedAt: "2026-12-18T14:00:00" }),
			"parkedAt",
		],
		["an afterMs below nought", kept({ afterMs: -1 }), "afterMs"],
		["an afterMs that is text", kept({ afterMs: "1800000" }), "afterMs"],
		["a goesOn that isn't true", kept({ goesOn: false }), "goesOn"],
		["a wakesAt that is no time", kept({ wakesAt: "soon" }), "wakesAt"],
		[
			"a will with no time it wakes at",
			kept({ willCell: "HU14ZQ", willSince: 1 }),
			"will",
		],
		["a will signed by no address", willed({ willCell: undefined }), "will"],
		["a will signed by a number", willed({ willCell: 7 }), "will"],
		["a will signed by a line's end", willed({ willCell: "A\nB" }), "will"],
		[
			"a will that says nothing of when it last heard",
			willed({ willSince: undefined }),
			"will",
		],
		[
			"a will that last heard at a text",
			willed({ willSince: "1797600000000" }),
			"will",
		],
		[
			"a will that last heard before any time",
			willed({ willSince: -1 }),
			"will",
		],
		["a wakesAt that is a number", kept({ wakesAt: 1797600000000 }), "wakesAt"],
		["a warm with a folder in it", kept({ warm: "../x.json.gz" }), "warm"],
		["a warm that is a whole path", kept({ warm: "/etc/passwd" }), "warm"],
		["a warm that starts as a flag", kept({ warm: "-x.gz" }), "warm"],
		["a warm that is hidden", kept({ warm: ".x.gz" }), "warm"],
		["a warmBytes with no warm", kept({ warmBytes: 4 }), "warm"],
		[
			"a warmBytes that is no count",
			kept({ warm: "x.warm.json.gz", warmBytes: 1.5 }),
			"warm",
		],
		[
			"a pendingWarms with a folder in it",
			kept({ pendingWarms: "a/b.jsonl" }),
			"pendingWarms",
		],
		[
			"a pendingWarmsBytes that is no count",
			kept({ pendingWarms: "b.jsonl", pendingWarmsBytes: -4 }),
			"pendingWarms",
		],
		["flags that are no list", kept({ flags: "--model opus" }), "flags"],
		[
			"more flag words than are read",
			kept({ flags: Array.from({ length: 9 }, () => "--model") }),
			"flags",
		],
		["a flag that is no word", kept({ flags: ["--model", 5] }), "flags"],
		// What a node's screen of a wake's command refuses, refused here
		// too: these words reach a pi started outside any fence.
		[
			"a model named by a word that opens as a flag",
			kept({ flags: ["--model", "-e"] }),
			"flags",
		],
		[
			"a model named by a path",
			kept({ flags: ["--model", "/scratch/x.ts"] }),
			"flags",
		],
		[
			"a provider named with a blank",
			kept({ flags: ["--provider", "a b"] }),
			"flags",
		],
		[
			"a list of models one of which climbs",
			kept({ flags: ["--models", "opus*,../x"] }),
			"flags",
		],
		[
			"a pattern where one model is named",
			kept({ flags: ["--model=opus*"] }),
			"flags",
		],
	])("lands awake, saying why, on %s", (_what, said, names) => {
		const why = unread(said);

		expect(why, "it says which part doesn't hold up").toContain(names);
		expect(why, "and that it is the done file's parked").toContain(
			"done file's parked doesn't hold up",
		);
	});
});
