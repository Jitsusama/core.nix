/**
 * What a shell search of a file asks for, read from its command line
 * as a hypha's `show` takes it: the words for `query`, or the outline.
 */

import { describe, expect, it } from "vitest";
import { shellSearch } from "../../../../../lib/internal/quest/documents/shell-search.ts";

const F = "~/hyphae/QEST-20261025-85PKB2/plans/PLAN-20261025-QR647O.md";

describe("what a shell search asks for", () => {
	it("is the phrases a grep names, either of them, as `query` takes them", () => {
		expect(
			shellSearch(
				`grep -n "wants nothing\\|holding a sense\\|kept presence" ${F} | head -20`,
			),
		).toEqual({ query: "wants nothing|holding a sense|kept presence" });
		expect(
			shellSearch(
				`grep -n "done_read\\|plain true\\|one plain\\|bound by" ${F} | cut -c1-900 | head -20`,
			),
		).toEqual({ query: "done_read|plain true|one plain|bound by" });
	});

	it("is the outline, for a search for a document's headings", () => {
		for (const command of [
			`f=${F}; grep -n '^##' $f; wc -l $f`,
			`grep -n "^## " ${F}`,
			`rg -n '^#' ${F}`,
			`grep -nE '^##\\s' ${F}`,
		]) {
			expect(shellSearch(command), command).toEqual({ outline: true });
		}
	});

	it("is the deeper headings' marks, which an outline doesn't list", () => {
		expect(shellSearch(`grep -n '^### ' ${F}`)).toEqual({ query: "###" });
	});

	it("reads the pattern past the flags, however they are written", () => {
		for (const command of [
			`rg -n -i 'kept presence' ${F}`,
			`grep -n -A 2 -m 5 "kept presence" ${F}`,
			`grep -ine "kept presence" ${F}`,
			`cd /x && grep --color=never -n -- 'kept presence' ${F}`,
			`cat ${F} | grep -n 'kept presence'`,
			`/usr/bin/grep -F 'kept presence' ${F}`,
		]) {
			expect(shellSearch(command), command).toEqual({
				query: "kept presence",
			});
		}
		expect(shellSearch(`grep -n -e 'done_read' -e "bound by" ${F}`)).toEqual({
			query: "done_read|bound by",
		});
	});

	it("reads a pattern's marks as the words they find", () => {
		expect(shellSearch(`grep -n '^- \\[ \\] .*done\\.$' ${F}`)).toEqual({
			query: "- [ ] done.",
		});
		expect(
			shellSearch(`grep -nE '\\bkept\\s+presence\\b|v1\\.2' ${F}`),
		).toEqual({
			query: "kept presence|v1.2",
		});
		expect(shellSearch(`grep -nF 'a.*b' ${F}`)).toEqual({ query: "a.*b" });
	});

	it("is nothing where no search names words", () => {
		for (const command of [
			`cat ${F}`,
			`sed -n '300,340p' ${F}`,
			`grep -c '' ${F}`,
			"grep -n",
			`wc -l ${F}; head -40 ${F}`,
		]) {
			expect(shellSearch(command), command).toBeUndefined();
		}
	});
});
