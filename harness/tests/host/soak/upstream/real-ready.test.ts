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
	// refused in a journal nobody is reading. Each case starts one
	// gate, so each has the whole of a case's limit for it.
	const PASSED = "--passed=PATH,HOME,PI_PROXY_API_KEY";
	const GATE_COMMAND = [process.execPath, "--no-warnings", GATE];
	const BEARER_ONLY = {
		PI_PROXY_API_KEY: "",
		PI_PROXY_AUTH_HEADER: "Bearer the-key",
	};

	it("takes a key the whole shell holds as a bearer, where it is told no names", () => {
		naming(BASE);

		expect(asked(BEARER_ONLY)).toEqual({ status: 0, said: "", out: "" });
	});

	it("refuses as a service passed only the names said would, saying it asked of those alone", () => {
		naming(BASE);

		const { status, said } = run([...GATE_COMMAND, PASSED], BEARER_ONLY);

		expect(said).toContain(
			"soak-real: usage: --real needs the key its requests carry, in PI_PROXY_API_KEY",
		);
		// The soak's own words name the bearer's variable as a place a
		// key may lie, which is where this shell's is: the gate says it
		// never looked there, and what puts the key where it did.
		expect(said).toContain(
			" This was asked of the variables --passed= names and no other, as a service passed only those would ask it: put a key this shell holds as a bearer or under another name under PI_PROXY_API_KEY for this command alone, as tests/host/soak/README.md shows, then run again.\n",
		);
		expect(status).toBe(2);
	});

	it("takes a key under a name it is told the service is passed", () => {
		naming(BASE);

		expect(
			run([...GATE_COMMAND, PASSED], {
				...BEARER_ONLY,
				PI_PROXY_API_KEY: "the-key",
			}),
		).toEqual({ status: 0, said: "", out: "" });
	});

	// The sentence sends its reader after a key to move, which mends
	// nothing where the whole shell would be refused as well.
	it.each([
		[
			"the machine names no base",
			false,
			BEARER_ONLY,
			(): string => namesNone(),
			1,
		],
		[
			"the shell holds no key under any name",
			true,
			{},
			(): string =>
				"soak-real: usage: --real needs the key its requests carry,",
			1,
		],
	])(
		"says nothing of moving a key, asked as a service would be, where %s",
		(_where, named, env, refusal, refusals) => {
			if (named) naming(BASE);

			const { status, said } = run([...GATE_COMMAND, PASSED], env);

			expect(said).toContain(refusal());
			expect(said).not.toContain("This was asked of");
			expect(
				said.split("usage: "),
				"a refusal the shell and the names passed share is said once",
			).toHaveLength(refusals + 1);
			expect(status).toBe(2);
		},
	);

	// The shell's own refusal ends on a mend of its own, release the
	// key alone where it lies, which leaves the names passed with
	// none: so the mend that passes is said after it, where a reader
	// ends, with the scope the first refusal gives its own. The
	// shell's reader stops at the first key it finds, so the words
	// say nothing of what the shell holds.
	it("says the mend that passes last, where the shell's first key, under a name not passed, is no plain one", () => {
		naming(BASE);

		const { status, said } = run([...GATE_COMMAND, PASSED], {
			PI_PROXY_API_KEY: "",
			PI_PROXY_AUTH_HEADER: "Bearer the key",
		});

		expect(said).toContain(
			"never to a file. Asked of every variable this shell holds it is refused as well, and otherwise. The shell's own refusal: usage: --real holds a key, in the first of",
		);
		expect(
			said.endsWith(
				" Mending the shell's refusal where it lies leaves the names passed with no key still: put a usable key under a name passed that the key is read from, for this command alone, as tests/host/soak/README.md shows, then run again.\n",
			),
			`the mend that passes is the last thing said, and it said: ${said}`,
		).toBe(true);
		expect(said).not.toContain("This was asked of");
		expect(said.split("usage: "), "each refusal is said once").toHaveLength(3);
		expect(status).toBe(2);
	});

	// A space for a comma is the likely slip: the names after it would
	// go unasked, and the refusal would send the reader after a key
	// the shell holds.
	it.each([
		["a word it doesn't take", ["--pased=PATH"]],
		[
			"a second word, as a space for a comma makes",
			["--passed=PATH,HOME", "PI_PROXY_API_KEY"],
		],
	])("refuses %s, saying the one word it does take", (_what, words) => {
		naming(BASE);

		const { status, said } = run([...GATE_COMMAND, ...words], {
			PI_PROXY_API_KEY: "the-key",
		});

		expect(said).toBe(
			"soak-real: the one word it takes is --passed=NAMES, the variables a service is passed, between commas: say it so, or say none\n",
		);
		expect(status).toBe(2);
	});

	// A stand-in the shell holds is a slip to mend before anything
	// real starts from it, though the service is never passed it.
	it("refuses a stand-in the shell holds, though the names passed leave it out", () => {
		naming(BASE);

		const { status, said } = run([...GATE_COMMAND, PASSED], {
			PI_PROXY_API_KEY: "the-key",
			[STAND_IN_VARIABLE]: "http://127.0.0.1:4000",
		});

		expect(said).toBe(
			`soak-real: ${STAND_IN_VARIABLE} is set, which sends every request to a stand-in on this machine and no model: unset it, then run again\n`,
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
