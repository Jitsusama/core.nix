import { describe, expect, it } from "vitest";
import { unnamedRole } from "../../../lib/roles/index.ts";

const USUAL = "anthropic/claude-opus-5-5";

describe("a role the agent names for a fleet or a round", () => {
	it("is refused where the person's words hold only its id, an everyday word", () => {
		for (const said of [
			"find out why the build is red",
			"finding the cause matters",
			"what role finds this",
			"try prole/find or role/finder",
			"see roles/role/find-me",
		]) {
			expect(unnamedRole("role/find", USUAL, [said]), said).toContain(
				"role/find is refused",
			);
		}
	});

	it("runs where the person named it by its whole word", () => {
		for (const said of [
			"run two on role/find",
			"Use Role/Find.",
			"start it as `role/find:low`",
			"(role/find)",
		]) {
			expect(unnamedRole("role/find", USUAL, [said]), said).toBeUndefined();
		}
		expect(
			unnamedRole("role/find:low", USUAL, ["go on role/find"]),
			"named with an effort",
		).toBeUndefined();
	});

	it("runs where the session's starter carried it as one the person named", () => {
		expect(
			unnamedRole("role/find", USUAL, [], [{ model: "role/find" }]),
		).toBeUndefined();
		expect(
			unnamedRole("role/find", USUAL, [], [{ model: "role/build" }]),
			"another role carried",
		).toContain("refused");
	});

	it("runs where it is the usual model, or nothing is usual", () => {
		expect(unnamedRole("role/find", "role/find", [])).toBeUndefined();
		expect(unnamedRole("role/find", undefined, [])).toBeUndefined();
	});

	it("says nothing of a model that is no role", () => {
		expect(unnamedRole("openai/find", USUAL, ["find it"])).toBeUndefined();
		expect(unnamedRole("find", USUAL, ["find it"])).toBeUndefined();
	});
});
