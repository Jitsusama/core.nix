/**
 * The record of each learned rule filed or removed, and whether a
 * machine's rules are laid from another's.
 */
import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	fedFromElsewhere,
	recordFiling,
	sumOf,
} from "../../../lib/core/governance/filings.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "gov-filings-"));
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

const FILED = {
	at: "2026-12-18T21:00:00.000Z",
	act: "filed" as const,
	rule: "4cb909c2",
	sum: sumOf("Push before the gate."),
	session: "s1",
	hypha: "QEST-1",
	line: "2026-12-18T20:59:00.000Z",
};

describe("the record of rules filed and removed", () => {
	it("adds a line an act, in the order they were done", () => {
		const path = join(dir, "nested", "filings.jsonl");

		recordFiling(path, FILED);
		recordFiling(path, { ...FILED, act: "removed" });

		const lines = readFileSync(path, "utf8").trimEnd().split("\n");
		expect(lines.map((line) => JSON.parse(line))).toEqual([
			FILED,
			{ ...FILED, act: "removed" },
		]);
	});

	it("is the account's alone to read", () => {
		const path = join(dir, "filings.jsonl");

		recordFiling(path, FILED);

		expect(statSync(path).mode & 0o777).toBe(0o600);
	});

	it("sums a rule's words as sha256 says them", () => {
		expect(sumOf("abc")).toBe(
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
		);
	});
});

describe("a machine whose rules are laid from another's", () => {
	const rules = () => join(dir, "rules.json");

	it("is none where the rules stand alone, or no folder stands", () => {
		expect(fedFromElsewhere(join(dir, "absent", "rules.json"))).toBe(false);
		writeFileSync(rules(), "[]");
		writeFileSync(join(dir, "drafts.json"), "[]");

		expect(fedFromElsewhere(rules())).toBe(false);
	});

	it("is one that holds the words taken by their maker's signature", () => {
		writeFileSync(join(dir, "rules.json.signed"), "");

		expect(fedFromElsewhere(rules())).toBe(true);
	});

	it("is one that holds an older text a lay set aside", () => {
		writeFileSync(join(dir, "rules.json.before-59e5c054"), "[]");

		expect(fedFromElsewhere(rules())).toBe(true);
	});

	it("is not one for the store's own leavings", () => {
		mkdirSync(join(dir, "rules.json.before"), { recursive: true });
		writeFileSync(join(dir, "rules.json.corrupt-1797"), "{");

		expect(fedFromElsewhere(rules())).toBe(false);
	});
});
