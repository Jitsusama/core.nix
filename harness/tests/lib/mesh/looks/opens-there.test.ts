/**
 * What the person's launcher opens of a look raised as a want, on the
 * machine they read it on: a page or a change on the web or of that
 * machine's own sites, a page that is a place of the launcher itself,
 * a file whose words went with it, a picture kept in its session's
 * own quest, and nothing else.
 */

import { describe, expect, it } from "vitest";
import {
	opensThere,
	sitePage,
} from "../../../../lib/mesh/looks/opens-there.ts";

const QUEST = "QEST-20261211-AB12CD";
const SUM = "a".repeat(64);

/** A picture's copy, kept in `quest` at `path`. */
function copy(path: string, quest = QUEST) {
	return { quest, path, sha256: SUM };
}

describe("a look the person's launcher opens where they read it", () => {
	it.each([
		["a change", "pr", "https://example.test/o/r/pull/7"],
		["a page", "page", "https://example.test/tour"],
		["a page at a host alone", "page", "https://example.test"],
		["a page named with space about it", "page", " https://example.test/a "],
		["a page of its own sites", "page", "http://sites.localhost:8484/disk/"],
		["a change of its own sites", "pr", "http://sites.localhost:8484/x?q=1#a"],
		["a place of the launcher", "page", "mycelium:footprint"],
		["the launcher alone", "page", "mycelium:"],
		["a cell's page in the launcher", "page", "mycelium:cell/TIDE01/page"],
	])("opens %s", (_what, kind, target) => {
		expect(opensThere({ kind, target }, QUEST), `${kind} ${target}`).toBe(true);
	});

	it.each([
		["a page not https", "page", "http://example.test/tour"],
		["a page by a file's address", "page", "file:///work/a.html"],
		["a page holding a blank", "page", "https://example.test/a b"],
		["a change not https", "pr", "http://example.test/o/r/pull/7"],
		["a site's page on another port", "page", "http://sites.localhost:8485/x"],
		[
			"a site's page with an empty step",
			"page",
			"http://sites.localhost:8484/a//b",
		],
		[
			"a site's page begun by two slashes",
			"page",
			"http://sites.localhost:8484//b",
		],
		["a diff by its address", "diff", "https://example.test/o/r/pull/7.diff"],
		["a diff by its path", "diff", "/work/change.diff"],
		["a terminal", "terminal", "01a15f3a-2255-7463-9909-afa624b025fe"],
		["a kind no look has", "folder", "https://example.test/"],
		["a change named by a place's link", "pr", "mycelium:footprint"],
		["a link the launcher follows to act", "page", "mycelium:cell/TIDE01/go"],
		["a place's link with space about it", "page", " mycelium:footprint "],
		["a place's link not plainly written", "page", "mycelium://footprint"],
	])("opens nothing of %s", (_what, kind, target) => {
		expect(opensThere({ kind, target }, QUEST), `${kind} ${target}`).toBe(
			false,
		);
	});

	it("opens a file by the words that went with it, whole or cut", () => {
		const file = { kind: "file", target: "/work/plan.md" };

		expect(opensThere({ ...file, text: "The plan.\n" }, QUEST), "whole").toBe(
			true,
		);
		expect(
			opensThere({ ...file, text: "The", cut: true }, QUEST),
			"cut short",
		).toBe(true);
		expect(
			opensThere({ ...file, text: "x".repeat(32_000) }, QUEST),
			"as long as a want carries",
		).toBe(true);
	});

	it("opens nothing of a file whose words did not go, or went blank or too long", () => {
		const file = { kind: "file", target: "/work/plan.md" };

		expect(opensThere(file, QUEST), "no words").toBe(false);
		expect(opensThere({ ...file, text: " \n\t" }, QUEST), "blank").toBe(false);
		expect(
			opensThere({ ...file, text: "x".repeat(32_001) }, QUEST),
			"past what a want carries",
		).toBe(false);
		expect(
			opensThere({ ...file, bytes: 9, copy: copy("plan.bin") }, QUEST),
			"a copy that is no picture's",
		).toBe(false);
	});

	it("opens a picture kept in its session's own quest, and no other file with no words", () => {
		const shot = {
			kind: "file",
			target: "/work/shot.png",
			binary: true as const,
		};
		const kept = copy("attachments/looks/0123456789ab-shot.PNG");

		expect(
			opensThere({ ...shot, copy: kept }, QUEST),
			"kept in its own record",
		).toBe(true);
		expect(opensThere(shot, QUEST), "kept nowhere").toBe(false);
		expect(
			opensThere({ ...shot, copy: kept }, "QEST-20261211-ZZ99ZZ"),
			"kept in another quest's record",
		).toBe(false);
		expect(opensThere({ ...shot, copy: kept }, undefined), "on no quest").toBe(
			false,
		);
		expect(
			opensThere({ ...shot, copy: copy("attachments/looks/0-a.bin") }, QUEST),
			"no picture by its name",
		).toBe(false);
		expect(
			opensThere({ kind: "file", target: "/work/shot.png", copy: kept }, QUEST),
			"not said to be other than text",
		).toBe(false);
	});
});

describe("a page of a machine's own sites", () => {
	it.each([
		"http://sites.localhost:8484/",
		"http://sites.localhost:8484/disk/plan.html",
		"http://sites.localhost:8484/disk/?q=1",
		"http://sites.localhost:8484/disk/#top",
		"http://sites.localhost:8484/a/../b",
	])("is %s", (target) => {
		expect(sitePage(target), target).toBe(true);
	});

	it.each([
		"http://sites.localhost:8484",
		"https://sites.localhost:8484/x",
		"http://sites.localhost/disk/",
		"http://sites.localhost:8484//x",
		"http://sites.localhost:8484/a//b",
		"http://sites.localhost:8484/a b",
		"http://sites.localhost:8484/a\\b",
		"http://sites.localhost:8484/a@example.test",
		"http://a@sites.localhost:8484/x",
		"http://sites.localhost.example.test:8484/x",
	])("is not %s", (target) => {
		expect(sitePage(target), target).toBe(false);
	});
});
