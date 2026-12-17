import { describe, expect, it } from "vitest";
import { levelAsked } from "../../../lib/roles/index.ts";

describe("the effort a start itself named", () => {
	it("reads the effort after the colon of the role", () => {
		expect(levelAsked(["--model", "role/find:low"]), "two words").toBe("low");
		expect(levelAsked(["--model=role/find:low"]), "joined").toBe("low");
	});

	it("takes --thinking over the role's own", () => {
		const argv = ["--model", "role/find:low", "--thinking", "high"];
		expect(levelAsked(argv)).toBe("high");
	});

	it("reads a flag's last saying, which is the one pi takes", () => {
		expect(
			levelAsked(["--thinking", "low", "--thinking=high"]),
			"--thinking twice",
		).toBe("high");
		expect(
			levelAsked(["--model", "role/find:low", "--model", "role/find"]),
			"--model twice, the last bare",
		).toBeUndefined();
	});

	it("reads none from a role named bare, so the table's stands", () => {
		expect(levelAsked(["--model", "role/find"]), "a bare role").toBeUndefined();
		expect(levelAsked([]), "no words").toBeUndefined();
	});

	it("reads none from a plain model's colon, which is no role's", () => {
		expect(levelAsked(["--model", "openai/astra:low"])).toBeUndefined();
	});

	it("reads none from a word that is no effort", () => {
		expect(levelAsked(["--thinking", "hardest"])).toBeUndefined();
	});

	it("reads nothing of the words after the options end", () => {
		expect(levelAsked(["--", "--thinking", "low"])).toBeUndefined();
	});
});
