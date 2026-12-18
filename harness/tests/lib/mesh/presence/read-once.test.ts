/**
 * How often a presence's lists and parts are read as it is parsed:
 * once each. Asked whether it said anything and again for what it
 * said, each was read, checked and written out twice, for every
 * presence laid anew, which a busy session's is every minute.
 */
import { describe, expect, it } from "vitest";
import { presenceFrom } from "../../../../lib/mesh/presence.ts";
import { session } from "./support/presences.ts";

const at = "2026-12-18T11:00:00.000Z";

/** A record as a presence file holds one, and how often each of its fields was read. */
function counted(record: Record<string, unknown>) {
	const reads = new Map<string, number>();
	const value = new Proxy(record, {
		get(target, key) {
			if (typeof key === "string") reads.set(key, (reads.get(key) ?? 0) + 1);
			return Reflect.get(target, key);
		},
	});
	return { value, reads: (key: string) => reads.get(key) ?? 0 };
}

describe("a presence read from outside", () => {
	it("reads each list and part it names once", () => {
		const { value, reads } = counted({
			session,
			addresses: ["K3STRL"],
			groups: [],
			stops: ["0SPREY"],
			wants: { id: "w-1", kind: "ask", summary: "a yes", at },
			heldAsks: [],
			events: [],
			trees: [{ key: "skiff", repo: "github:kestrel/skiff", branch: "main" }],
			landings: [],
			wanting: [],
			relayedFrom: "tern",
			state: "busy",
		});

		const read = presenceFrom(value);

		expect(read?.relayedFrom).toBe("tern");
		expect(read?.busy, "a stub's state says it is busy").toBe(true);
		expect(read?.trees).toEqual([
			{ key: "skiff", repo: "github:kestrel/skiff", branch: "main" },
		]);
		for (const key of [
			"stops",
			"wants",
			"heldAsks",
			"events",
			"trees",
			"landings",
			"wanting",
			"relayedFrom",
			"moving",
			"moveOff",
		]) {
			expect(reads(key), `reads of ${key}`).toBe(1);
		}
	});
});
