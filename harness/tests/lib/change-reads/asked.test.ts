/**
 * Which forms of a `view` and a `checks` of a change ask for what a
 * watch tells, as a host's forms ask of each command they read.
 */
import { describe, expect, it } from "vitest";
import { readsChangeState } from "../../../lib/change-reads/index.ts";

describe("whether a command asks for what a watch tells", () => {
	it("is so of checks, whatever follows the verb", () => {
		for (const rest of ["", " 12", " 12 --web", " 12 --json title"]) {
			expect(readsChangeState("checks", rest), rest).toBe(true);
		}
	});

	it("is so of a view of the change's state", () => {
		for (const rest of [
			" 12",
			" 12 --json state",
			" 12 --json=title,mergeable",
			" 12 --json title,statusCheckRollup -q .title",
			" 12 --json mergedAt",
			// Fields this can't read count, as does a flag naming none.
			' 12 --json "title"',
			" 12 --json",
		]) {
			expect(readsChangeState("view", rest), rest).toBe(true);
		}
	});

	it("is not so of a view of its comments, a browser or other fields", () => {
		for (const rest of [
			" 12 --comments",
			" 12 -c",
			" 12 --web",
			" 12 -w",
			" 12 --json title",
			" 12 --json=title,body",
			" 12 --json state --web",
			// Hard against what closes a substitution, or a redirect.
			" 12 --json title)",
			" 12 --comments)",
			" 12 --web`",
			" 12 --json title>out",
		]) {
			expect(readsChangeState("view", rest), rest).toBe(false);
		}
	});

	it("takes a flag only as a word of its own", () => {
		for (const rest of [" 12 --webhooks", " 12 -cache", " tideline/skiff-w"]) {
			expect(readsChangeState("view", rest), rest).toBe(true);
		}
	});
});
