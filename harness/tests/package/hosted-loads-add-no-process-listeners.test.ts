/**
 * No extension adds a process listener in a host.
 *
 * A host runs many conversations in one process. A listener an
 * extension adds to that process (exit, a signal, an unhandled
 * rejection) hears every conversation's events and outlives the
 * conversation that added it, so one conversation's handler would act
 * for all of them, and each conversation's load would add another.
 * Whatever the process needs, the host installs once, as serveHost does
 * the stale-rejection net.
 *
 * A child node loads every extension as pi does, for two conversations
 * under a host, starts each, and reports the listeners the process
 * gained. The same child run on plain pi must gain one, or the count
 * could pass by seeing nothing.
 *
 * That plain load is also the one place the package's tools are read
 * as registered rather than searched for in the source, so the rule
 * that a tool declared as a session starts says why is held here
 * (tools/declared-up-front.ts), on the load already made: a load of
 * its own would add half a minute to every merge gate. So is the rule
 * that no module asks which folder the process stands in while it is
 * evaluated, counted by the same child as it imports each extension,
 * before it calls its factory (tests/support/every-extension.ts,
 * importing).
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import type { Loaded } from "../support/every-extension.ts";
import { unexplained } from "./tools/declared-up-front.ts";

const ROOT = join(import.meta.dirname, "..", "..");
const SUPPORT = join(ROOT, "tests", "support", "every-extension.ts");
/** What every-extension.ts prints before its report. */
const MARK = "LOADED ";

/** The pi whose jiti the child loads through: its real folder, where pnpm keeps jiti. */
const PI = realpathSync(
	join(
		ROOT,
		"node_modules",
		"@earendil-works",
		"pi-coding-agent",
		"package.json",
	),
);

/** jiti compiles the whole package cold in the child: give it time. */
const LOADS = { timeout: 180_000 };

const home = mkdtempSync(join(tmpdir(), "every-extension-"));
afterAll(() => rmSync(home, { recursive: true, force: true }));

/** An environment of the child's own, holding none of this session's. */
function sealed(hosted: boolean): NodeJS.ProcessEnv {
	const env: NodeJS.ProcessEnv = {};
	for (const [name, value] of Object.entries(process.env)) {
		if (name.startsWith("PI_") || name.startsWith("MYCELIUM_")) continue;
		if (name.startsWith("XDG_") || name === "NIRI_SOCKET") continue;
		env[name] = value;
	}
	for (const dir of ["state", "data", "cache", "config", "runtime", "tmp"])
		mkdirSync(join(home, dir), { recursive: true });
	return {
		...env,
		HOME: home,
		TMPDIR: join(home, "tmp"),
		XDG_STATE_HOME: join(home, "state"),
		XDG_DATA_HOME: join(home, "data"),
		XDG_CACHE_HOME: join(home, "cache"),
		XDG_CONFIG_HOME: join(home, "config"),
		XDG_RUNTIME_DIR: join(home, "runtime"),
		PI_CODING_AGENT_DIR: join(home, "agent"),
		PI_NOTIFY: "off",
		PI_LAUNCHER: "off",
		PI_SETTLE: "off",
		EVERY_EXTENSION: hosted ? "hosted" : "plain",
	};
}

/** Load every extension in a child node, hosted or on plain pi. */
function loadInAChild(hosted: boolean): Loaded {
	const script = `
		import { createRequire } from "node:module";
		const { createJiti } = createRequire(${JSON.stringify(PI)})("jiti");
		const jiti = createJiti(${JSON.stringify(`file://${ROOT}/`)});
		await jiti.import(${JSON.stringify(SUPPORT)});
	`;
	const output = execFileSync(
		process.execPath,
		["--input-type=module", "-e", script],
		{
			cwd: ROOT,
			encoding: "utf8",
			env: sealed(hosted),
			maxBuffer: 64 * 1024 * 1024,
		},
	);
	const line = output
		.split("\n")
		.reverse()
		.find((one) => one.startsWith(MARK));
	if (line === undefined) throw new Error(`the child said nothing:\n${output}`);
	return JSON.parse(line.slice(MARK.length));
}

/** The load on plain pi, made once for the cases that read it. */
let plain: Loaded | Error | undefined;
function loadedPlain(): Loaded {
	if (plain === undefined) {
		try {
			plain = loadInAChild(false);
		} catch (error) {
			// Each case that reads it fails with this, not a load of its own.
			plain = error instanceof Error ? error : new Error(String(error));
		}
	}
	if (plain instanceof Error) throw plain;
	return plain;
}

describe("process listeners", () => {
	it("are added by no extension's load or start in a host", LOADS, () => {
		const loaded = loadInAChild(true);

		expect(loaded.extensions, "every extension was found").toBeGreaterThan(40);
		// One that failed to load would add nothing, and pass unseen.
		expect(loaded.failed, "every extension loads and starts").toEqual([]);
		expect(
			loaded.added,
			"a hosted load added these; the host installs what its process needs",
		).toEqual({});
	});

	it("are seen when plain pi's load adds one", LOADS, () => {
		const loaded = loadedPlain();

		expect(loaded.failed, "every extension loads and starts").toEqual([]);
		expect(
			loaded.added.unhandledRejection,
			"plain pi's reload-workflow adds the stale-rejection net",
		).toBeGreaterThan(0);
	});
});

describe("the folder the process stands in", () => {
	it(
		"is asked by no module of the package while it is evaluated",
		LOADS,
		() => {
			const loaded = loadedPlain();

			expect(loaded.failed, "every extension loads and starts").toEqual([]);
			// A count that saw no ask would pass by seeing nothing.
			expect(loaded.stoodInSeen, "a module that asks is seen asking").toBe(
				true,
			);
			expect(
				loaded.stoodIn,
				"pi may load these before it knows a session's folder (a start held at a go): ask in the factory or later, of the folder pi names",
			).toEqual([]);
		},
	);
});

describe("a tool declared as a session starts", () => {
	it("says why it is read on every turn", LOADS, () => {
		const loaded = loadedPlain();

		expect(loaded.failed, "every extension loads and starts").toEqual([]);
		// A load that registered nothing would leave nothing to explain.
		expect(loaded.declared, "the load saw the tools").toContain("bash");
		expect(
			unexplained(loaded.declared),
			'give a tool `exposure: "deferred"`, or its line in tools/declared-up-front.ts; take out a line whose tool is declared no more',
		).toEqual({ unsaid: [], gone: [] });
	});
});
