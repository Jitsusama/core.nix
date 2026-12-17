/**
 * The fence says which variables it goes by for a command: those it
 * leaves out, those the gateway's key goes under, its homes, and those
 * its line or its GitHub door sets. What a machine's config has it
 * hand a command is handed under none of them, and a config that names
 * one for its change host's token is not read.
 */

import { describe, expect, it } from "vitest";
import { fenceGoesBy } from "../../../../lib/internal/fence/fence-command.ts";
import { OWN_KEY_VARIABLES } from "../../../../lib/internal/fence/fence-gateway-key.ts";
import { GITHUB_DOOR_SETS } from "../../../../lib/internal/fence/fence-github.ts";
import { settledHostToken } from "../../../../lib/internal/workplace/change-host-token.ts";

/** What a config settles that hands a token and a host under `variables`. */
const settledWith = (variables: { token: string; host: string }) =>
	settledHostToken({
		ok: true,
		path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
		config: {
			version: 1,
			sections: {
				workplace: { changeHostToken: { command: ["skiff"], variables } },
			},
		},
	});

describe("the variables the fence goes by", () => {
	it("are the ones it leaves out, each by its name or by how it opens", () => {
		for (const name of [
			"WAYLAND_DISPLAY",
			"SSH_AUTH_SOCK",
			"NIX_REMOTE",
			"GOOGLE_OAUTH_ACCESS_TOKEN",
			"GOOGLE_APPLICATION_CREDENTIALS",
			"CLOUDSDK_AUTH_ACCESS_TOKEN",
			"CLOUDSDK_CONFIG",
			"CLOUDSDK_ANYTHING_AT_ALL",
			"MYCELIUM_WORKER_SOCKET",
		]) {
			expect(fenceGoesBy(name), name).toBe(true);
		}
	});

	it("are the ones its line and its GitHub door set", () => {
		for (const name of [
			"PATH",
			"GIT_OPTIONAL_LOCKS",
			"PI_SANDBOXED_COMMAND",
			"GH_TOKEN",
			"DEV_GITHUB_TOKEN",
			"HTTPS_PROXY",
			"SSL_CERT_FILE",
			...GITHUB_DOOR_SETS,
		]) {
			expect(fenceGoesBy(name), name).toBe(true);
		}
	});

	it("are the ones the gateway's key goes under, the harness's own and a machine's", () => {
		for (const name of OWN_KEY_VARIABLES) {
			expect(fenceGoesBy(name), name).toBe(true);
		}
		const fence = { withheld: ["TIDE_GATEWAY_TOKEN"] };
		expect(fenceGoesBy("TIDE_GATEWAY_TOKEN", fence), "a machine's").toBe(true);
		expect(fenceGoesBy("TIDE_GATEWAY_TOKEN"), "told of none").toBe(false);
	});

	it("are its homes, by their variables", () => {
		const fence = { homes: [["TIDE_HOME", "/home/p/.cache/tide"]] as const };
		expect(fenceGoesBy("TIDE_HOME", fence), "a home").toBe(true);
		expect(fenceGoesBy("TIDE_HOME"), "told of none").toBe(false);
	});

	it("are no others", () => {
		for (const name of [
			"TIDE_TOKEN",
			"TIDE_HOST",
			"CLOUD",
			"GOOGLE",
			"EDITOR",
		]) {
			expect(fenceGoesBy(name), name).toBe(false);
		}
	});
});

describe("a config's names for a change host's token", () => {
	it("are unread where either is one the fence goes by", () => {
		const taken = [
			"GOOGLE_OAUTH_ACCESS_TOKEN",
			"CLOUDSDK_AUTH_ACCESS_TOKEN",
			"DEV_GITHUB_TOKEN",
			"GH_TOKEN",
			...GITHUB_DOOR_SETS.filter((name) => name.endsWith("_TOKEN")),
			...OWN_KEY_VARIABLES.filter((name) => name.endsWith("_TOKEN")),
		];
		for (const token of taken) {
			expect(settledWith({ token, host: "TIDE_HOST" }), token).toEqual({
				unread: "shape",
			});
		}
		expect(
			settledWith({ token: "TIDE_TOKEN", host: "CLOUDSDK_HOST" }),
			"a host's name",
		).toEqual({ unread: "shape" });
		expect(settledWith({ token: "TIDE_TOKEN", host: "TIDE_HOST" })).toEqual({
			value: {
				command: ["skiff"],
				variables: { token: "TIDE_TOKEN", host: "TIDE_HOST" },
			},
		});
	});
});
