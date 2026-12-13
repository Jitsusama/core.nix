/**
 * The person's own machine, as the guards that refuse work there ask
 * it: the name this machine's config tells, read at each asking
 * (`told-workplace.ts`, which says what a machine told none, and one
 * whose config can't be read, does instead).
 */

import type { AsideContext } from "../../ui/aside.ts";
import {
	type SettledWorkplace,
	settledWorkplace,
} from "../workplace/workplace.ts";
import { type ToldWorkplace, toldWorkplace } from "./told-workplace.ts";

/** The person's own machine, as a guard asks it for a call. */
export type OwnMachine = (ctx: AsideContext) => Promise<string | undefined>;

/** The person's own machine, of the place `told` reads. */
export function ownMachineOf(told: ToldWorkplace): OwnMachine {
	return async (ctx) => (await told(ctx)).ownMachine;
}

/**
 * The person's own machine as this machine's config tells it now, by a
 * reader of its own. Hand one to every guard that asks, so a config
 * that can't be read is said once between them.
 */
export function toldOwnMachine(
	place: () => Promise<SettledWorkplace> = settledWorkplace,
): OwnMachine {
	return ownMachineOf(toldWorkplace(place));
}
