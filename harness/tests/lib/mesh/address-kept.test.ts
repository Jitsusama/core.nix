/**
 * A session's address is worked out once and kept: asked again it is
 * the same, and an id too long to keep is still answered.
 */

import { describe, expect, it } from "vitest";
import { sessionAddress } from "../../../lib/mesh/address.ts";

describe("a session's address asked more than once", () => {
	it("is the same at each ask", () => {
		const id = "01a2882d-e4c8-7467-985f-a972d8345aaa";

		const asked = [sessionAddress(id), sessionAddress(id), sessionAddress(id)];

		expect(asked).toEqual(["D8345AAA", "D8345AAA", "D8345AAA"]);
	});

	it("is each session's own, asked in turn", () => {
		const one = "01a241dc-8656-7569-947f-e5f377672744";
		const other = "01a205fd-bc62-74c4-a0ac-387a8855bd77";

		const asked = [one, other, one, other].map(sessionAddress);

		expect(asked).toEqual(["77672744", "8855BD77", "77672744", "8855BD77"]);
	});

	it("is worked out for an id too long to keep, the same at each ask", () => {
		const long = `${"kestrel-".repeat(40)}abcd-ef01`;

		expect([sessionAddress(long), sessionAddress(long)]).toEqual([
			"ABCDEF01",
			"ABCDEF01",
		]);
	});
});
