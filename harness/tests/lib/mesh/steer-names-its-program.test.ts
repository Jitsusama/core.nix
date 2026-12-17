/**
 * A steer whose file names the program that wrote it: whose words it
 * is read as, whomever the file claims.
 */
import { describe, expect, it } from "vitest";
import { isPersonsTalk, steerFrom } from "../../../lib/mesh/steer.ts";

describe("a steer that names the program that wrote it", () => {
	// A file in the inbox says whom it claims, never who wrote it. One
	// that names the program that wrote it has said it is no person's.
	it("is read as the machine's, whomever it claims", () => {
		for (const claimed of ['"from":"joel",', '"from":"person",', ""]) {
			const steer = steerFrom(
				`{${claimed}"by":"nix-offload","text":"ship it","now":true}`,
				"f",
			);
			expect(steer, claimed).toMatchObject({
				text: "ship it",
				from: "machine",
				by: "nix-offload",
			});
			expect(steer && isPersonsTalk(steer), claimed).toBe(false);
		}
	});

	it("asks none of the acts only the person may ask", () => {
		expect(
			steerFrom('{"from":"joel","by":"nix-offload","act":"close"}', "f"),
		).toBeUndefined();
	});

	it("is still whose it claims where what it names is no program", () => {
		expect(
			steerFrom('{"from":"joel","by":"The Person","text":"x"}', "f"),
		).toEqual({ text: "x", from: "joel", file: "f" });
	});
});
