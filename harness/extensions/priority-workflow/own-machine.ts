/**
 * The guard on work run on the person's own machine: a heavy build
 * there is refused, naming where the work goes instead.
 *
 * The package holds no machine's name, no build tool of a place's own
 * and no repository, so which machine is the person's own, and which
 * builders and checkouts are heavy, are told by its config (the
 * `workplace` section, `lib/internal/workplace`). Every shell call
 * passes the guard and nearly none is its own. It can't know a heavy
 * build before it knows the builders, so it asks the config first, one
 * file's read, and reads the command by what it tells. The config is
 * read each time, so one set or mended while a session runs counts at
 * its next such call. It is handed the reader of the config the queue
 * asks too (`refuseWorkOnOwnMachine`), so one that can't be read is
 * said once between them.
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
	heavyBuildRefusal,
	namesHeavyBuild,
} from "../../lib/internal/priority/builds-away.ts";
import {
	type ToldWorkplace,
	toldWorkplace,
} from "../../lib/internal/priority/told-workplace.ts";
import { isOwnMachine } from "../../lib/internal/workplace/workplace.ts";

/**
 * Refuse a heavy build on the person's own machine, which sends such
 * builds away, naming a lent builder or a cloud machine: a told
 * builder's build or test, and a Nix build or a dev environment's in a
 * heavy checkout. `machine` is this machine's name as it is read now,
 * and `place` what its config tells.
 */
export function refuseHeavyBuildsHere(
	pi: Pick<ExtensionAPI, "on">,
	machine: () => string,
	place: ToldWorkplace,
): void {
	declareGuards(GUARDS.worldBuildHere);
	pi.on("tool_call", async (event, ctx) => {
		if (!isToolCallEventType("bash", event)) return;
		const command = event.input.command;
		// Which programs build heavily is the config's to say, so it is
		// asked first. Then the cheap reading: a command that names none
		// of them is read no further, on any machine.
		const { ownMachine, ...told } = await place(ctx);
		if (!namesHeavyBuild(command, told)) return;
		const here = machine();
		if (!isOwnMachine(here, ownMachine)) return;
		const reason = heavyBuildRefusal(command, {
			...told,
			cwd: ctx.cwd,
			home: homedir(),
			machine: here,
			ownMachine,
		});
		return refusalUnder(
			GUARDS.worldBuildHere.name,
			reason ? { block: true, reason } : undefined,
			"A heavy build on this machine",
			command,
		);
	});
}

/** What the guard reads of this machine. */
interface OwnMachineReads {
	/** This machine's name, as it is read now. */
	readonly machine?: () => string;
	/** The place, as this machine's config tells it. */
	readonly place?: ToldWorkplace;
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
	refuseHeavyBuildsHere(pi, machine, reads.place ?? toldWorkplace());
}
