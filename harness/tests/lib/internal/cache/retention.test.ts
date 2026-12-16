import { describe, expect, it } from "vitest";
import { retentionWhereUnnamed } from "../../../../lib/internal/cache/retention.ts";

describe("the cache retention a session asks for", () => {
	it("is the hour where the environment names none", () => {
		expect(retentionWhereUnnamed({ HOME: "/home/someone" })).toBe("long");
	});

	it.each([
		["the hour", "long"],
		["five minutes", "short"],
		["a word pi doesn't know", "none"],
		["nothing after the name", ""],
	])("is the environment's own where it says %s", (_said, value) => {
		expect(
			retentionWhereUnnamed({ PI_CACHE_RETENTION: value }),
		).toBeUndefined();
	});
});
