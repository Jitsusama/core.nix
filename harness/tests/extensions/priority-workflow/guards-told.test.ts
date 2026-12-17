/**
 * The priority workflow's guards read heavy work from the machine's
 * config and from nothing of their own: a builder and a checkout the
 * package has never heard of are guarded once a config tells them,
 * and what the queue knew before a config told it is left alone on a
 * machine whose config tells another place's.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { refuseSkippedPushHooks } from "../../../extensions/priority-workflow/index.ts";
import { refuseHeavyBuildsHere } from "../../../extensions/priority-workflow/own-machine.ts";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import { BEFORE_TOLD } from "../../../lib/internal/priority/told-before.ts";
import {
	type ToldWorkplace,
	toldWorkplace,
} from "../../../lib/internal/priority/told-workplace.ts";
import type { SettledPlace } from "../../../lib/internal/workplace/heavy.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Session = {
	cwd: string;
	hasUI: boolean;
	ui: { notify(said: string, level: string): void };
};
type Handler = (event: unknown, ctx: Session) => Promise<Verdict>;

/** The one handler `register` puts on a tool call. */
function handlerOf(register: (pi: Pick<ExtensionAPI, "on">) => void): Handler {
	let handler: Handler | undefined;
	register({
		on: (_name: string, fn: Handler) => {
			handler = fn;
		},
	} as unknown as Pick<ExtensionAPI, "on">);
	if (!handler) throw new Error("no tool_call handler registered");
	return handler;
}

/** A config's reader, as the extension hands one to its guards. */
const reading = (place: SettledPlace): ToldWorkplace =>
	toldWorkplace(async () => place);

const bash = (command: string) => ({
	type: "tool_call",
	toolName: "bash",
	toolCallId: "t1",
	input: { command },
});

const standing = (cwd: string): Session => ({
	cwd,
	hasUI: true,
	ui: { notify: () => {} },
});

/** A machine of the person's own, told a place the package doesn't know. */
const PLACE: SettledPlace = {
	ownMachine: "tern",
	heavyBuilders: [
		{ program: "forge", builds: ["make"], tests: ["prove"] },
		{ program: "camp", environments: ["pitch"] },
	],
	heavyCheckouts: [{ home: "depot", roots: ["trees/*/work"] }],
};

const DEPOT = standing(join(homedir(), "depot", "trees", "fix", "work"));
const ELSEWHERE = standing("/tmp");

/** What the queue knew before, each as a command and where it was heavy. */
const [KNOWN] = BEFORE_TOLD.heavyCheckouts;
const KNOWN_TREE = standing(
	join(homedir(), KNOWN?.home ?? "", "trees", "fix", "src"),
);
const KNOWN_BUILDS = BEFORE_TOLD.heavyBuilders.flatMap(
	({ program, builds = [], tests = [], environments = [] }) =>
		[...builds, ...tests, ...environments].map(
			(verb) => `${program} ${verb} //a/b:c`,
		),
);

beforeEach(() => restoreSessionModes({}));

describe("the guard on a heavy build on the person's own machine", () => {
	const guard = (place: SettledPlace) =>
		handlerOf((pi) => refuseHeavyBuildsHere(pi, () => "tern", reading(place)));

	it("refuses a build or a test by a builder the config tells", async () => {
		const handler = guard(PLACE);

		for (const command of ["forge make //a:b", "forge prove //a:b"]) {
			const verdict = await handler(bash(command), ELSEWHERE);
			expect(verdict, command).toMatchObject({ block: true });
			expect(verdict?.reason).toContain(
				`\`${command}\` is a heavy build, refused on tern`,
			);
		}
		expect(await handler(bash("forge query //a:b"), ELSEWHERE)).toBeUndefined();
	});

	it("refuses a Nix build and a dev environment's in a checkout the config tells", async () => {
		const handler = guard(PLACE);

		expect(await handler(bash("nix build .#x"), DEPOT)).toMatchObject({
			block: true,
		});
		expect(await handler(bash("camp pitch"), DEPOT)).toMatchObject({
			block: true,
		});
		expect(await handler(bash("nix build .#x"), ELSEWHERE)).toBeUndefined();
		expect(await handler(bash("camp pitch"), ELSEWHERE)).toBeUndefined();
	});

	it("leaves alone what the queue knew before, where the config tells another place's", async () => {
		const handler = guard(PLACE);

		expect(KNOWN_BUILDS).toHaveLength(4);
		for (const command of [...KNOWN_BUILDS, "nix build .#x"]) {
			expect(await handler(bash(command), KNOWN_TREE), command).toBeUndefined();
		}
	});

	it("leaves every builder alone where the config tells none, by empty lists", async () => {
		const handler = guard({
			ownMachine: "tern",
			heavyBuilders: [],
			heavyCheckouts: [],
		});

		for (const command of [...KNOWN_BUILDS, "forge make", "nix build .#x"]) {
			expect(await handler(bash(command), KNOWN_TREE), command).toBeUndefined();
		}
	});

	// A machine whose config is older than its harness tells neither
	// key, and is guarded as it was.
	it("refuses what the queue knew before, where the config tells neither key", async () => {
		const handler = guard({ ownMachine: "tern" });

		for (const command of [...KNOWN_BUILDS, "nix build .#x"]) {
			expect(await handler(bash(command), KNOWN_TREE), command).toMatchObject({
				block: true,
			});
		}
		expect(await handler(bash("forge make //a:b"), DEPOT)).toBeUndefined();
	});
});

describe("the guard on a push past a heavy checkout's hooks", () => {
	const guard = (place: SettledPlace) =>
		handlerOf((pi) => refuseSkippedPushHooks(pi, reading(place)));
	const push = bash("git push --no-verify origin x");

	it("refuses one from a checkout the config tells, and from no other", async () => {
		const handler = guard(PLACE);

		expect(await handler(push, DEPOT)).toMatchObject({ block: true });
		expect(await handler(push, KNOWN_TREE)).toBeUndefined();
		expect(await handler(push, ELSEWHERE)).toBeUndefined();
	});

	it("refuses none where the config tells no checkout, by an empty list", async () => {
		const handler = guard({ heavyCheckouts: [] });

		expect(await handler(push, KNOWN_TREE)).toBeUndefined();
		expect(await handler(push, DEPOT)).toBeUndefined();
	});

	it("refuses one from the checkout the queue knew before, where the config tells none", async () => {
		expect(await guard({})(push, KNOWN_TREE)).toMatchObject({ block: true });
	});

	// The command is read as the shell reads it, so no look at its
	// letters stands before the config is asked.
	it("refuses one spelt through a quote", async () => {
		const handler = guard(PLACE);

		for (const spelt of [
			`git pu"sh" --no-verify origin x`,
			"git pu''sh --no-verify origin x",
		]) {
			expect(await handler(bash(spelt), DEPOT), spelt).toMatchObject({
				block: true,
			});
		}
	});
});
