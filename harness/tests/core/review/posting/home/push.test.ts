/**
 * What a push by the person's own machine holds in common at both
 * ends: the line before the bundle, the answer, and the page a
 * checkout's remote and branch make. `push-at-home.test.ts` runs the
 * road whole, over git itself.
 */

import { describe, expect, it } from "vitest";
import {
	branchPage,
	lineFrom,
	lineWritten,
	pushedFrom,
	pushedWritten,
} from "../../../../../lib/core/review/posting/home/push.ts";

const OLD = "0123456789abcdef0123456789abcdef01234567";
const HEAD = "89abcdef0123456789abcdef0123456789abcdef";

describe("the page a checkout's remote and branch make", () => {
	it.each([
		["https://github.com/harbour/quay.git"],
		["https://github.com/harbour/quay"],
		["https://ada@GitHub.com/harbour/quay.git/"],
		["git@github.com:harbour/quay.git"],
		["ssh://git@github.com/harbour/quay.git"],
	])("reads %s as the repository's page on its host", (remote) => {
		expect(branchPage(remote, "ada/fix")).toBe(
			"https://github.com/harbour/quay/tree/ada/fix",
		);
	});

	it.each([
		["a folder", "/srv/git/quay.git"],
		["a file address", "file:///srv/git/quay.git"],
		["a repository with no owner", "https://github.com/quay.git"],
		["one deeper than an owner", "https://github.com/a/b/quay.git"],
	])("makes no page of %s", (_what, remote) => {
		expect(branchPage(remote, "ada/fix")).toBeUndefined();
	});
});

describe("the line before the bundle", () => {
	it("crosses whole: the head last read, the commit pushed and whether it replaces", () => {
		const line = { old: OLD, head: HEAD, replace: true };

		expect(lineWritten(line).endsWith("\n"), "one line, ended").toBe(true);
		expect(lineFrom(lineWritten(line))).toEqual(line);
		expect(lineFrom(lineWritten({ head: HEAD, replace: false }))).toEqual({
			head: HEAD,
			replace: false,
		});
	});

	it.each([
		["no JSON", "push it"],
		["a list", "[]"],
		[
			"a head that is no whole commit",
			JSON.stringify({ head: "89ab", replace: false }),
		],
		["no word on replacing", JSON.stringify({ head: HEAD })],
		[
			"a head last read that is no commit",
			JSON.stringify({ old: "main", head: HEAD, replace: true }),
		],
	])("reads nothing of %s", (_what, said) => {
		expect(lineFrom(said)).toBeUndefined();
	});
});

describe("the answer", () => {
	it("is read whole or not at all", () => {
		const pushed = { head: HEAD, pull: 7, already: false };

		expect(pushedFrom(pushedWritten(pushed))).toEqual(pushed);
		expect(pushedFrom('{"head":"89ab')).toBeUndefined();
		expect(
			pushedFrom(JSON.stringify({ head: HEAD, pull: "7", already: false })),
		).toBeUndefined();
	});
});
