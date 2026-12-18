import { describe, expect, it } from "vitest";
import {
	judgeRecordWrite,
	type RecordWrite,
} from "../../../../lib/core/internal/quest/record-gate.ts";

const roots = { questsRoot: "/quests", workspaceRoot: "/cache/ws" };
const quest = "QEST-20260924-ABC123";
const q = (rel: string) => `/quests/${quest}${rel ? `/${rel}` : ""}`;
const judge = (write: Partial<RecordWrite> & { path: string }) =>
	judgeRecordWrite(
		{ effect: "write", via: "bash", exists: false, ...write },
		roots,
	);

describe("judgeRecordWrite", () => {
	it("passes what the record allows", () => {
		const allowed: (Partial<RecordWrite> & { path: string })[] = [
			{ path: q("plans/PLAN-20260924-RUE4Q4.md"), via: "tool", exists: true },
			{ path: q("README.md"), via: "tool", exists: true },
			{ path: q("attachments/cost.png") },
			{ path: q("attachments/runs/a/summary.md"), via: "tool" },
			{ path: q("attachments") },
			{ path: q("") },
			{ path: q("plans") },
			{ path: q("attachments/cost.png"), effect: "remove" },
			{ path: q("attachments/*.png"), effect: "remove" },
			{ path: q("attachments/runs/*"), effect: "remove" },
			{ path: q("attachments/journey/notes.md"), effect: "remove" },
			{ path: q("attachments/journey") },
			{ path: q("lab/old.csv"), effect: "remove" },
			{ path: "/elsewhere/file.txt" },
			{ path: "/quests/index.json" },
		];
		for (const write of allowed) {
			expect(judge(write), JSON.stringify(write)).toBeUndefined();
		}
	});

	it("sends a new document through hypha draft", () => {
		const refusal = judge({
			path: q("plans/PLAN-20260924-NEW001.md"),
			via: "tool",
		});
		expect(refusal?.rule).toBe("document-by-hand");
		expect(refusal?.reason).toContain("`hypha colonise`");
	});

	it("keeps bash out of documents and the README", () => {
		for (const rel of ["plans/PLAN-20260924-RUE4Q4.md", "README.md"]) {
			const refusal = judge({ path: q(rel), exists: true });
			expect(refusal?.rule, rel).toBe("document-by-bash");
			expect(refusal?.reason, rel).toContain("edit or write tool");
		}
	});

	it("sends a hand write to the Journey through hypha journal", () => {
		const files = [
			"JOURNEY.md",
			// A machine's file for a day, another machine's included: a hand
			// write to it comes home as that machine's own entry.
			"attachments/journey/2026-12-04-from-osprey.md",
			// Where the Journey lived first, read as Journey for good.
			"attachments/journey.md",
		];
		for (const rel of files) {
			for (const via of ["tool", "bash"] as const) {
				const refusal = judge({ path: q(rel), via, exists: true });
				expect(refusal?.rule, `${rel} by ${via}`).toBe("journey-by-hand");
				expect(refusal?.reason, `${rel} by ${via}`).toContain(
					"`hypha journal`",
				);
			}
		}
	});

	it("keeps hand writes out of the lines the person typed", () => {
		const rel = "attachments/journey/lines-2026-12-16-from-osprey.md";
		for (const via of ["tool", "bash"] as const) {
			const refusal = judge({ path: q(rel), via, exists: true });
			expect(refusal?.rule, via).toBe("lines-by-hand");
			expect(refusal?.reason, via).toContain("`hypha lines`");
		}
		expect(judge({ path: q(rel), effect: "remove" })?.rule).toBe(
			"document-removed",
		);
	});

	it("keeps hand writes out of the harness log", () => {
		for (const via of ["tool", "bash"] as const) {
			const refusal = judge({ path: q("harness.log"), via, exists: true });
			expect(refusal?.rule, via).toBe("log-by-hand");
			expect(refusal?.reason, via).toContain("`hypha journal`");
		}
	});

	it("keeps documents, the README, record folders and the hypha from being removed", () => {
		const cases: [string, string][] = [
			["JOURNEY.md", "document-removed"],
			["attachments/journey.md", "document-removed"],
			["attachments/journey", "document-removed"],
			["attachments/journey/2026-12-04-from-osprey.md", "document-removed"],
			// A pattern is judged as written: one that could name the
			// Journey's folder, its former file or a day's file is refused.
			["attachments/journey/*", "document-removed"],
			["attachments/journey/*.md", "document-removed"],
			["attachments/journey/2026-12-0?-from-osprey.md", "document-removed"],
			["attachments/*", "document-removed"],
			["attachments/j*", "document-removed"],
			["attachments/[a-z]ourney", "document-removed"],
			["attachments/*.md", "document-removed"],
			["attachments/jo*/2026-12-04-from-osprey.md", "document-removed"],
			["attachments/[", "document-removed"],
			["harness.log", "document-removed"],
			["plans/PLAN-20260924-RUE4Q4.md", "document-removed"],
			["plans/*.md", "document-removed"],
			["README.md", "document-removed"],
			["plans", "document-removed"],
			["attachments", "document-removed"],
			["", "document-removed"],
		];
		for (const [rel, rule] of cases) {
			const refusal = judge({ path: q(rel), effect: "remove", exists: true });
			expect(refusal?.rule, rel).toBe(rule);
			expect(refusal?.reason, rel).toContain("`hypha regress`");
		}
	});

	it("sends a stray to the workspace, naming where", () => {
		const refusal = judge({ path: q("lab/results.csv") });
		expect(refusal).toEqual({
			rule: "stray",
			reason: expect.stringContaining(
				"README, its Journey, its documents and attachments/",
			),
			instead: `/cache/ws/${quest}/lab/results.csv`,
		});
		expect(refusal?.reason).toContain(`/cache/ws/${quest}/lab/results.csv`);
	});

	it("mentions attachments/ for a stray a document could cite", () => {
		expect(
			judge({ path: q("research/notes.md"), via: "tool" })?.reason,
		).toContain("attachments/notes.md");
		expect(judge({ path: q("lab/run.jsonl") })?.reason).not.toContain(
			"attachments/run.jsonl",
		);
	});

	it("sends raw data out of attachments into the workspace", () => {
		const refusal = judge({ path: q("attachments/runs/events.jsonl") });
		expect(refusal?.rule).toBe("attachment");
		expect(refusal?.instead).toBe(`/cache/ws/${quest}/runs/events.jsonl`);
		expect(refusal?.reason).toContain("raw data");
	});

	// A session keeping a run's small log as evidence reached for
	// attachments/, was sent to the scratch folder, and was told nowhere
	// that the scratch goes with the hypha: five refusals in a day, each
	// a log a Journey entry was to cite.
	it("says how what raw data shows outlives the scratch folder", () => {
		const reason = judge({ path: q("attachments/red-before.log") })?.reason;

		expect(reason).toContain(
			"The scratch folder goes when the hypha is autolysed or regressed",
		);
		expect(reason).toContain("`hypha journal`");
		expect(reason).toContain("a note in attachments/");
	});

	it("says so of raw data only, not of a checkout among attachments", () => {
		const reason = judge({ path: q("attachments/clone/.git/HEAD") })?.reason;

		expect(reason).toContain("part of a git checkout");
		expect(reason).not.toContain("`hypha journal`");
	});

	it("judges any hypha's folder, not only one that is loaded", () => {
		expect(
			judge({ path: "/quests/QEST-20260101-OTHER1/scratch/x.txt" })?.instead,
		).toBe("/cache/ws/QEST-20260101-OTHER1/scratch/x.txt");
	});
});
