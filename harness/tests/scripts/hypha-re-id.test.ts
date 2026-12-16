/**
 * The words the re-id of ended hyphae is run with: a bare run only
 * says what it would do, and a run that writes is refused until it is
 * told what nothing on the machine can read for it.
 */

import { expect, it } from "vitest";
import { asked } from "../../scripts/hypha-re-id.ts";

it("only says what it would do when run bare", () => {
	expect(asked([])).toEqual({ write: false, shared: [] });
	expect(asked(["--shared", "/a", "--shared", "/b"])).toEqual({
		write: false,
		shared: ["/a", "/b"],
	});
});

it("writes once told the node reads the new id and where it shares", () => {
	const words = ["--write", "--node-takes-hyph", "--shared", "/a"];
	expect(asked(words)).toEqual({ write: true, shared: ["/a"] });
	expect(asked(["--write", "--node-takes-hyph", "--no-node"])).toEqual({
		write: true,
		shared: [],
	});
});

it("refuses to write until told the node reads the new id", () => {
	expect(asked(["--write", "--shared", "/a"]).refused).toMatch(
		/^Nothing is renamed: say --node-takes-hyph /u,
	);
});

it("refuses to write with no word of the node's shares", () => {
	expect(asked(["--write", "--node-takes-hyph"]).refused).toMatch(
		/^Nothing is renamed: name the folder the node keeps its shares in /u,
	);
});

it("refuses a word it doesn't know, and a folder beside no node", () => {
	expect(asked(["--force"]).refused).toMatch(/^Usage: /u);
	expect(asked(["--shared"]).refused).toMatch(/^Usage: /u);
	expect(asked(["--no-node", "--shared", "/a"]).refused).toMatch(/^Usage: /u);
});
