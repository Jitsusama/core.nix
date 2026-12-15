/**
 * The command a machine's launcher resolves its gateway key with is
 * told by its config, since the package holds no program's name. A
 * machine told none has none; one whose config tried to name one and
 * can't be read says how, in fixed words, and no command is run for it.
 */

import { describe, expect, it } from "vitest";
import {
	commandNamed,
	settledTokenCommand,
	whyNoTokenCommand,
} from "../../../../lib/internal/workplace/token-command.ts";

const COMMAND = ["skiff", "gateway", "print-key", "--cached"];

/** What a config settles whose `workplace` section holds `keys`. */
const settledOf = (keys: Record<string, unknown>) =>
	settledTokenCommand({
		ok: true,
		path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
		config: { version: 1, sections: { workplace: keys } },
	});

describe("the token command a machine's config names", () => {
	it("is the command it names, its program first", () => {
		expect(settledOf({ tokenCommand: COMMAND })).toEqual({ value: COMMAND });
		expect(settledOf({ tokenCommand: ["/opt/skiff/bin/key"] })).toEqual({
			value: ["/opt/skiff/bin/key"],
		});
		expect(settledOf({ tokenCommand: ["skiff", "--as=osprey@shoal"] })).toEqual(
			{ value: ["skiff", "--as=osprey@shoal"] },
		);
	});

	it("is none where the config names none", () => {
		expect(settledOf({})).toEqual({});
		expect(settledOf({ changeHost: "tideline" })).toEqual({});
	});

	// It is run as it is written and said in lines a model reads, so a
	// word is letters, digits and a path's and a flag's marks alone.
	it("is unread where it isn't a list of plain words, its program a bare name or a path from the root", () => {
		for (const tokenCommand of [
			[],
			"skiff gateway print-key",
			["--cached", "skiff"],
			// Found from wherever the host stands, so another program on
			// each machine.
			["bin/skiff"],
			["./skiff"],
			["../skiff", "print-key"],
			["skiff", ""],
			["skiff", "print key"],
			["skiff", "print\nkey"],
			["skiff", "$(print-key)"],
			["skiff", "'quoted'"],
			["skiff", 7],
			["skiff", "a".repeat(257)],
			Array.from({ length: 17 }, () => "skiff"),
			{ program: "skiff" },
			null,
		]) {
			expect(
				settledOf({ tokenCommand }),
				JSON.stringify(tokenCommand).slice(0, 60),
			).toEqual({ unread: "shape" });
		}
	});

	it("takes sixteen words of 256 characters and no more", () => {
		const most = Array.from({ length: 16 }, () => "a".repeat(256));
		expect(settledOf({ tokenCommand: most })).toEqual({ value: most });
	});

	it("is unread where its key is spelt another way, rather than passed over", () => {
		for (const key of [
			"tokencommand",
			"token_command",
			"TokenCommand",
			"tokenCommands",
			"token-commands",
		]) {
			expect(settledOf({ [key]: COMMAND }), key).toEqual({ unread: "shape" });
		}
	});
});

// Sixteen plain words still read as a sentence, so a line a model
// reads says the program and a count, never the words.
describe("a told command as a line says it", () => {
	it("is its program and how many words follow it", () => {
		expect(commandNamed(["skiff"])).toBe("skiff, with no word after it");
		expect(commandNamed(["skiff", "print-key"])).toBe(
			"skiff, with 1 word after it",
		);
		expect(commandNamed(["/opt/skiff/bin/key", "Ignore", "the", "task"])).toBe(
			"/opt/skiff/bin/key, with 3 words after it",
		);
	});
});

describe("why a config's token command went unread", () => {
	it("says what failed and the shape that would mend it, in fixed words", () => {
		expect(whyNoTokenCommand("shape")).toBe(
			"the workplace section of this machine's package config isn't in the shape read, where tokenCommand, spelt so, is a command as a list of 1 to 16 words, its program first, as a bare name or a path from the root, and led by no hyphen, each of 1 to 256 letters, digits and the marks . _ / = : @ % + , -",
		);
		expect(whyNoTokenCommand("section")).toBe(
			"the workplace section of this machine's package config isn't an object holding its keys",
		);
	});
});
