import { describe, expect, it } from "vitest";
import { blockIfUnsupported } from "../../../lib/guardian/enforce.ts";

describe("blockIfUnsupported", () => {
	it("allows a command in a supported shape", () => {
		expect(blockIfUnsupported("git commit -m x")).toBeUndefined();
	});

	it("blocks a command wrapped in command substitution", () => {
		const result = blockIfUnsupported("x=$(git commit -m x)");

		expect(result).toBeDefined();
		expect(result).toMatchObject({ block: true });
		expect(result && "reason" in result && result.reason).toMatch(
			/substitution|simple form|shape/i,
		);
	});

	it("says which guard refuses it, what it holds and the short way on", () => {
		const result = blockIfUnsupported("x=$(git commit -m x)", () => ({
			guard: "commit",
			holds: "`git commit`",
		}));

		expect(result?.reason).toContain(
			"inside it. The commit guard holds `git commit`. Reissue it in a simple form",
		);
		expect(result?.reason).toMatch(
			/so it can be reviewed\. What the guard holds, given a call of its own, leaves the rest to run as it is written\.$/,
		);
	});

	it("never asks who refuses a shape it allows", () => {
		let asked = false;
		const result = blockIfUnsupported("git commit -m x", () => {
			asked = true;
			return {};
		});

		expect(result).toBeUndefined();
		expect(asked, "whether the guard was asked what it holds").toBe(false);
	});
});
