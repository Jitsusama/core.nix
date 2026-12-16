/**
 * The guard on work run on the person's own machine: a World build
 * there is refused, naming where the work goes instead.
 *
 * The package holds no machine's name, so which machine is the
 * person's own is told by its config (`ownMachine` in the `workplace`
 * section, `lib/internal/workplace/workplace.ts`). Every shell call
 * passes the guard and nearly none is its own, so it reads the
 * command first, as though this machine were the person's own, and
 * asks the config, and this machine's name, only for one it would
 * refuse there: both are read then, each time, so a config set or
 * mended while a session runs counts at its next such call. It is
 * handed the reader of the config the queue asks too
 * (`refuseWorkOnOwnMachine`), so one that can't be read is said once
 * between them.
 */

import { homedir } from "node:os";
import {
	type ExtensionAPI,
	isToolCallEventType,
} from "@earendil-works/pi-coding-agent";
import { refusalUnder } from "../../lib/guardian/apply.ts";
import { declareGuards, GUARDS } from "../../lib/internal/guardian/guards.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import {
	type OwnMachine,
	toldOwnMachine,
} from "../../lib/internal/priority/told-own-machine.ts";
import {
	namesWorldBuild,
	worldBuildRefusal,
} from "../../lib/internal/priority/world-builds.ts";
import { isOwnMachine } from "../../lib/internal/workplace/workplace.ts";

/**
 * A machine that is its own person's, whatever it is called: what a
 * command is read as before the config is asked, to learn whether it
 * would be refused there at all.
 */
const AS_OWN = { machine: "own", ownMachine: "own" } as const;

/**
 * Refuse a build, install or test of World on the person's own
 * machine, which sends World's builds away, naming a lent builder or a
 * cloud machine. `machine` is this machine's name as it is read now.
 */
export function refuseWorldBuildsHere(
	pi: Pick<ExtensionAPI, "on">,
	machine: () => string,
	own: OwnMachine,
): void {
	declareGuards(GUARDS.worldBuildHere);
	pi.on("tool_call", async (event, ctx) => {
		if (!isToolCallEventType("bash", event)) return;
		const command = event.input.command;
		// The cheap readings first: a command that names no program that
		// builds World is read no further, on any machine, and one that
		// does is read as on the person's own before anything is asked.
		if (!namesWorldBuild(command)) return;
		const place = { cwd: ctx.cwd, home: homedir() };
		if (worldBuildRefusal(command, { ...place, ...AS_OWN }) === undefined) {
			return;
		}
		const here = machine();
		const ownMachine = await own(ctx);
		if (!isOwnMachine(here, ownMachine)) return;
		const reason = worldBuildRefusal(command, {
			...place,
			machine: here,
			ownMachine,
		});
		return refusalUnder(
			GUARDS.worldBuildHere.name,
			reason ? { block: true, reason } : undefined,
			"A World build on this machine",
			command,
		);
	});
}

/** What the guard reads of this machine. */
interface OwnMachineReads {
	/** This machine's name, as it is read now. */
	readonly machine?: () => string;
	/** The person's own machine, as this machine's config tells it. */
	readonly own?: OwnMachine;
}

/**
 * Refuse work on the person's own machine, as the session runs: by
 * this machine's name as it is read at each call, and by the reader of
 * the config the extension hands it, so one that can't be read is said
 * once between the guard and the queue.
 */
export function refuseWorkOnOwnMachine(
	pi: Pick<ExtensionAPI, "on">,
	reads: OwnMachineReads = {},
): void {
	const machine = reads.machine ?? (() => thisMachine());
	const own = reads.own ?? toldOwnMachine();
	refuseWorldBuildsHere(pi, machine, own);
}
