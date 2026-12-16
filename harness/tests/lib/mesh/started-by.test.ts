/** The cell that started a session, as its node says it. */

import { describe, expect, it } from "vitest";
import { starterIn, starterOf } from "../../../lib/mesh/started-by.ts";

const started = (by: unknown) => ({
	Ok: { StartedOwn: { held: "hold-7", by, at: 1_797_395_321_760 } },
});

describe("the cell a node says started a session", () => {
	it("is the address its start is by", () => {
		expect(starterIn(started({ cell: "HARBOR" }))).toBe("HARBOR");
	});

	it("is nobody for a start by the person, by one unknown, or by no address", () => {
		expect(starterIn(started("person"))).toBeUndefined();
		expect(starterIn(started("unknown"))).toBeUndefined();
		expect(starterIn(started({ cell: "not an address" }))).toBeUndefined();
		expect(starterIn({ Err: "no such hold" })).toBeUndefined();
		expect(starterIn(undefined)).toBeUndefined();
	});
});

describe("asking a node who started this session", () => {
	it("asks nothing where the machine names no node, and names nobody", async () => {
		let asked = 0;
		const starter = await starterOf(undefined, async () => {
			asked += 1;
			return { ok: true, said: started({ cell: "HARBOR" }) };
		});
		expect(starter).toBeUndefined();
		expect(asked).toBe(0);
	});

	it("reads the node's answer, and names nobody where none comes", async () => {
		expect(
			await starterOf("/run/kestrel/worker.sock", async () => ({
				ok: true,
				said: started({ cell: "HARBOR" }),
			})),
		).toBe("HARBOR");
		expect(
			await starterOf("/run/kestrel/worker.sock", async () => ({
				ok: false,
				why: "no node answers",
			})),
		).toBeUndefined();
		expect(
			await starterOf("/run/kestrel/worker.sock", async () => {
				throw new Error("the socket is gone");
			}),
		).toBeUndefined();
	});
});
