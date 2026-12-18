/**
 * The subagent tool starting an unisolated child as its session was
 * started, end to end: driven through the registered tool with the
 * runner stubbed, so what is checked is what a child is started with.
 *
 * A cloud machine's launcher starts a session with `--no-extensions`
 * and each extension named, and its settings name none. An unisolated
 * child there, started as a plain pi, loaded none of them, so a job
 * naming a tool one of them registers had no tool at all.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startedWith } from "../../../extensions/subagent-workflow/as-started.ts";
import { clearSubagentDefaults } from "../../../lib/subagent/defaults.ts";
import type { RunPi } from "../../../lib/subagent/subagent.ts";
import { activateWith } from "../support/review-extension.ts";

const started: string[][] = [];

/** Where this package runs from, as the fleet's fence gate sees it. */
const place = vi.hoisted(() => ({ own: "" }));

vi.mock(
	"../../../lib/internal/fence/installed-only.ts",
	async (
		importOriginal: () => Promise<
			typeof import("../../../lib/internal/fence/installed-only.ts")
		>,
	) => {
		const real = await importOriginal();
		return {
			...real,
			packageRoot: () => place.own,
			// The settings name no harness, as a cloud machine's don't.
			settingsHarness: () => undefined,
			fencedChildrenRefusal: (
				unisolated: boolean,
				defaults: readonly string[],
			) =>
				real.fencedChildrenRefusal(unisolated, defaults, {
					root: real.installedPackages(),
					own: place.own,
					harness: () => undefined,
				}),
		};
	},
);

vi.mock("../../../lib/subagent/runpi/supervisor.ts", () => ({
	createSupervisorRunPi: (): RunPi => async (input) => {
		started.push([...input.args]);
		return { exitCode: 0, finalAssistantText: "done", warnings: [] };
	},
}));

/** The words a cloud machine's launcher starts a session with. */
const LAUNCHED = [
	"--no-extensions",
	"--no-approve",
	"--session-dir",
	"/home/tern/sessions",
	"-e",
	"/store/harness",
	"-e",
	"/store/work/extensions/gateway/index.ts",
	"-e",
	"builtin:tool-search",
	"--skill",
	"/store/work/skills",
	"--tools",
	"+codemode,+tool_search",
];

let root: string;
let argv: string[];

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "fleet-as-started-")));
	vi.stubEnv("HOME", root);
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	vi.stubEnv("PI_SANDBOX", "off");
	vi.spyOn(console, "error").mockImplementation(() => {});
	place.own = join(root, ".local", "share", "pi-packages", "harness");
	mkdirSync(place.own, { recursive: true });
	argv = process.argv;
	started.length = 0;
});

afterEach(() => {
	process.argv = argv;
	clearSubagentDefaults();
	vi.unstubAllEnvs();
	vi.restoreAllMocks();
	rmSync(root, { recursive: true, force: true });
});

/** Have this process read as a pi started with `words`. */
function startedAs(words: readonly string[]): void {
	process.argv = [...argv.slice(0, 2), ...words];
}

/** Run a fleet, answering with the tool's text. */
async function fleet(jobs: object[]): Promise<string> {
	const stub = activateWith(
		(await import("../../../extensions/subagent-workflow/index.ts")).default,
	);
	const tool = stub.definitions.get("subagent");
	if (!tool) throw new Error("no subagent tool was registered");
	const answer = (await tool.execute("c", { jobs }, undefined, undefined, {
		hasUI: false,
		cwd: root,
		model: { provider: "anthropic", id: "claude-opus-5-5" },
	})) as { content: { text: string }[] };
	return answer.content[0]?.text ?? "";
}

/** Every value given after `name` in a child's arguments. */
function each(args: string[] | undefined, name: string): string[] {
	return (args ?? []).flatMap((arg, at, all) =>
		arg === name && all[at + 1] !== undefined ? [all[at + 1] as string] : [],
	);
}

const job = (id: string, extra: object = {}) => ({
	id,
	cwd: root,
	userPrompt: "go",
	...extra,
});

describe("an unisolated child of a session started with --no-extensions", () => {
	beforeEach(() => startedAs(LAUNCHED));

	it("is started with --no-extensions and each extension and skill the session's command line named", async () => {
		await fleet([job("reader", { isolated: false, tools: ["gateway_read"] })]);
		expect(started).toHaveLength(1);
		expect(started[0]).toContain("--no-extensions");
		expect(each(started[0], "--extension")).toEqual(
			expect.arrayContaining([
				"/store/harness",
				"/store/work/extensions/gateway/index.ts",
				"builtin:tool-search",
			]),
		);
		expect(each(started[0], "--skill")).toContain("/store/work/skills");
		expect(started[0]).not.toContain("--no-skills");
		expect(started[0]).not.toContain("--no-context-files");
	});

	it("is given the tools its job names and none of the session's own", async () => {
		await fleet([job("reader", { isolated: false, tools: ["gateway_read"] })]);
		expect(each(started[0], "--tools")).toEqual([
			"gateway_read,verify_output,record_finding",
		]);
	});

	it("loads the session's extensions in the order it was given them, before its job's own", async () => {
		await fleet([
			job("a", { isolated: false, extraExtensions: ["/store/extra.ts"] }),
		]);
		const loaded = each(started[0], "--extension");
		const at = (path: string) => loaded.indexOf(path);
		expect(at("/store/harness")).toBeLessThan(
			at("/store/work/extensions/gateway/index.ts"),
		);
		expect(at("builtin:tool-search")).toBeLessThan(at("/store/extra.ts"));
	});

	it("names an extension once when its job names it too", async () => {
		await fleet([
			job("a", { isolated: false, extraExtensions: ["/store/harness"] }),
		]);
		expect(
			each(started[0], "--extension").filter(
				(path) => path === "/store/harness",
			),
		).toHaveLength(1);
	});

	it("leaves an isolated child what it names and no more", async () => {
		await fleet([job("a")]);
		expect(each(started[0], "--extension")).not.toContain("/store/harness");
		expect(each(started[0], "--skill")).toEqual([]);
	});

	it("starts no unisolated child where the children are fenced, and says who is handed the session's extensions", async () => {
		vi.stubEnv("PI_SANDBOX", "fence");
		const text = await fleet([job("a", { isolated: false })]);
		expect(text).toContain("which name none");
		expect(text).toContain(
			"ask for the subagent from a session that runs unfenced",
		);
		expect(started).toEqual([]);
	});
});

describe("an unisolated child of a session started without --no-extensions", () => {
	it("is started as before, reading the person's settings, whatever the command line named", async () => {
		startedAs(["-e", "/store/tried.ts", "--skill", "/store/skill"]);
		await fleet([job("a", { isolated: false })]);
		expect(started[0]).not.toContain("--no-extensions");
		expect(each(started[0], "--extension")).not.toContain("/store/tried.ts");
		expect(each(started[0], "--skill")).toEqual([]);
	});

	it("is refused, where the children are fenced, in the words it was before", async () => {
		vi.stubEnv("PI_SANDBOX", "fence");
		const text = await fleet([job("a", { isolated: false })]);
		expect(text).toContain("which name none");
		expect(text).not.toContain("a session that runs unfenced");
	});
});

describe("what a session's command line named for it to load", () => {
	it("makes a path named from the folder it started in whole", () => {
		mkdirSync(join(root, "tried"));
		expect(
			startedWith(root, [
				"--no-extensions",
				"-e",
				"tried",
				"-e",
				"builtin:mcp",
			]),
		).toEqual({ extensions: [join(root, "tried"), "builtin:mcp"], skills: [] });
	});

	it("is nothing for a session started without --no-extensions", () => {
		expect(startedWith(root, ["-e", "/store/tried.ts"])).toBeUndefined();
	});

	it("stops at the words after --, which are the prompt's", () => {
		expect(
			startedWith(root, ["--no-extensions", "--", "-e", "/store/tried.ts"]),
		).toEqual({ extensions: [], skills: [] });
	});
});
