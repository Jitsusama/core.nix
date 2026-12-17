import { describe, expect, it } from "vitest";
import {
	detectTitleViolations,
	titleFromSubject,
	toTitleCase,
} from "../../../lib/core/title/index.ts";

describe("titleFromSubject", () => {
	it("takes a conventional type and scope off and puts the rest in Title Case", () => {
		expect(
			titleFromSubject("fix(share): keep a room's link when it moves"),
		).toBe("Keep a Room's Link When It Moves");
	});

	it("takes off a type with no scope, and one marked breaking", () => {
		expect(titleFromSubject("feat: add a dark mode toggle")).toBe(
			"Add a Dark Mode Toggle",
		);
		expect(titleFromSubject("refactor(api)!: drop the old route")).toBe(
			"Drop the Old Route",
		);
	});

	it("gives a title the detector passes", () => {
		const title = titleFromSubject("fix(share): keep a room's link");
		expect(detectTitleViolations(title)).toEqual([]);
	});

	it("puts a subject that reads as a sentence in Title Case", () => {
		expect(titleFromSubject("Close the handle on the error path")).toBe(
			"Close the Handle on the Error Path",
		);
		expect(titleFromSubject("Longshore: bound the queue")).toBe(
			"Longshore: Bound the Queue",
		);
	});

	it("leaves a subject already in Title Case as written", () => {
		expect(titleFromSubject("Bound longshore Reads Before They Fill")).toBe(
			"Bound longshore Reads Before They Fill",
		);
	});

	it("leaves a subject with nothing after its type as written", () => {
		expect(titleFromSubject("wip:")).toBe("wip:");
	});
});

describe("toTitleCase", () => {
	it("capitalises major words and leaves minor ones inside", () => {
		expect(toTitleCase("store a result past 32 KB, not 256")).toBe(
			"Store a Result Past 32 KB, Not 256",
		);
	});

	it("capitalises a minor word that opens or closes the title", () => {
		expect(toTitleCase("the queue it waits in")).toBe("The Queue It Waits In");
	});

	it("leaves code, paths, mixed case and capitals as written", () => {
		expect(
			toTitleCase("make `mesh_read` page for iOS in lib/mesh and NixOS"),
		).toBe("Make `mesh_read` Page for iOS in lib/mesh and NixOS");
	});

	it("keeps punctuation around a word", () => {
		expect(toTitleCase('say "hold" (once) plainly')).toBe(
			'Say "Hold" (Once) Plainly',
		);
	});

	it("gives a title the detector passes", () => {
		const title = toTitleCase("bound mesh reads and results before they fill");
		expect(detectTitleViolations(title)).toEqual([]);
	});
});

describe("detectTitleViolations", () => {
	it("passes a descriptive Title Case title", () => {
		expect(
			detectTitleViolations("Add Rate Limiting to Prevent API Abuse"),
		).toEqual([]);
	});

	it("flags a conventional-commit title with scope", () => {
		const v = detectTitleViolations(
			"chore(monitoring): define longshore notification policies as code",
		);
		expect(v).toContainEqual({
			kind: "title",
			issue: "conventional-commit",
			found: "chore(monitoring):",
		});
	});

	it("flags a bare conventional-commit type", () => {
		expect(detectTitleViolations("feat: add the thing")[0]?.issue).toBe(
			"conventional-commit",
		);
	});

	it("flags a capitalized conventional-commit prefix", () => {
		expect(
			detectTitleViolations("Fix: stop the crash").map((v) => v.issue),
		).toContain("conventional-commit");
	});

	it("flags a breaking-change marker prefix", () => {
		expect(detectTitleViolations("feat!: drop the old API")[0]?.found).toBe(
			"feat!:",
		);
	});

	it("leaves a descriptive title with a non-type colon prefix alone", () => {
		expect(
			detectTitleViolations("Longshore: Bring Policies Under Code Review"),
		).toEqual([]);
	});

	it("does not treat a type word followed by a space as conventional commit", () => {
		expect(detectTitleViolations("Fix the Flaky Push Test")).toEqual([]);
	});

	it("flags a title over 72 characters with the length and the limit", () => {
		const long =
			"Add a Very Long Descriptive Title That Goes Well Past the Seventy Two Character Limit";
		expect(long.length).toBeGreaterThan(72);
		const v = detectTitleViolations(long);
		expect(v).toContainEqual({
			kind: "title",
			issue: "over-length",
			found: `${long.length} characters (limit 72)`,
		});
	});

	it("leaves a title at exactly 72 characters alone", () => {
		const exactly72 = "A".repeat(72);
		expect(detectTitleViolations(exactly72)).toEqual([]);
	});

	it("leaves a short descriptive title under 50 chars alone", () => {
		expect(detectTitleViolations("Add Dark Mode Toggle")).toEqual([]);
	});

	it("flags a sentence-case title", () => {
		const v = detectTitleViolations(
			"Attribute replica memory to git subprocesses in Observe",
		);
		expect(v.map((x) => x.issue)).toContain("sentence-case");
	});

	it("flags an all-lowercase title", () => {
		expect(
			detectTitleViolations("rate limiting work").map((x) => x.issue),
		).toContain("sentence-case");
	});

	it("spares a Title Case title carrying one lowercase proper noun", () => {
		expect(
			detectTitleViolations(
				"Drive Non-Prod longshore API and Secrets-Watch Off ExecStart Flags",
			),
		).toEqual([]);
	});

	it("spares lowercase proper nouns that do not outnumber capitalized words", () => {
		expect(
			detectTitleViolations("Integrate lsperf with longshore Benchmarks"),
		).toEqual([]);
	});
});
