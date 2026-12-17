/**
 * No command in the agent fence is handed the model gateway's key
 * (`fence-gateway-key.ts`): not under the harness's own two variables,
 * not under a key a budget laid, and not under one the machine's
 * config tells the host a launcher's provider reads; nor is bubblewrap
 * or landrun started holding it. Run through stand-ins for the two,
 * landrun's handing on only what it is told to, as landrun does.
 */

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
} from "vitest";
import { fencedCommand } from "../../../../lib/internal/fence/fence-command.ts";
import {
	gatewayKeyUnset,
	gatewayKeyVariables,
} from "../../../../lib/internal/fence/fence-gateway-key.ts";
import { machineHidden } from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	type FenceRunAsk,
	fenceRunText,
} from "../../../../lib/internal/fence/fence-run.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { namesACredential } from "../../../../lib/internal/secrets/secrets.ts";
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

	it("hands a command no key a budget laid, and hands on what else it laid and which budget", () => {
		const said = standIns.fenced(
			printing(
				"LAUNCHER_KEY",
				"A_TOKEN",
				"A_REGION",
				"TOKEN",
				"PI_BUDGET",
				"PI_BUDGET_KEYS",
			),
			{},
			{
				PI_BUDGET: "a-team",
				PI_BUDGET_KEYS: "A_TOKEN,LAUNCHER_KEY,A_REGION",
				LAUNCHER_KEY: KEY,
				A_TOKEN: KEY,
				// Laid, and no credential by its name.
				A_REGION: "kept",
				// A credential by its name and part of one laid, but not laid.
				TOKEN: "kept",
			},
		);
		expect(said.trim(), "a fenced command read a budget's key").toBe(
			"none none kept kept a-team A_TOKEN,LAUNCHER_KEY,A_REGION",
		);
	});

	it("reads a budget's list as names alone: a blank is dropped and a mark is no pattern", () => {
		const blanks = standIns.fenced(
			printing("LAUNCHER_KEY", "A_TOKEN"),
			{},
			{
				PI_BUDGET_KEYS: " A_TOKEN\t, LAUNCHER_KEY ",
				LAUNCHER_KEY: KEY,
				A_TOKEN: KEY,
			},
		);
		expect(blanks.trim(), "a name beside a blank was handed on").toBe(
			"none none",
		);
		const marks = standIns.fenced(
			printing("A_TOKEN", "B_KEY"),
			{},
			{ PI_BUDGET_KEYS: "*,A_TOKE?,[A-Z]*", A_TOKEN: "kept", B_KEY: "kept" },
		);
		expect(marks.trim(), "a mark in the list withheld what it names not").toBe(
			"kept kept",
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

	it("names no key variable to landrun, and starts neither program holding the key", () => {
		standIns.fenced(
			"true",
			{},
			{
				PI_PROXY_API_KEY: KEY,
				LAUNCHER_KEY: KEY,
				PI_BUDGET_KEYS: "A_TOKEN",
				A_TOKEN: KEY,
				PLAIN: "kept",
			},
			["LAUNCHER_KEY"],
		);
		const named = standIns.told("landrun");
		expect(named, "a plain variable is named to landrun").toContain("PLAIN");
		for (const name of ["PI_PROXY_API_KEY", "LAUNCHER_KEY", "A_TOKEN"]) {
			expect(named, `${name} is named to landrun`).not.toContain(name);
		}
		for (const program of ["bwrap", "landrun"] as const) {
			expect(
				standIns.held(program),
				`${program} was started with the key in its environment`,
			).not.toContain(KEY);
			expect(
				standIns.told(program).join(" "),
				`${program}'s arguments hold the key`,
			).not.toContain(KEY);
		}
	});

	it("leaves the shell that runs on after the command its own variables", () => {
		const text = fencedCommand("true", {
			bwrap: standIns.bwrap,
			landrun: standIns.landrun,
			args: [],
			rules: [],
		});
		const ran = spawnSync(
			"bash",
			["-c", `${text}\n${printing("PI_PROXY_API_KEY", "A_TOKEN")}`],
			{
				encoding: "utf8",
				env: {
					PATH: process.env.PATH ?? "",
					PI_PROXY_API_KEY: "its-own",
					PI_BUDGET_KEYS: "A_TOKEN",
					A_TOKEN: "laid",
				},
			},
		);
		expect(ran.status, ran.stderr).toBe(0);
		expect(ran.stdout.trim(), "the shell after the command").toBe(
			"its-own laid",
		);
	});
});

describe("the variables the gateway's key goes under, as a machine tells them", () => {
	let home: string;

	/** The harness's own two, which end every answer. */
	const OWN = ["PI_PROXY_API_KEY", "PI_PROXY_AUTH_HEADER"];

	/** The config a config home named `elsewhere` under `home` holds. */
	const elsewhereOf = (elsewhere: string) =>
		join(elsewhere, "pi", "agentic-harness.pi", "config.json");

	/**
	 * The variables, as a fence laid in `home` with `env` takes them:
	 * of the one reading that tells the machine's hidden rows.
	 */
	const keysOf = (env: NodeJS.ProcessEnv) => {
		const machine = machineHidden(home, { env });
		if ("refused" in machine) throw new Error(machine.refused);
		return gatewayKeyVariables(home, machine.keyVariables);
	};

	// A home for each case, so none reads what another laid or was told.
	beforeEach(() => {
		home = madeHome("fence-key-home-");
	});

	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("are the harness's own two where the machine's config tells none", () => {
		expect(keysOf({})).toEqual(OWN);
	});

	it("are those the home's own config tells the host too, each once", () => {
		telling(configOf(home), ["LAUNCHER_KEY", "LAUNCHER_KEY", "A_TOKEN"]);
		expect(keysOf({})).toEqual(["LAUNCHER_KEY", "A_TOKEN", ...OWN]);
	});

	it("are those a config home named elsewhere tells as well as the home's own", () => {
		const elsewhere = join(home, "elsewhere");
		telling(configOf(home), ["LAUNCHER_KEY"]);
		telling(elsewhereOf(elsewhere), ["ANOTHER_KEY"]);
		expect(keysOf({ XDG_CONFIG_HOME: elsewhere })).toEqual([
			"LAUNCHER_KEY",
			"ANOTHER_KEY",
			...OWN,
		]);
	});

	it("never name a variable the host wouldn't put the key under", () => {
		telling(configOf(home), [
			"PATH",
			"HOME",
			"LAUNCHER_KEY",
			7,
			"A;B_KEY",
			"PI_OWN_TOKEN",
		]);
		expect(keysOf({})).toEqual(["LAUNCHER_KEY", ...OWN]);
	});

	it("are the home's own and the harness's where the config home named elsewhere can't be read", () => {
		const elsewhere = join(home, "elsewhere");
		telling(configOf(home), ["LAUNCHER_KEY"]);
		mkdirSync(dirname(elsewhereOf(elsewhere)), { recursive: true });
		writeFileSync(elsewhereOf(elsewhere), "{");
		expect(keysOf({ XDG_CONFIG_HOME: elsewhere })).toEqual([
			"LAUNCHER_KEY",
			...OWN,
		]);
	});

	it("are told by no reading where the home's own config can't be read, since nothing fenced runs", () => {
		mkdirSync(dirname(configOf(home)), { recursive: true });
		writeFileSync(configOf(home), "{");
		const machine = machineHidden(home, { env: {} });
		expect("refused" in machine, JSON.stringify(machine)).toBe(true);
	});

	it("keep a name once told, though the config that told it is emptied or broken since", () => {
		const elsewhere = join(home, "elsewhere");
		const env = { XDG_CONFIG_HOME: elsewhere };
		telling(elsewhereOf(elsewhere), ["ANOTHER_KEY"]);
		expect(keysOf(env)).toEqual(["ANOTHER_KEY", ...OWN]);
		for (const written of ["{}", "{"]) {
			writeFileSync(elsewhereOf(elsewhere), written);
			expect(
				keysOf(env),
				`a config rewritten as ${written} took the name back`,
			).toEqual(["ANOTHER_KEY", ...OWN]);
		}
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

	/** The text of a run through `pi-fence` on a Mac, in a fence of `kind`. */
	const onMac = (kind: FenceRunAsk["kind"]): string => {
		const made = fenceRunText(
			{ kind, folder: join(home, "work"), words: ["true"] },
			{
				env: {},
				home,
				platform: "darwin",
				sandboxExec: "/usr/bin/sandbox-exec",
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		return made.text;
	};

	it("is run before sandbox-exec is started on a Mac, in the agent fence alone", () => {
		mkdirSync(join(home, "work"), { recursive: true });
		const dropped =
			/^unset SSH_AUTH_SOCK\nunset PI_PROXY_API_KEY PI_PROXY_AUTH_HEADER; [^\n]*\n'\/usr\/bin\/sandbox-exec' -p /;

		expect(onMac("fence"), "the agent fence's text").toMatch(dropped);
		expect(onMac("strict"), "strict's text").not.toContain("PI_PROXY_API_KEY");
	});

	/**
	 * What `script` prints after the text has run, in a shell exporting
	 * `outside`: nothing may be said on standard error, where a word run
	 * as a command would say it wasn't found.
	 */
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
		expect(ran.stderr, "the text said something as it ran").toBe("");
		return ran.stdout.trim();
	}

	it("drops each name told and each key a budget laid, and nothing beside them", () => {
		expect(
			dropped(
				["PI_PROXY_API_KEY", "LAUNCHER_KEY"],
				printing(
					"PI_PROXY_API_KEY",
					"LAUNCHER_KEY",
					"A_TOKEN",
					"A_REGION",
					"TOKEN",
					"PLAIN",
				),
				{
					PI_PROXY_API_KEY: KEY,
					LAUNCHER_KEY: KEY,
					PI_BUDGET_KEYS: " A_TOKEN\t,NOT_SET,A_REGION",
					A_TOKEN: KEY,
					A_REGION: "kept",
					TOKEN: "kept",
					PLAIN: "kept",
				},
			),
		).toBe("none none none kept kept kept");
	});

	it("runs no word of a name told or of a budget's list", () => {
		const mark = join(home, "ran");
		expect(
			dropped([`A;touch ${mark}`, "1A"], printing("A_TOKEN"), {
				PI_BUDGET_KEYS: `A_TOKEN[$(touch ${mark})],*,1A,A_TOKEN x`,
				A_TOKEN: "kept",
			}),
		).toBe("kept");
		expect(existsSync(mark), "a word was run as a command").toBe(false);
	});

	it("judges a credential by its name as the scrubber does", () => {
		const names = [
			"A_TOKEN",
			"TOKEN",
			"MY_SECRET",
			"DB_PASSWORD",
			"DB_PASSWD",
			"AN_AUTH_HEADER",
			"API_KEY",
			"KEY",
			"KEYS",
			"SSH_PUBLIC_KEY",
			"PUBLIC_KEY",
			"CLOUDSMITH_USER",
			"CLOUDSMITH_PUBLIC_KEY",
			"CLOUDSMITH_",
			"TOKEN_URL",
			"A_REGION",
		];
		const left = dropped([], "compgen -e", {
			...Object.fromEntries(names.map((name) => [name, "laid"])),
			PI_BUDGET_KEYS: names.join(","),
		}).split("\n");
		expect(
			names.filter((name) => !left.includes(name)),
			"the names dropped as a budget's keys",
		).toEqual(names.filter(namesACredential));
	});
});
