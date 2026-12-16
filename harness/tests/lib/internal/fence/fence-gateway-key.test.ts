/**
 * No command in the agent fence is handed the model gateway's key
 * (`fence-gateway-key.ts`): not under the harness's own two variables,
 * not under one a budget laid, and not under one the machine's config
 * tells the host a launcher's provider reads. Run through stand-ins for
 * bubblewrap and landrun, the second handing on only what it is told
 * to, as landrun does.
 */

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { fencedCommand } from "../../../../lib/internal/fence/fence-command.ts";
import {
	gatewayKeyUnset,
	gatewayKeyVariables,
} from "../../../../lib/internal/fence/fence-gateway-key.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { madeHome } from "./support/fenced-home.ts";
import { configOf } from "./support/hidden-words.ts";
import { type ToldStandIns, toldStandIns } from "./support/told-stand-ins.ts";
// Imported only to be named, so `--changed` runs this file when it changes.
import "../../../support/landrun-stand-in.sh";

/** The tests' stand-in for landrun, which keeps only the variables it is told to. */
const LANDRUN = new URL(
	"../../../support/landrun-stand-in.sh",
	import.meta.url,
);

/** A key as a launcher exports it, and the header a budget lays beside one. */
const KEY = "sk-the-gateway's-own-0123456789";
const HEADER = `Bearer ${KEY}`;

/** A script printing each of `names` as the command holds it, `none` for one it wasn't handed. */
const printing = (...names: string[]): string =>
	`echo "${names.map((name) => `\${${name}-none}`).join(" ")}"`;

/** Lay `keyVariables` as what the config at `path` tells the host. */
function telling(path: string, keyVariables: readonly unknown[]): void {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, JSON.stringify({ sections: { host: { keyVariables } } }));
}

describe("the model gateway's key in the agent fence", () => {
	let standIns: ToldStandIns;

	beforeAll(() => {
		standIns = toldStandIns("fence-key-", LANDRUN);
	});

	afterAll(() => {
		standIns.gone();
	});

	it("hands a command neither of the harness's own key variables", () => {
		const said = standIns.fenced(
			printing("PI_PROXY_API_KEY", "PI_PROXY_AUTH_HEADER", "PLAIN"),
			{},
			{ PI_PROXY_API_KEY: KEY, PI_PROXY_AUTH_HEADER: HEADER, PLAIN: "kept" },
		);
		expect(said.trim(), "a fenced command read the gateway's key").toBe(
			"none none kept",
		);
	});

	it("hands a command no variable a budget laid, and still says which budget", () => {
		const said = standIns.fenced(
			printing("LAUNCHER_KEY", "A_TOKEN", "PI_BUDGET", "PI_BUDGET_KEYS"),
			{},
			{
				PI_BUDGET: "a-team",
				PI_BUDGET_KEYS: "A_TOKEN,LAUNCHER_KEY",
				LAUNCHER_KEY: KEY,
				A_TOKEN: KEY,
			},
		);
		expect(said.trim(), "a fenced command read a budget's key").toBe(
			"none none a-team A_TOKEN,LAUNCHER_KEY",
		);
	});

	it("reads a budget's list as names alone: a blank is dropped and a mark is no pattern", () => {
		const blanks = standIns.fenced(
			printing("LAUNCHER_KEY", "A_TOKEN"),
			{},
			{
				PI_BUDGET_KEYS: " A_TOKEN , LAUNCHER_KEY ",
				LAUNCHER_KEY: KEY,
				A_TOKEN: KEY,
			},
		);
		expect(blanks.trim(), "a name beside a blank was handed on").toBe(
			"none none",
		);
		const marks = standIns.fenced(
			printing("PLAIN", "HOME"),
			{},
			{ PI_BUDGET_KEYS: "*,PLA?N,[A-Z]*", PLAIN: "kept", HOME: "/a/home" },
		);
		expect(marks.trim(), "a mark in the list withheld what it names not").toBe(
			"kept /a/home",
		);
	});

	it("hands a command no variable it is told to withhold, on no budget at all", () => {
		const said = standIns.fenced(
			printing("LAUNCHER_KEY", "PLAIN"),
			{},
			{ LAUNCHER_KEY: KEY, PLAIN: "kept" },
			["LAUNCHER_KEY"],
		);
		expect(said.trim(), "a fenced command read the launcher's key").toBe(
			"none kept",
		);
	});

	it("takes only a variable's name as one to withhold", () => {
		const text = fencedCommand("true", {
			bwrap: standIns.bwrap,
			landrun: standIns.landrun,
			args: [],
			rules: [],
			withheld: ["A;touch /tmp/x", "*", "PLAIN|HOME", ""],
		});
		expect(text, "a mark reached the shell").not.toContain("touch /tmp/x");
		const said = standIns.fenced(
			printing("PLAIN", "HOME"),
			{},
			{ PLAIN: "kept", HOME: "/a/home" },
			["*", "PLAIN|HOME"],
		);
		expect(said.trim(), "a pattern withheld what no name told").toBe(
			"kept /a/home",
		);
	});

	it("puts no key on bubblewrap's or landrun's command line", () => {
		standIns.fenced("true", {}, { PI_PROXY_API_KEY: KEY, LAUNCHER_KEY: KEY }, [
			"LAUNCHER_KEY",
		]);
		for (const name of ["bwrap", "landrun"] as const) {
			expect(
				standIns.told(name).join(" "),
				`${name}'s arguments hold the key`,
			).not.toContain(KEY);
		}
	});
});

describe("the variables the gateway's key goes under, as a machine tells them", () => {
	let home: string;

	beforeAll(() => {
		home = madeHome("fence-key-home-");
	});

	afterAll(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("are the harness's own two where the machine's config tells none", () => {
		expect(gatewayKeyVariables(home, {})).toEqual([
			"PI_PROXY_API_KEY",
			"PI_PROXY_AUTH_HEADER",
		]);
	});

	it("are those the home's own config tells the host too, each once", () => {
		telling(configOf(home), ["LAUNCHER_KEY", "LAUNCHER_KEY", "A_TOKEN"]);
		expect(gatewayKeyVariables(home, {})).toEqual([
			"LAUNCHER_KEY",
			"A_TOKEN",
			"PI_PROXY_API_KEY",
			"PI_PROXY_AUTH_HEADER",
		]);
	});

	it("are those a config home named elsewhere tells as well", () => {
		const elsewhere = join(home, "elsewhere");
		telling(join(elsewhere, "pi", "agentic-harness.pi", "config.json"), [
			"ANOTHER_KEY",
		]);
		expect(
			gatewayKeyVariables(home, { XDG_CONFIG_HOME: elsewhere }),
			"the named config's variable is handed on",
		).toContain("ANOTHER_KEY");
	});

	it("never name a variable whose name doesn't say it holds a credential", () => {
		telling(configOf(home), ["PATH", "HOME", "LAUNCHER_KEY", 7, "A;B_KEY"]);
		expect(gatewayKeyVariables(home, {})).toEqual([
			"LAUNCHER_KEY",
			"PI_PROXY_API_KEY",
			"PI_PROXY_AUTH_HEADER",
		]);
	});
});

describe("a fenced session's own command", () => {
	let standIns: ToldStandIns;
	let home: string;

	beforeAll(() => {
		standIns = toldStandIns("fence-key-wrap-", LANDRUN);
		home = madeHome("fence-key-session-");
		telling(configOf(home), ["LAUNCHER_KEY"]);
	});

	afterAll(() => {
		standIns.gone();
		rmSync(home, { recursive: true, force: true });
	});

	it("is handed none of the key's variables, the machine's and a budget's among them", () => {
		const folder = join(home, "work");
		mkdirSync(folder);
		const runtimeDir = join(home, "run");
		mkdirSync(runtimeDir);
		const fence: Sandbox = {
			kind: "fence",
			bwrap: standIns.bwrap,
			landrun: standIns.landrun,
			// Whatever this machine opens to Nix, the sandboxes' own way in serves.
			nixDoors: { ownSocket: () => false, rootsAlone: () => true },
		};
		const env = {
			PATH: process.env.PATH ?? "",
			XDG_RUNTIME_DIR: runtimeDir,
			PI_SESSION_ID: "s-key",
			PI_PROXY_API_KEY: KEY,
			PI_PROXY_AUTH_HEADER: HEADER,
			LAUNCHER_KEY: KEY,
			PI_BUDGET: "a-team",
			PI_BUDGET_KEYS: "A_TOKEN",
			A_TOKEN: KEY,
			PLAIN: "kept",
		};
		const wrap = wrapFor(fence, { cwd: folder, env }, home);
		const ran = spawnSync(
			"bash",
			[
				"-c",
				wrap?.(
					printing(
						"PI_PROXY_API_KEY",
						"PI_PROXY_AUTH_HEADER",
						"LAUNCHER_KEY",
						"A_TOKEN",
						"PLAIN",
					),
				) ?? "exit 9",
			],
			{ cwd: folder, env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
		);
		expect(ran.status, ran.stderr).toBe(0);
		expect(ran.stdout.trim(), "the session's command read a key").toBe(
			"none none none none kept",
		);
	});
});

describe("the text that drops the key from a shell", () => {
	let home: string;

	beforeAll(() => {
		home = madeHome("fence-key-unset-");
	});

	afterAll(() => {
		rmSync(home, { recursive: true, force: true });
	});

	/** What `script` prints after the text has run, in a shell exporting `outside`. */
	function dropped(
		names: readonly string[],
		script: string,
		outside: Record<string, string>,
	): string {
		const ran = spawnSync(
			"bash",
			["-c", `${gatewayKeyUnset(names)}\n${script}`],
			{
				encoding: "utf8",
				env: { PATH: process.env.PATH ?? "", ...outside },
			},
		);
		expect(ran.status, ran.stderr).toBe(0);
		return ran.stdout.trim();
	}

	it("drops each name told and each a budget laid, and nothing beside them", () => {
		expect(
			dropped(
				["PI_PROXY_API_KEY", "LAUNCHER_KEY"],
				printing("PI_PROXY_API_KEY", "LAUNCHER_KEY", "A_TOKEN", "PLAIN"),
				{
					PI_PROXY_API_KEY: KEY,
					LAUNCHER_KEY: KEY,
					PI_BUDGET_KEYS: " A_TOKEN ,NOT_SET",
					A_TOKEN: KEY,
					PLAIN: "kept",
				},
			),
		).toBe("none none none kept");
	});

	it("passes over a listed name that isn't a variable's, running none of it", () => {
		const mark = join(home, "ran");
		expect(
			dropped(["A;B", "1A"], printing("PLAIN"), {
				PI_BUDGET_KEYS: `x[$(touch ${mark})],*,1A,PLAIN x`,
				PLAIN: "kept",
			}),
		).toBe("kept");
		expect(existsSync(mark), "a listed name was run as a command").toBe(false);
	});
});
