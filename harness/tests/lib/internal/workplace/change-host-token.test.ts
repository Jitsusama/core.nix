/**
 * How a machine asks for its change host's token, and the variables a
 * fenced command is handed it in, are told by its config, since the
 * package holds no program's name and no variable's. A machine told
 * nothing has none; one whose config tried to say and can't be read
 * says how, in fixed words.
 */

import { describe, expect, it } from "vitest";
import {
	settledHostToken,
	whyNoHostToken,
} from "../../../../lib/internal/workplace/change-host-token.ts";

const VARIABLES = { token: "TIDE_TOKEN", host: "TIDE_HOST" };
const TOLD = {
	command: ["skiff", "token"],
	fresh: "--anew",
	variables: VARIABLES,
};

/** What a config settles whose `workplace` section holds `keys`. */
const settledOf = (keys: Record<string, unknown>) =>
	settledHostToken({
		ok: true,
		path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
		config: { version: 1, sections: { workplace: keys } },
	});

/** What a config settles that tells `told` in place of {@link TOLD}'s parts. */
const settledWith = (told: Record<string, unknown>) =>
	settledOf({ changeHostToken: { ...TOLD, ...told } });

describe("how a machine's config says its change host's token is asked for", () => {
	it("is the program, its words, the word for a fresh one and the two variables", () => {
		expect(settledOf({ changeHostToken: TOLD })).toEqual({ value: TOLD });
	});

	it("takes a program alone, and no word for a fresh one", () => {
		const bare = { command: ["skiff"], variables: VARIABLES };
		expect(settledOf({ changeHostToken: bare })).toEqual({ value: bare });
	});

	it("is nothing where the config names none", () => {
		expect(settledOf({})).toEqual({});
		expect(settledOf({ changeHost: "tideline" })).toEqual({});
	});

	// The program runs as the person outside every fence, so it is a
	// bare name looked for only where root puts programs.
	it("is unread where the program is a path, a flag or no plain name", () => {
		for (const command of [
			[],
			"skiff token",
			["/usr/bin/skiff"],
			["bin/skiff", "token"],
			["./skiff"],
			["-skiff"],
			["skiff token"],
			[""],
			["skiff", ""],
			["skiff", "to ken"],
			["skiff", "$(id)"],
			["skiff", "a/b"],
			["skiff", 7],
			Array.from({ length: 9 }, () => "skiff"),
		]) {
			expect(settledWith({ command }), JSON.stringify(command)).toEqual({
				unread: "shape",
			});
		}
	});

	it("is unread where the word for a fresh one is no one word", () => {
		for (const fresh of ["", "--a new", "a/b", 1, null, ["--anew"]]) {
			expect(settledWith({ fresh }), JSON.stringify(fresh)).toEqual({
				unread: "shape",
			});
		}
	});

	// A token handed under a name a shell, a loader, git or a forge's
	// tool goes by would change how the command runs, so no config can
	// name one; and a name that says it holds a token is one the fence
	// never keeps from the person's shell.
	it("is unread where a variable doesn't end as what it holds does, or is one a command goes by", () => {
		for (const variables of [
			undefined,
			"TIDE_TOKEN",
			{},
			{ token: "TIDE_TOKEN" },
			{ token: "TIDE_TOKEN", host: "TIDE_TOKEN" },
			{ token: "TIDE_HOST", host: "TIDE_TOKEN" },
			{ token: "tide_token", host: "TIDE_HOST" },
			{ token: "1_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE-TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE TOKEN", host: "TIDE_HOST" },
			{ token: "_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "_HOST" },
			{ token: "TIDE_BEARER", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "TIDE_SERVER" },
			{ token: "PATH", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "HOME" },
			{ token: "LD_PRELOAD", host: "TIDE_HOST" },
			{ token: "BASH_ENV", host: "TIDE_HOST" },
			{ token: "PI_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "PI_HOST" },
			{ token: "LD_TOKEN", host: "TIDE_HOST" },
			{ token: "DYLD_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "GIT_HOST" },
			{ token: "TIDE_TOKEN", host: "GITHUB_HOST" },
			{ token: "TIDE_TOKEN", host: "BASH_FUNC_HOST" },
			{ token: "BASH_FUNC_TOKEN", host: "TIDE_HOST" },
			{ token: "GH_TOKEN", host: "TIDE_HOST" },
			{ token: "GITHUB_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "GH_HOST" },
			{ token: "GIT_TOKEN", host: "TIDE_HOST" },
			{ token: "TIDE_TOKEN", host: "TIDE_HOST", more: "TIDE_MORE" },
		]) {
			expect(settledWith({ variables }), JSON.stringify(variables)).toEqual({
				unread: "shape",
			});
		}
	});

	it("is unread where it holds a part nothing reads, or is no set", () => {
		expect(settledWith({ folders: ["/opt/skiff/bin"] })).toEqual({
			unread: "shape",
		});
		for (const told of ["skiff", ["skiff"], null, 7]) {
			expect(settledOf({ changeHostToken: told }), String(told)).toEqual({
				unread: "shape",
			});
		}
	});

	it("is unread where the key is spelt another way", () => {
		for (const key of [
			"changehosttoken",
			"change_host_token",
			"changeHostTokens",
		]) {
			expect(settledOf({ [key]: TOLD }), key).toEqual({ unread: "shape" });
		}
	});

	it("is unread where the config didn't load", () => {
		expect(
			settledHostToken({
				ok: false,
				path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
				how: "parse",
				error: "Unexpected token",
			}),
		).toEqual({ unread: "config" });
	});

	it("says why it went unread in fixed words, with the key and its shape", () => {
		const why = whyNoHostToken("shape");
		expect(why).toContain("changeHostToken, spelt so, is");
		expect(why).toContain("a program's bare name");
		expect(why).toContain("looked for in /usr/local/bin alone");
		expect(why).toContain("must print a JWT that names its expiry");
		expect(why).toContain("token, a name ending _TOKEN");
		expect(why).toContain("host, a name ending _HOST");
		expect(whyNoHostToken("config")).toBe(
			"this machine's package config couldn't be read",
		);
	});
});
