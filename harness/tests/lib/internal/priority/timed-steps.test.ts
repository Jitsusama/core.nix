/**
 * A timed project's run as what reads a command step by step takes it:
 * a step read alone has no folder, so it is a timed run only by its
 * wrapper's path, and only with the words the machine's config tells,
 * which each such reader is handed. Left out, the step is whatever it
 * times, and a reader then names, plans or refuses it as that (council
 * 000029, F1).
 */

import { describe, expect, it } from "vitest";
import { planFor } from "../../../../lib/internal/priority/plan.ts";
import {
	heavySteps,
	mayBeTimed,
	stepOf,
	whatOf,
} from "../../../../lib/internal/priority/queue.ts";
import { mixedTurnRefusal } from "../../../../lib/internal/shell/shell-habits.ts";

const TOLD = ["tideline"];
const WRAPPER = "node /src/tideline/tools/timed.mjs";

describe("a timed run named by its wrapper's path, read step by step", () => {
	it("is the step a command is named by, with the words handed", () => {
		const command = `cd /tmp && ${WRAPPER} cold -- true`;

		expect({
			untold: [stepOf(command), whatOf(command)],
			toldAnother: stepOf(command, ["shoal"]),
			told: [stepOf(command, TOLD), whatOf(command, TOLD)],
		}).toEqual({
			untold: ["cd /tmp", "cd /tmp"],
			toldAnother: "cd /tmp",
			told: [`${WRAPPER} cold -- true`, `${WRAPPER} cold -- true`],
		});
	});

	it("is a step of its own kind whatever it times, with the words handed", () => {
		const vm = `${WRAPPER} boot -- nix build .#checks.x86_64-linux.vm-a`;
		const kinds = (told?: readonly string[]) =>
			heavySteps(`${vm} && cargo build`, told).map(({ kind }) => kind);

		expect({ untold: kinds(), told: kinds(TOLD) }).toEqual({
			untold: ["vm-check", "build"],
			told: ["timed-run", "build"],
		});
	});

	// A timed run is timed on this machine, so what it times is no VM
	// work to split from the build beside it.
	it("is no VM work chained after a build, with the words handed", () => {
		const command = `${WRAPPER} boot -- nix build .#checks.x86_64-linux.vm-a && cargo build`;

		expect({
			untold: mixedTurnRefusal(command) !== undefined,
			told: mixedTurnRefusal(command, TOLD),
		}).toEqual({ untold: true, told: undefined });
	});

	// The look that gates the config read must pass over no command in
	// which a reader of steps, handed the words, takes a timed run: it
	// would be handed none. The two part a command differently, at a
	// separator within quotes and in how many shells each opens, so the
	// look is held to the step reader itself (council 000033, F59, F66).
	it.each([
		[
			"in the ninth shell's body",
			`${"bash -c 'true'; ".repeat(8)}bash -c '${WRAPPER} boot -- true' && cargo build`,
		],
		[
			"past a separator in the word of a program that is no shell",
			`nix develop -c bash -c 'true; ${WRAPPER} boot -- true' && cargo build`,
		],
		[
			"past a separator in a word sent to another machine",
			`ssh skiff 'cd /x && ${WRAPPER} boot -- true' && cargo build`,
		],
	])(
		"is looked for wherever a reader of steps finds one: %s",
		(_where, command) => {
			expect({
				steps: heavySteps(command, TOLD).some(
					({ kind }) => kind === "timed-run",
				),
				look: mayBeTimed(command),
			}).toEqual({ steps: true, look: true });
		},
	);

	// The plan is for a command whose one heavy step is a build of
	// checks: a timed run beside it is a second.
	it("keeps a build beside it from being planned as the one heavy step, with the words handed", () => {
		const command = `nix build .#checks.x86_64-linux.disk-guard && ${WRAPPER} cold -- true`;

		expect({
			untold: planFor(command) !== undefined,
			told: planFor(command, TOLD),
		}).toEqual({ untold: true, told: undefined });
	});
});
