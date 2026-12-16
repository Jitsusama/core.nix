/**
 * The guards on work run on the person's own machine: a heavy build
 * there, and an `elsewhere run` that would stay there, are refused,
 * each naming where the work goes instead.
 *
 * The package holds no machine's name, no build tool of a place's own
 * and no repository, so which machine is the person's own, and which
 * builders and checkouts are heavy, are told by its config (the
 * `workplace` section, `lib/internal/workplace`). Every shell call
 * passes both guards and nearly none is theirs. The guard on an
 * `elsewhere run` reads the command first, as though this machine
 * were the person's own, and asks the config, and this machine's
 * name, only for one it would refuse there. The guard on a heavy
 * build can't know one before it knows the builders, so it asks the
 * config first, one file's read, and reads the command by what it
 * tells. Either way the config is read each time, so one set or
 * mended while a session runs counts at its next such call. Both are
 * handed one reader of the config (`refuseWorkOnOwnMachine`), so one
 * that can't be read is said once between them.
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
	elsewhereHereRefusal,
	namesElsewhere,
} from "../../lib/internal/priority/elsewhere-here.ts";
import { placedFarNow } from "../../lib/internal/priority/send.ts";
import {
	type OwnMachine,
	ownMachineOf,
} from "../../lib/internal/priority/told-own-machine.ts";
import {
	type ToldWorkplace,
	toldWorkplace,
} from "../../lib/internal/priority/told-workplace.ts";
import { offeredShellEnvironment } from "../../lib/internal/shell/environment.ts";
import { isOwnMachine } from "../../lib/internal/workplace/workplace.ts";

/**
 * A machine that is its own person's, whatever it is called: what a
 * command is read as before the config is asked, to learn whether it
 * would be refused there at all.
 */
const AS_OWN = { machine: "own", ownMachine: "own" } as const;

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

/** What the guard on an `elsewhere run` reads of the session and of elsewhere. */
export interface ElsewhereAsked {
	/** The quest the session's commands are given, if any. */
	quest(): string | undefined;
	/**
	 * Whether elsewhere places a quest's run of a kind on another machine
	 * now, or nothing when it gave no answer.
	 */
	placedFar(kind: string, quest: string): Promise<boolean | undefined>;
}

/** The session's own quest, and elsewhere as it answers. */
const ELSEWHERE_ASKED: ElsewhereAsked = {
	quest: () => offeredShellEnvironment().PI_QUEST,
	placedFar: (kind, quest) => placedFarNow(kind, quest),
};

/**
 * Refuse an `elsewhere run` that would run on the person's own
 * machine, naming a cloud machine; one that leaves goes ahead.
 * `machine` is this machine's name as it is read now.
 */
export function refuseElsewhereHere(
	pi: Pick<ExtensionAPI, "on">,
	machine: () => string,
	asked: ElsewhereAsked,
	own: OwnMachine,
): void {
	declareGuards(GUARDS.elsewhereHere);
	pi.on("tool_call", async (event, ctx) => {
		if (!isToolCallEventType("bash", event)) return;
		const command = event.input.command;
		// The cheap readings first: every shell call passes here, and
		// nearly none names elsewhere. One that does is read as on the
		// person's own machine with every kind placed here, the reading
		// that refuses most, so the config is asked only for a run some
		// answer of elsewhere's would refuse.
		if (!namesElsewhere(command)) return;
		const quest = asked.quest();
		const session = quest ? { quest } : {};
		const atWorst = { ...AS_OWN, ...session, placedFar: () => false };
		if (elsewhereHereRefusal(command, atWorst) === undefined) return;
		const here = machine();
		const ownMachine = await own(ctx);
		if (!isOwnMachine(here, ownMachine)) return;
		const where = { machine: here, ownMachine, ...session };
		// Judged once as though every kind left, which names the kinds
		// whose placing decides: a run refused whatever elsewhere says, or
		// one that needs no answer, asks it nothing.
		const kinds = new Set<string>();
		let reason = elsewhereHereRefusal(command, {
			...where,
			placedFar: (kind) => {
				kinds.add(kind);
				return true;
			},
		});
		if (reason === undefined && quest && kinds.size > 0) {
			// Asked together, each kind once, so a run is judged on where
			// elsewhere places it now; no answer is said as none.
			const far = new Map(
				await Promise.all(
					[...kinds].map(
						async (kind) =>
							[
								kind,
								await asked.placedFar(kind, quest).catch(() => undefined),
							] as const,
					),
				),
			);
			reason = elsewhereHereRefusal(command, {
				...where,
				placedFar: (kind) => far.get(kind),
			});
		}
		return refusalUnder(
			GUARDS.elsewhereHere.name,
			reason ? { block: true, reason } : undefined,
			"An elsewhere run on this machine",
			command,
		);
	});
}

/** What the two guards read of this machine and its session. */
interface OwnMachineReads {
	/** This machine's name, as it is read now. */
	readonly machine?: () => string;
	/** The session's quest and elsewhere's answers. */
	readonly asked?: ElsewhereAsked;
	/** The place, as this machine's config tells it. */
	readonly place?: ToldWorkplace;
}

/**
 * Refuse work on the person's own machine: both guards, handed one
 * reader of the config, so one that can't be read is said once between
 * them however many of them a command passes.
 */
export function refuseWorkOnOwnMachine(
	pi: Pick<ExtensionAPI, "on">,
	reads: OwnMachineReads = {},
): void {
	const machine = reads.machine ?? (() => thisMachine());
	const place = reads.place ?? toldWorkplace();
	refuseHeavyBuildsHere(pi, machine, place);
	refuseElsewhereHere(
		pi,
		machine,
		reads.asked ?? ELSEWHERE_ASKED,
		ownMachineOf(place),
	);
}
