import { describe, expect, it } from "vitest";
import {
	asCarriedEnvironment,
	carriedEnvironment,
	leftBehind,
} from "../../../../lib/internal/session/carried-environment.ts";
import { holderCommand } from "../../../../lib/internal/session/park.ts";
import { asksNoScreen } from "../../../../lib/internal/session/screen-variable.ts";

describe("the environment a session carries back", () => {
	it("keeps the fence's and the spawner's settings, and nothing else", () => {
		expect(
			carriedEnvironment({
				PI_SANDBOX: "fence",
				PI_SPAWNER: "on",
				HOME: "/home/me",
			}),
		).toEqual({ PI_SANDBOX: "fence", PI_SPAWNER: "on" });
	});

	// 16 December: a session started with no screen of pi's comes back
	// from a park, a restart or a move with none, as it was started.
	it("keeps that a session has no screen of pi's", () => {
		expect(carriedEnvironment({ PI_SCREEN: "none", TERM: "xterm" })).toEqual({
			PI_SCREEN: "none",
		});
		expect(asCarriedEnvironment({ PI_SCREEN: "none" })).toEqual({
			PI_SCREEN: "none",
		});
		expect(asksNoScreen({ PI_SCREEN: "none" }), "none says so").toBe(true);
		for (const other of [{}, { PI_SCREEN: "" }, { PI_SCREEN: "pi" }])
			expect(asksNoScreen(other), JSON.stringify(other)).toBe(false);
	});

	it("is nothing for a session started without either", () => {
		expect(carriedEnvironment({ HOME: "/home/me" })).toBeUndefined();
		expect(carriedEnvironment({ PI_SANDBOX: "" })).toBeUndefined();
	});

	it("leaves behind a value that isn't a plain word", () => {
		// The launcher puts these in a command line, so a value that could
		// say more than a setting never reaches it.
		expect(
			carriedEnvironment({ PI_SANDBOX: "fence; rm -rf ~", PI_SPAWNER: "on" }),
		).toEqual({ PI_SPAWNER: "on" });
	});

	it("names the variable a hand-over would leave behind, and none set to nothing", () => {
		expect(
			leftBehind({ PI_SPAWNER: "on", PI_SANDBOX: "fence; rm -rf ~" }),
		).toBe("PI_SANDBOX");
		expect(leftBehind({ PI_SANDBOX: "", PI_SPAWNER: "on" })).toBeUndefined();
		expect(leftBehind({ HOME: "/home/a b" })).toBeUndefined();
	});

	it("reads back only the carried variables, each a plain word", () => {
		expect(asCarriedEnvironment({ PI_SANDBOX: "fence" })).toEqual({
			PI_SANDBOX: "fence",
		});
		for (const stored of [
			{ PATH: "/bin" },
			{ PI_SANDBOX: "a b" },
			{ PI_SANDBOX: 1 },
			{},
			["PI_SANDBOX=fence"],
			"PI_SANDBOX=fence",
			null,
		]) {
			expect(asCarriedEnvironment(stored), JSON.stringify(stored)).toBe(
				undefined,
			);
		}
	});

	it("puts a holder's restart behind env with them", () => {
		expect(
			holderCommand("/s.jsonl", [], { PI_SANDBOX: "fence", PI_SPAWNER: "on" }),
		).toEqual([
			"env",
			"PI_SANDBOX=fence",
			"PI_SPAWNER=on",
			"pi",
			"--session",
			"/s.jsonl",
		]);
		expect(holderCommand("/s.jsonl", [], {})).toEqual([
			"pi",
			"--session",
			"/s.jsonl",
		]);
	});
});
