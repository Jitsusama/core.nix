/**
 * A session's log laid for a carry as two files: the rolled log, which
 * holds what the session needs to go on, and its parent, the whole log
 * up to the roll, which follows it.
 */

import { createHash, randomBytes } from "node:crypto";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	logBeside,
	PARENT,
	parentNamedIn,
	rolledBeside,
	WHOLE_GZIPPED_PAST,
} from "../../../../lib/internal/carry/log-rolled.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	HEADER,
	keeping,
	line,
	linesIn,
	RECORD_ID,
	rolledOf,
} from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NAME = "2026-12-10_s-1.jsonl";

/** A session's log holding `lines` after its header, and an empty staging folder. */
function logOf(lines: readonly string[]) {
	const file = join(folder(made, "sessions"), NAME);
	writeFileSync(file, `${[HEADER, ...lines].join("\n")}\n`);
	return { file, stage: folder(made, "stage") };
}

const sumOf = (file: string) =>
	createHash("sha256").update(readFileSync(file)).digest("hex");

describe("a session's log rolled for a carry", () => {
	it("leaves a log no longer than the size one is rolled past to go whole", async () => {
		const { file, stage } = logOf([line("a", null), line("b", "a")]);
		const size = statSync(file).size;

		const laid = await rolledBeside(file, stage, keeping("b"), {
			rolledPast: size,
		});

		expect(laid).toBeUndefined();
		expect(readdirSync(stage), "nothing is staged").toEqual([]);
	});

	it("leaves a log whose branch holds no compaction to go whole", async () => {
		const { file, stage } = logOf([line("a", null)]);

		const laid = await rolledBeside(
			file,
			stage,
			{ roll: () => undefined },
			{ rolledPast: 0 },
		);

		expect(laid).toBeUndefined();
		expect(readdirSync(stage), "nothing is staged").toEqual([]);
	});

	// A machine that lays a parent unzips a log for sure, and one a
	// carry knows nothing of may not.
	it("sends a log that goes whole gzipped past a quarter of a mebibyte to a machine that lays a parent, and as it is to any other", async () => {
		const { file } = logOf([line("a", null, "x".repeat(WHOLE_GZIPPED_PAST))]);
		const unrolled = { rolls: { roll: () => undefined } };

		const lays = await logBeside(file, folder(made, "lays"), 1e9, unrolled);
		const other = await logBeside(file, folder(made, "other"), 1e9);

		expect(lays).toEqual({ sessionFile: `${NAME}.gz` });
		expect(other).toEqual({ sessionFile: NAME });
	});

	it("lays the rolled log gzipped under the log's own name, the log's own header first and its record last", async () => {
		const { file, stage } = logOf([line("a", null), line("b", "a")]);

		const laid = await rolledBeside(file, stage, keeping("b"), {
			rolledPast: 0,
		});

		expect(laid?.sessionFile).toBe(`${NAME}.gz`);
		const lines = linesIn(join(stage, `${NAME}.gz`));
		expect(lines[0], "the log's header, as it stood").toBe(HEADER);
		expect(lines.slice(1).map((one) => JSON.parse(one).id)).toEqual([
			"b",
			RECORD_ID,
		]);
		expect(
			JSON.parse(lines[2] ?? "").data.parentSession,
			"its record names the log it was rolled from",
		).toBe(file);
	});

	it("lays the whole log beside it as its parent, gzipped, and says its bytes and sum as it lies there", async () => {
		const whole = [line("a", null, "x".repeat(500)), line("b", "a")];
		const { file, stage } = logOf(whole);

		const laid = await rolledBeside(file, stage, keeping("b"), {
			rolledPast: 0,
		});

		const parent = join(stage, `${NAME}${PARENT}.gz`);
		expect(laid?.sessionParent).toEqual({
			file: `${NAME}${PARENT}.gz`,
			bytes: statSync(parent).size,
			sha256: sumOf(parent),
		});
		expect(linesIn(parent)).toEqual([HEADER, ...whole]);
	});

	it("names the parent so it sorts behind the rolled log, which a share that asks by name then takes first", async () => {
		const { file } = logOf([line("a", null), line("b", "a")]);

		for (const bounds of [{}, { gzippedTo: 0 }]) {
			const stage = folder(made, "stage");
			const laid = await rolledBeside(file, stage, keeping("b"), {
				rolledPast: 0,
				...bounds,
			});

			expect(
				[laid?.sessionParent.file, laid?.sessionFile].sort(),
				"the log's name first",
			).toEqual([laid?.sessionFile, laid?.sessionParent.file]);
		}
	});

	it("lays a parent past the size one goes gzipped to as it is", async () => {
		const whole = [line("a", null), line("b", "a")];
		const { file, stage } = logOf(whole);

		const laid = await rolledBeside(file, stage, keeping("b"), {
			rolledPast: 0,
			gzippedTo: statSync(file).size - 1,
		});

		const parent = join(stage, `${NAME}${PARENT}`);
		expect(laid?.sessionParent).toEqual({
			file: `${NAME}${PARENT}`,
			bytes: statSync(file).size,
			sha256: sumOf(file),
		});
		expect(readFileSync(parent, "utf8")).toBe(readFileSync(file, "utf8"));
	});

	// A session that ran for days writes a log past what the share
	// takes, and it leaves all the same where gzipped it is within it.
	it("lays a parent past what the share takes gzipped, whatever size one goes gzipped to", async () => {
		const whole = [line("a", null, "x".repeat(4000))];
		const { file, stage } = logOf(whole);

		const laid = await rolledBeside(file, stage, keeping("a"), {
			rolledPast: 0,
			gzippedTo: 0,
			largest: 1000,
		});

		const parent = join(stage, `${NAME}${PARENT}.gz`);
		expect(laid?.sessionParent).toEqual({
			file: `${NAME}${PARENT}.gz`,
			bytes: statSync(parent).size,
			sha256: sumOf(parent),
		});
		expect(statSync(parent).size).toBeLessThanOrEqual(1000);
		expect(linesIn(parent)).toEqual([HEADER, ...whole]);
	});

	it("refuses a parent that gzipped is still past what the share takes, staging nothing", async () => {
		const noise = randomBytes(3000).toString("base64");
		const { file, stage } = logOf([line("a", null, noise)]);
		const size = statSync(file).size;

		await expect(
			rolledBeside(file, stage, keeping("a"), {
				rolledPast: 0,
				gzippedTo: 0,
				largest: 1000,
			}),
		).rejects.toThrow(
			new RegExp(
				`^the whole of its log ${NAME} is ${size} bytes, and \\d+ bytes gzipped, still over the 1000 bytes the share carries, so it stays here until the share takes larger files$`,
			),
		);
		expect(readdirSync(stage), "nothing is left staged").toEqual([]);
	});
});

describe("a log a carry rolled before, leaving again", () => {
	/** A log as an arrival placed it rolled, with `since` taken here, its record naming `parent`. */
	function rolledLog(parent: (file: string) => string, since: string[]) {
		const file = join(folder(made, "sessions"), NAME);
		const record = JSON.stringify(rolledOf(parent(file), ["b"]).entries[1]);
		const lines = [HEADER, line("b", null), record, ...since];
		writeFileSync(file, `${lines.join("\n")}\n`);
		return { file, stage: folder(made, "stage"), record };
	}

	it("lays as its parent the parent that came and what the log took since its roll, the whole log again", async () => {
		const since = [line("c", RECORD_ID), line("d", "c")];
		const laidBefore = [HEADER, line("a", null), line("b", "a")];
		const { file, stage, record } = rolledLog((at) => `${at}${PARENT}`, since);
		writeFileSync(`${file}${PARENT}`, `${laidBefore.join("\n")}\n`);

		const laid = await rolledBeside(
			file,
			stage,
			{ roll: (parent) => rolledOf(parent, ["d"]) },
			{ rolledPast: 0 },
		);

		expect(laid?.sessionParent.file).toBe(`${NAME}${PARENT}.gz`);
		expect(linesIn(join(stage, `${NAME}${PARENT}.gz`))).toEqual([
			...laidBefore,
			record,
			...since,
		]);
	});

	// A session no pi runs is given no roll, and a short log isn't
	// rolled: either still leaves with the parent it came with.
	it("goes as it is with the parent that came beside it, as that lies here, where it isn't rolled now", async () => {
		const since = [line("c", RECORD_ID)];
		const laidBefore = `${[HEADER, line("a", null), line("b", "a")].join("\n")}\n`;
		const { file } = rolledLog((at) => `${at}${PARENT}`, since);
		writeFileSync(`${file}${PARENT}`, laidBefore);
		const short = { roll: () => rolledOf("unasked", ["c"]) };

		for (const rolls of [undefined, short]) {
			const stage = folder(made, "stage");
			const laid = await rolledBeside(file, stage, rolls);

			expect(laid?.sessionFile, "the log, as it is").toBe(NAME);
			expect(readFileSync(join(stage, NAME))).toEqual(readFileSync(file));
			expect(laid?.sessionParent.file).toBe(`${NAME}${PARENT}.gz`);
			expect(
				linesIn(join(stage, `${NAME}${PARENT}.gz`)).join("\n"),
				"the parent that came, and no line of the log's",
			).toBe(laidBefore.trimEnd());
		}
	});

	it("refuses to leave for a machine that says it lays no parent, saying so", async () => {
		const { file, stage } = rolledLog((at) => `${at}${PARENT}`, []);
		writeFileSync(`${file}${PARENT}`, `${HEADER}\n`);

		await expect(
			rolledBeside(file, stage, undefined, { laysNone: "skiff" }),
		).rejects.toThrow(
			`its whole log lies here as ${NAME}${PARENT}, and skiff says nothing of laying one where a session lands, so it stays here until that machine's harness does, or the session would land where it can't read its own log`,
		);
		expect(readdirSync(stage), "nothing is left staged").toEqual([]);
	});

	it("refuses to leave while the parent that follows it hasn't been laid here, saying so", async () => {
		const { file, stage } = rolledLog((at) => `${at}${PARENT}`, []);

		await expect(rolledBeside(file, stage, undefined)).rejects.toThrow(
			`its whole log, which follows it from the machine it left, hasn't been laid here yet as ${NAME}${PARENT}, so it stays here until that is, or that log would be whole on no machine`,
		);
		expect(readdirSync(stage), "nothing is left staged").toEqual([]);
	});

	it("takes a log whose own roll names another log as never rolled by a carry", async () => {
		const { file, stage } = rolledLog(() => "/elsewhere/older.jsonl", []);

		expect(await rolledBeside(file, stage, undefined)).toBeUndefined();

		const laid = await rolledBeside(file, stage, keeping("b"), {
			rolledPast: 0,
		});

		expect(linesIn(join(stage, `${NAME}${PARENT}.gz`))).toHaveLength(3);
		expect(laid?.sessionFile).toBe(`${NAME}.gz`);
	});
});

describe("the parent a done file names", () => {
	const SUM = "a".repeat(64);
	const said = (sessionParent: unknown) =>
		({ sessionFile: `${NAME}.gz`, sessionParent }) as never;

	it("reads a parent named beside the done file, gzipped or as it is", () => {
		for (const file of [`${NAME}${PARENT}.gz`, `${NAME}${PARENT}`]) {
			const parent = { file, bytes: 7, sha256: SUM };
			expect(parentNamedIn(said(parent))).toEqual(parent);
		}
	});

	it("reads none where the done file says none, or says one in another shape", () => {
		const others = [
			undefined,
			null,
			"a.parent",
			{ file: `../${NAME}${PARENT}`, bytes: 7, sha256: SUM },
			{ file: "other.jsonl", bytes: 7, sha256: SUM },
			{ file: `${NAME}${PARENT}`, bytes: -1, sha256: SUM },
			{ file: `${NAME}${PARENT}`, bytes: 7.5, sha256: SUM },
			{ file: `${NAME}${PARENT}`, bytes: 7, sha256: "abc" },
			{ file: `${NAME}${PARENT}`, bytes: 7 },
		];
		for (const other of others) {
			expect(parentNamedIn(said(other)), JSON.stringify(other)).toBeUndefined();
		}
	});
});
