/**
 * What a look may open: a terminal named by its sayer's own address is
 * its own session's, and a page may be a place of the launcher, named
 * by its link.
 */

import { describe, expect, it } from "vitest";
import {
	launcherPlace,
	outsideTargetRefusal,
	ownTerminal,
	type Sayer,
	targetCall,
	targetRefusal,
} from "../../../../lib/mesh/looks/target.ts";

const ID = "01a15f3a-2255-7463-9909-afa624b025fe";
const sayer: Sayer = { session: ID, signature: "7M6JKG" };

describe("the terminal a look opens, said by its own session", () => {
	// 10 December: a session on another machine than the person's named
	// its own mesh address, the one name it is told, and was refused.
	it.each(["7M6JKG", "24B025FE", "@7M6JKG", " 24b025fe "])(
		"is its own session's when named by its address %j",
		(target) => {
			expect(ownTerminal("terminal", target, sayer)).toBe(ID);
		},
	);

	it("is as it was named for another session's id or address", () => {
		const other = "01a2381c-ce53-7a89-b3b7-3ee548913f0e";
		expect(ownTerminal("terminal", other, sayer)).toBe(other);
		expect(ownTerminal("terminal", "WJATIN", sayer)).toBe("WJATIN");
		expect(ownTerminal("terminal", "", sayer)).toBe("");
	});

	it("leaves every other kind as it was named", () => {
		expect(ownTerminal("page", "7M6JKG", sayer)).toBe("7M6JKG");
		expect(ownTerminal("file", "/7M6JKG", sayer)).toBe("/7M6JKG");
	});

	it("takes no address of a session that has none", () => {
		expect(ownTerminal("terminal", "", { session: ID, signature: "" })).toBe(
			"",
		);
	});
});

/** What a link that names no place the launcher opens is refused with. */
const NO_PLACE =
	"A mycelium: link opens as a page only where it names a place the launcher opens: mycelium: alone, mycelium:health, mycelium:footprint, mycelium:footprint/node, mycelium:cell/ADDRESS/page, mycelium:quest/ID or mycelium:budget/NAME.";

describe("a page that is a place of the launcher", () => {
	it.each([
		"mycelium:",
		"mycelium:health",
		"mycelium:footprint",
		"mycelium:footprint/node",
		"mycelium:cell/TIDE01/page",
		"mycelium:quest/QEST-20261203-TIDE01",
		"mycelium:budget/proxy",
	])("opens by its link %j, said here or on another machine", (target) => {
		expect(targetRefusal("page", target)).toBeUndefined();
		expect(outsideTargetRefusal("page", target)).toBeUndefined();
	});

	// Each is a link the desktop follows or lets go, and none is a place:
	// one that talks to a cell, goes to it, carries it or starts work acts
	// for the person, and the rest name a row elsewhere or nothing.
	it.each([
		"mycelium:cell/TIDE01",
		"mycelium:cell/TIDE01/go",
		"mycelium:cell/TIDE01/carry",
		"mycelium:cell/tide01/page",
		"mycelium:cell/TIDE01@kestrel/page",
		"mycelium:sprout?words=tidy",
		"mycelium:network/harness",
		"mycelium:machine/kestrel",
		"mycelium:repository/github:owner/name",
		"mycelium:look/0123456789abcdef",
		"mycelium:spend",
		"mycelium:health/cells",
		"mycelium:footprint/",
		"mycelium:footprint/disk",
		"mycelium:footprint/node/kestrel",
		"mycelium:footprint#node",
		"mycelium:footprint?from=page",
		"mycelium:quest/",
		"mycelium:quest/-help",
		"mycelium:quest/QEST-1/plans",
		"mycelium:budget/pro;xy",
		`mycelium:budget/${"k".repeat(65)}`,
		"mycelium://footprint",
		"MYCELIUM:footprint",
		" mycelium:footprint",
		"mycelium:footprint ",
	])("is refused where its link names none of them: %j", (target) => {
		expect(targetRefusal("page", target)).toBe(NO_PLACE);
		expect(outsideTargetRefusal("page", target)).toBe(NO_PLACE);
	});

	it("is a page's alone to open: no other kind takes the link", () => {
		const link = "mycelium:footprint";
		expect(targetRefusal("page", link)).toBeUndefined();
		expect(targetRefusal("pr", link)).toBe("A pull request opens by its URL.");
		expect(targetRefusal("file", link)).toBe(
			"A file opens by its absolute path.",
		);
		expect(outsideTargetRefusal("diff", link)).toBe(
			"A diff opens by its URL or its absolute path.",
		);
	});
});

describe("a link to a place of the launcher, as a look that crossed is judged", () => {
	it.each([
		"mycelium:",
		"mycelium:footprint",
		"mycelium:footprint/node",
		"mycelium:cell/TIDE01/page",
		"mycelium:quest/QEST-20261203-TIDE01",
	])("is %j, written plainly", (target) => {
		expect(launcherPlace(target), target).toBe(true);
	});

	it.each([
		"https://example.test/footprint",
		"mycelium:cell/TIDE01/go",
		"mycelium:spend",
		"mycelium://footprint",
		"mycelium:footprint?from=page",
		" mycelium:footprint",
		"MYCELIUM:footprint",
		"",
	])("is not %j", (target) => {
		expect(launcherPlace(target), target).toBe(false);
	});
});

describe("the call that takes a look refused for what it opens", () => {
	it("says a target of a kind it knows nothing of as what it opens", () => {
		expect(targetCall("sketch")).toBe(
			"Call show_person again with target set to what it opens.",
		);
	});
});
