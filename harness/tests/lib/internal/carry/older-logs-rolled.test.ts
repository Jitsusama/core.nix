/**
 * A session's log on a machine it comes back to, held against a log
 * that came rolled (lib/internal/carry/log-held.ts).
 *
 * A rolled log begins with none of the whole log it was rolled from,
 * so a log that stood where a session came back parted from it at
 * its first line and read as holding a message the one that came
 * lacks. On 18 December a session moved back and forth between two
 * machines had its whole log kept under another name at each return
 * and was told each time that it held turns in no other copy. Every
 * message of it was in the whole log the one that came was rolled
 * from.
 */

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { rolledBeside } from "../../../../lib/internal/carry/log-rolled.ts";
import {
	HOLDS_MORE,
	keptBefore,
	olderLogsAside,
} from "../../../../lib/internal/carry/older-logs.ts";
import { folder, lies, removeAll } from "./support/machines.ts";
import { HEADER, keeping, line, linesIn } from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NAME = "2026-12-10_s-1.jsonl";
const NOW = Date.parse("2026-12-18T13:56:41.000Z");
/** What a log put aside at `NOW` is named with, after its own name. */
const ASIDE = ".aside-20261218T135641000Z";
/** What a log kept first is named with at the same moment. */
const KEPT = ".kept-20261218T135641000Z";

/** An entry that is no message, as a closing pi writes one once its log was copied. */
const custom = (id: string, more: Record<string, unknown> = {}) =>
	JSON.stringify({
		type: "custom",
		id,
		customType: "mesh-leases-kept",
		...more,
	});

/** The record of a roll whose parent's last entry is `leaf`. */
const rollRecord = (leaf: string) =>
	JSON.stringify({
		type: "custom",
		id: "rec-9",
		parentId: null,
		customType: "session-rollover",
		data: { parentSession: "/gone", parentLeaf: leaf, dropped: 3, carried: {} },
	});

/** The session's whole log as it left: five messages, each after the one before. */
const WHOLE = [
	line("a", null, "x".repeat(40)),
	line("b", "a"),
	line("c", "b"),
	line("d", "c"),
	line("e", "d"),
];

/** A log of the session holding `lines` after its header, in a folder of its own. */
function logOf(lines: readonly string[], under = "sessions"): string {
	const file = join(folder(made, under), NAME);
	writeFileSync(file, `${[HEADER, ...lines].join("\n")}\n`);
	return file;
}

/**
 * The log that comes for a session whose whole log held `whole` as
 * it was rolled, a real roll of it that keeps `kept`, with `since`
 * taken on the machine it went to.
 */
async function rolledFrom(
	whole: readonly string[],
	kept: readonly string[],
	since: readonly string[] = [],
): Promise<string> {
	const stage = folder(made, "stage");
	await rolledBeside(logOf(whole, "left"), stage, keeping(...kept), {
		rolledPast: 0,
	});
	const rolled = linesIn(join(stage, `${NAME}.gz`));
	return logOf([...rolled.slice(1), ...since], "coming");
}

/** As many entries that are no message as `count`, each after the one before. */
const since = (count: number) =>
	Array.from({ length: count }, (_, at) => custom(`k${at}`));

/** What lies beside the log at `stood`, itself among them. */
const beside = (stood: string) => readdirSync(join(stood, "..")).sort();

describe("a whole log that stands where its session comes back rolled", () => {
	it("is put aside whole and not answered as kept first, where the log that came holds its last message", async () => {
		const stood = logOf([...WHOLE, custom("k1"), custom("k2")]);
		const text = readFileSync(stood, "utf8");
		const coming = await rolledFrom(WHOLE, ["d", "e"], [line("f", "rec-1")]);

		const heard: string[] = [];
		const aside = (to: string) => {
			heard.push(to);
		};

		expect(keptBefore(stood, coming, NOW, { aside })).toBeUndefined();

		expect(heard, "the name whoever places the log is given").toEqual([
			`${stood}${ASIDE}`,
		]);
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
		expect(readFileSync(`${stood}${ASIDE}`, "utf8"), "what was put aside").toBe(
			text,
		);
		expect(
			statSync(stood).ino,
			"it has its first name still, until the log that came takes it",
		).toBe(statSync(`${stood}${ASIDE}`).ino);
	});

	it("is put aside the same read four bytes at a time, each line gathered from its pieces", async () => {
		const stood = logOf([...WHOLE, custom("k1")]);
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW, { compared: 4 })).toBeUndefined();
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
	});

	it("is put aside where an entry after its last message is the last its parent holds, by the roll's record", () => {
		const stood = logOf([...WHOLE.slice(0, 3), custom("leaf")]);
		// None of what the log that came kept is in the one that stands.
		const coming = logOf(
			[line("y", null), rollRecord("leaf"), line("z", "rec-9")],
			"coming",
		);

		expect(keptBefore(stood, coming, NOW)).toBeUndefined();
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
	});

	// Each case above finds its last message both among the entries
	// kept and as the roll's record names it: here no record names it.
	it("is put aside where the log that came holds its last message as an entry of its own, and names no parent", () => {
		const stood = logOf([...WHOLE, custom("k1")]);
		const coming = logOf([line("e", "d"), line("f", "e")], "coming");

		expect(keptBefore(stood, coming, NOW)).toBeUndefined();
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
	});

	it("is put aside where as many entries follow its last message as are looked for", async () => {
		const stood = logOf([...WHOLE, ...since(64)]);
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW)).toBeUndefined();
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
	});

	it("is put aside though its last line was cut short, which is no entry", async () => {
		const stood = logOf(WHOLE);
		writeFileSync(stood, '{"type":"mess', { flag: "a" });
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW)).toBeUndefined();
		expect(beside(stood)).toEqual([NAME, `${NAME}${ASIDE}`]);
	});

	it("takes the next free name where one put aside in that millisecond lies there", async () => {
		const stood = logOf(WHOLE);
		writeFileSync(`${stood}${ASIDE}`, "an earlier one\n");
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW)).toBeUndefined();
		expect(beside(stood)).toEqual([
			NAME,
			`${NAME}${ASIDE}`,
			`${NAME}${ASIDE}-2`,
		]);
		expect(readFileSync(`${stood}${ASIDE}`, "utf8")).toBe("an earlier one\n");
	});

	it("is kept first, and answered, on a disk that names no file twice: it then has no first name to lose", async () => {
		const stood = logOf(WHOLE);
		const coming = await rolledFrom(WHOLE, ["d", "e"]);
		const name = () => {
			throw Object.assign(new Error("EPERM: operation not permitted, link"), {
				code: "EPERM",
			});
		};

		expect(keptBefore(stood, coming, NOW, { name })).toBe(`${stood}${KEPT}`);
		expect(beside(stood)).toEqual([`${NAME}${KEPT}`]);
	});
});

describe("a log that stands there and holds a message the session's whole log may lack", () => {
	it("is kept first where it took a message here since the session left", async () => {
		const stood = logOf([...WHOLE, line("here", "e")]);
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		const heard: string[] = [];
		const aside = (to: string) => {
			heard.push(to);
		};

		expect(keptBefore(stood, coming, NOW, { aside })).toBe(`${stood}${KEPT}`);
		expect(lies(`${stood}${ASIDE}`), "one put aside").toBe("gone");
		expect(heard, "no name is given as one put aside").toEqual([]);
	});

	it("is kept first where an entry of the log that came lies before a message it took here", async () => {
		const stood = logOf([...WHOLE, custom("k1"), line("here", "k1")]);
		const coming = await rolledFrom(WHOLE, ["d", "e"], [custom("k1")]);

		expect(keptBefore(stood, coming, NOW)).toBe(`${stood}${KEPT}`);
	});

	it("is kept first where its last message lies before all the log that came kept and names", async () => {
		const stood = logOf(WHOLE.slice(0, 2));
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW)).toBe(`${stood}${KEPT}`);
	});

	it("is kept first where the log that came holds its last message's id only in other fields", () => {
		const stood = logOf(WHOLE);
		const coming = logOf(
			[
				line("y", "e", "e"),
				custom("k9", { data: { parentLeaf: "e" } }),
				JSON.stringify({
					type: "message",
					id: "w",
					message: { content: '"e"' },
				}),
			],
			"coming",
		);

		expect(keptBefore(stood, coming, NOW)).toBe(`${stood}${KEPT}`);
	});

	it("is kept first where a line after its last message is past what is held to read one", () => {
		const stood = logOf([
			...WHOLE.slice(0, 3),
			custom("leaf", { data: "x".repeat(300) }),
		]);
		const coming = logOf([line("y", null), rollRecord("leaf")], "coming");

		expect(keptBefore(stood, coming, NOW, { longest: 200 })).toBe(
			`${stood}${KEPT}`,
		);
		expect(keptBefore(stood, coming, NOW + 1), "read whole").toBeUndefined();
	});

	it("is kept first where that line is gathered from pieces of four bytes", () => {
		const stood = logOf([
			...WHOLE.slice(0, 3),
			custom("leaf", { data: "x".repeat(300) }),
		]);
		const coming = logOf([line("y", null), rollRecord("leaf")], "coming");

		expect(keptBefore(stood, coming, NOW, { longest: 200, compared: 4 })).toBe(
			`${stood}${KEPT}`,
		);
	});

	// Each id looked for is sought in every line of the log that came,
	// and a log's lines are a fenced command's to write.
	it("is kept first where more entries follow its last message than are looked for", async () => {
		const stood = logOf([...WHOLE, ...since(65)]);
		const coming = await rolledFrom(WHOLE, ["d", "e"]);

		expect(keptBefore(stood, coming, NOW)).toBe(`${stood}${KEPT}`);
	});

	it("is kept first where a line of the log that came is past what is held to read one", () => {
		const stood = logOf([...WHOLE, custom("k1")]);
		const coming = logOf(
			[custom("long", { data: "x".repeat(300) }), line("e", "d")],
			"coming",
		);

		expect(keptBefore(stood, coming, NOW, { longest: 200 })).toBe(
			`${stood}${KEPT}`,
		);
		expect(keptBefore(stood, coming, NOW + 1), "read whole").toBeUndefined();
	});
});

describe("an older log of the session in another folder, held against one that came rolled", () => {
	it("is put aside, and not left and said, where the log that came holds its last message", async () => {
		const store = folder(made, "store");
		const ran = join(store, NAME);
		writeFileSync(ran, `${[HEADER, ...WHOLE, custom("k1")].join("\n")}\n`);
		const placed = await rolledFrom(WHOLE, ["d", "e"]);

		expect(olderLogsAside("s-1", placed, store, NOW)).toEqual({
			aside: [`${ran}${ASIDE}`],
			kept: [],
			unseen: [],
		});
	});

	it("is left and said where it took a message here since", async () => {
		const store = folder(made, "store");
		const ran = join(store, NAME);
		writeFileSync(ran, `${[HEADER, ...WHOLE, line("here", "e")].join("\n")}\n`);
		const placed = await rolledFrom(WHOLE, ["d", "e"]);

		expect(olderLogsAside("s-1", placed, store, NOW)).toEqual({
			aside: [],
			kept: [`${ran}: ${HOLDS_MORE}`],
			unseen: [],
		});
	});
});
