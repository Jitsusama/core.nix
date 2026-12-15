/**
 * What the real slice's script asks before its wait, run as the script
 * runs it, in a made-up home with a made-up key: whether the home's own
 * config names a base and the environment holds a key, and that no
 * stand-in is named. No model and no proxy.
 */
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ownConfigPath } from "../../../../lib/internal/workplace/own-config.ts";
import "../../../../scripts/soak-real.sh";
import { STAND_IN_VARIABLE } from "./soak-upstream.ts";

const HARNESS = fileURLToPath(new URL("../../../../", import.meta.url));
const GATE = fileURLToPath(new URL("./real-ready.mts", import.meta.url));
const SCRIPT = join(HARNESS, "scripts", "soak-real.sh");

const BASE = "https://models.tideline.example/apis/anthropic";

/** How long a gate may take before it is stopped as hung. */
const GATE_MS = 20_000;

// Each case starts a node, beside the soak's own hosts where the lane
// runs them: a case's limit stands past the gate's, so a slow start
// isn't failed as a case that ran long.
vi.setConfig({ testTimeout: GATE_MS + 10_000 });

describe("what a real-model slice asks of its machine before it waits", () => {
	let home = "";

	/** Lay a config naming `modelProxy` as the base, under the config home `at`. */
	const naming = (modelProxy: string, at = join(home, ".config")): void => {
		const config = join(at, "pi", "agentic-harness.pi", "config.json");
		fs.mkdirSync(dirname(config), { recursive: true });
		fs.writeFileSync(
			config,
			JSON.stringify({ sections: { workplace: { modelProxy } } }),
		);
	};

	/** Run `command` in the made-up home, with `env` beside the path. */
	const run = (command: readonly string[], env: Record<string, string>) => {
		const [program = "", ...words] = command;
		const ran = spawnSync(program, words, {
			cwd: home,
			env: { PATH: process.env.PATH, HOME: home, ...env },
			encoding: "utf8",
			// A gate that hung would otherwise hold the lane to its own limit.
			timeout: GATE_MS,
		});
		// One stopped at its limit, never started or ended by a signal
		// says so itself, and isn't read as a refusal whose words
		// changed.
		if (ran.error) {
			throw new Error(
				`${program} didn't run to its end (${ran.error.message}; its limit is ${GATE_MS} ms): where the limit ended it, see what holds the gate, which asks only the home's config and the environment, and where it never started, see that the program is there`,
			);
		}
		if (ran.signal !== null) {
			throw new Error(
				`${program} was ended by ${ran.signal} and so said no refusal of its own: see what on this machine ends a test's processes, then run again`,
			);
		}
		return { status: ran.status, said: ran.stderr, out: ran.stdout };
	};

	/** Ask the gate, as the script does. */
	const asked = (env: Record<string, string>) =>
		run([process.execPath, "--no-warnings", GATE], env);

	/** The refusal for a home whose own config names no base. */
	const namesNone = () =>
		`soak-real: usage: --real needs the base it sends each request to, and ${ownConfigPath(home)} names none: set sections.workplace.modelProxy there`;

	beforeEach(() => {
		home = fs.mkdtempSync(join(tmpdir(), "real-ready-"));
	});

	afterEach(() => {
		fs.rmSync(home, { recursive: true, force: true });
	});

	it("says nothing and ends well where the home names a base and a key is held", () => {
		naming(BASE);

		expect(asked({ PI_PROXY_API_KEY: "the-key" })).toEqual({
			status: 0,
			said: "",
			out: "",
		});
	});

	it("refuses, naming the setting and the home's own file, where it names none", () => {
		const { status, said } = asked({ PI_PROXY_API_KEY: "the-key" });

		expect(said).toContain(namesNone());
		expect(status).toBe(2);
	});

	// The key goes where the home's own config says, which no fenced
	// command writes: a config home named in the environment is one a
	// command may have laid, and names nothing here.
	it("reads the home's own config alone, whatever config home it is started with", () => {
		const other = join(home, "kestrel");
		naming(BASE, other);

		const { status, said } = asked({
			PI_PROXY_API_KEY: "the-key",
			XDG_CONFIG_HOME: other,
		});

		expect(said).toContain(namesNone());
		expect(status).toBe(2);
	});

	it("refuses where no key is held", () => {
		naming(BASE);

		const { status, said } = asked({});

		expect(said).toContain(
			"soak-real: usage: --real needs the key its requests carry, in PI_PROXY_API_KEY",
		);
		expect(status).toBe(2);
	});

	// A shell that starts the slice as a service holds more than the
	// service is given: a key it holds as a bearer passes the gate
	// asked of the whole shell, and the service, passed one name, is
	// refused in a journal nobody is reading.
	it("asks as a service passed only the names said would, where it is told them", () => {
		naming(BASE);
		const passed = "--passed=PATH,HOME,PI_PROXY_API_KEY";
		const gate = [process.execPath, "--no-warnings", GATE];
		const shell = {
			PI_PROXY_API_KEY: "",
			PI_PROXY_AUTH_HEADER: "Bearer the-key",
		};

		expect(asked(shell).status, "the whole shell holds a key").toBe(0);
		const { status, said } = run([...gate, passed], shell);
		expect(said).toContain(
			"soak-real: usage: --real needs the key its requests carry, in PI_PROXY_API_KEY",
		);
		expect(status).toBe(2);
		expect(
			run([...gate, passed], { ...shell, PI_PROXY_API_KEY: "the-key" }),
			"the name passed holds the key",
		).toEqual({ status: 0, said: "", out: "" });
	});

	it("refuses a word it doesn't take, saying the one it does", () => {
		naming(BASE);

		const { status, said } = run(
			[process.execPath, "--no-warnings", GATE, "--pased=PATH"],
			{ PI_PROXY_API_KEY: "the-key" },
		);

		expect(said).toBe(
			"soak-real: the one word it takes is --passed=NAMES, the variables a service is passed, between commas: say it so, or say none\n",
		);
		expect(status).toBe(2);
	});

	// The soak takes a stand-in, as its test needs, and the script
	// would record a run no model saw as real.
	it("refuses a stand-in named in its environment, though base and key are there", () => {
		naming(BASE);

		const { status, said } = asked({
			PI_PROXY_API_KEY: "the-key",
			[STAND_IN_VARIABLE]: "http://127.0.0.1:4000",
		});

		expect(said).toBe(
			`soak-real: ${STAND_IN_VARIABLE} is set, which sends every request to a stand-in on this machine and no model: unset it, then run again\n`,
		);
		expect(status).toBe(2);
	});

	// The script finds the harness by where it lies itself, and asks
	// before it waits on the machine's memory or makes its folder. Only
	// the folder is held here: a machine under no pressure waits none.
	it("stops the slice's script before it makes its folder, from any folder, where the machine names no base", () => {
		const out = join(home, "osprey");

		const { status, said } = run(["bash", SCRIPT, "kestrel", out], {
			PI_PROXY_API_KEY: "the-key",
		});

		expect(said).toContain(namesNone());
		expect(status).toBe(2);
		expect(fs.existsSync(out), "nothing is made before the gate").toBe(false);
	});
});
