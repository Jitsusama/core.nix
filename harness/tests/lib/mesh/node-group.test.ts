/** A mesh group as its node names it, and back. */

import { describe, expect, it } from "vitest";
import { meshGroupOf, nodeGroupOf } from "../../../lib/mesh/node-group.ts";

describe("naming groups as the node does", () => {
	it("writes a peer's home and a named group the node's way, and back", () => {
		expect(nodeGroupOf("@4UHC5Q")).toBe("peer.4uhc5q");
		expect(nodeGroupOf("#quest/wcjqsg")).toBe("quest.wcjqsg");
		expect(meshGroupOf("peer.4uhc5q")).toBe("@4UHC5Q");
		expect(meshGroupOf("quest.wcjqsg")).toBe("#quest/wcjqsg");
	});

	it("writes the machine's group as itself, and a dotted peer group as a path", () => {
		expect(meshGroupOf("all"), "the machine's").toBe("#all");
		expect(meshGroupOf("peer.a.b"), "not a peer's own").toBe("#peer/a/b");
	});
});
