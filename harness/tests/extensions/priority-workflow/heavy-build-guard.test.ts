/**
 * The priority workflow's guard on a heavy build on the person's own
 * machine: refused every time, naming where it goes, left alone on any
 * other machine and on one told no machine of the person's own, and
 * waved through when the person turns it off. These configs tell no
 * heavy builder, so each is read as the queue knew them before
 * (`heavy-build-told.test.ts` holds a config that tells its own).
 */

import { homedir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { refuseHeavyBuildsHere } from "../../../extensions/priority-workflow/own-machine.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { toldWorkplace } from "../../../lib/internal/priority/told-workplace.ts";
import type { SettledPlace } from "../../../lib/internal/workplace/heavy.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Session = {
	cwd: string;
	hasUI: boolean;
	ui: { notify(said: string, level: string): void };
};
type Handler = (event: unknown, ctx: Session) => Promise<Verdict>;

/** How often a guard's config has been read. */
const read = { times: 0 };

/** A guard on `machine`, its config telling `place`: tern is the person's. */
function guard(
	machine: string,
	place: SettledPlace = { ownMachine: "tern" },
): Handler {
	let handler: Handler | undefined;
	const pi = {
		on: (_name: string, fn: Handler) => {
			handler = fn;
		},
	} as unknown as Pick<ExtensionAPI, "on">;
	refuseHeavyBuildsHere(
		pi,
		() => machine,
		toldWorkplace(async () => {
			read.times += 1;
			return place;
		}),
	);
	if (!handler) throw new Error("no tool_call handler registered");
	return handler;
}

const bash = (command: string) => ({
	type: "tool_call",
	toolName: "bash",
	toolCallId: "t1",
	input: { command },
});

/** A session standing in `cwd`, keeping what its person is warned of. */
function standing(cwd: string): Session & { warned: string[] } {
	const warned: string[] = [];
	return {
		cwd,
		warned,
		hasUI: true,
		ui: { notify: (said, level) => warned.push(`${level}: ${said}`) },
	};
}

const HERE = standing("/tmp");

beforeEach(() => {
	restoreSessionModes({});
	read.times = 0;
});

describe("a heavy build on the person's machine", () => {
	it("is refused every time, naming a room", async () => {
		const handler = guard("tern");
		const command = bash("tec build //areas/tools/x:y");
		for (const _ of [1, 2]) {
			const verdict = await handler(command, HERE);
			expect(verdict).toMatchObject({ block: true });
			expect(verdict?.reason).toContain("mesh_sprout");
		}
	});

	it("reads a Nix build from where the session stands, under the home it runs in", async () => {
		const handler = guard("tern");
		const inWorld = standing(join(homedir(), "world", "trees", "fix", "src"));
		expect(await handler(bash("nix build .#x"), inWorld)).toMatchObject({
			block: true,
		});
		expect(await handler(bash("nix build .#x"), HERE)).toBeUndefined();
	});

	it("goes ahead on another machine", async () => {
		expect(await guard("skiff")(bash("tec build //a:b"), HERE)).toBeUndefined();
	});

	// A label's case tells no two machines apart, so a name set in
	// another case still arms the guard (council 000026, F3).
	it("is refused where the config names the machine in another case", async () => {
		const handler = guard("tern", { ownMachine: "Tern" });

		expect(await handler(bash("tec build //a:b"), HERE)).toMatchObject({
			block: true,
		});
	});

	// Which programs build heavily is the config's to say, so it is
	// asked at every shell call; a command that names none of them goes
	// ahead, and a config that can't be read is still said once.
	it("asks the config of every command, and lets one that builds nothing heavy go", async () => {
		const session = standing("/tmp");
		const handler = guard("tern", { unread: { ownMachine: "shape" } });

		for (const command of ["ls -la", "nix build .#x", "tec query //a:b"]) {
			expect(await handler(bash(command), session), command).toBeUndefined();
		}

		expect(read.times).toBe(3);
		expect(session.warned).toHaveLength(1);
	});

	it("reads the config at each build, so one set mid-session arms it", async () => {
		const places: SettledPlace[] = [{}, { ownMachine: "tern" }];
		let handler: Handler | undefined;
		const pi = {
			on: (_name: string, fn: Handler) => {
				handler = fn;
			},
		} as unknown as Pick<ExtensionAPI, "on">;
		refuseHeavyBuildsHere(
			pi,
			() => "tern",
			toldWorkplace(async () => places.shift() ?? { ownMachine: "tern" }),
		);

		expect(await handler?.(bash("tec build //a:b"), HERE)).toBeUndefined();
		expect(await handler?.(bash("tec build //a:b"), HERE)).toMatchObject({
			block: true,
		});
	});

	// A node may be named after the session starts, so this machine's
	// name is read at each build too, as `quest config` reads it
	// (council 000027, F28).
	it("reads this machine's name at each build, so one named mid-session arms it", async () => {
		const names = ["skiff", "tern"];
		let handler: Handler | undefined;
		const pi = {
			on: (_name: string, fn: Handler) => {
				handler = fn;
			},
		} as unknown as Pick<ExtensionAPI, "on">;
		refuseHeavyBuildsHere(
			pi,
			() => names.shift() ?? "tern",
			toldWorkplace(async () => ({ ownMachine: "tern" })),
		);

		expect(await handler?.(bash("tec build //a:b"), HERE)).toBeUndefined();
		const verdict = await handler?.(bash("tec build //a:b"), HERE);
		expect(verdict).toMatchObject({ block: true });
		expect(verdict?.reason).toContain("is a heavy build, refused on tern");
	});

	it("goes ahead, unwarned, on a machine told no machine of the person's own", async () => {
		const session = standing("/tmp");

		expect(
			await guard("tern", {})(bash("tec build //a:b"), session),
		).toBeUndefined();
		expect(session.warned).toEqual([]);
	});

	it("goes ahead where the config can't be read, warning the person once", async () => {
		const session = standing("/tmp");
		const handler = guard("tern", { unread: { ownMachine: "shape" } });

		for (const _ of [1, 2]) {
			expect(await handler(bash("tec build //a:b"), session)).toBeUndefined();
		}

		expect(session.warned).toHaveLength(1);
		expect(session.warned[0]).toMatch(
			/^warning: No heavy build and no elsewhere run is refused on this machine: /u,
		);
		expect(session.warned[0]).toContain("isn't in the shape read");
	});

	it("goes ahead when the person turns the guard off", async () => {
		setSessionMode(GUARDS.worldBuildHere.name, "off");
		expect(await guard("tern")(bash("tec build //a:b"), HERE)).toBeUndefined();
	});
});
