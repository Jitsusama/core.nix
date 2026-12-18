/** A supervisor under test keeping a warm spare, on clocks short enough for its cases to settle in milliseconds. */
import { spareMarks } from "../../../../host/service/spare.ts";
import { slotNamed, superviseAgain } from "./supervised-children.ts";

/** How soon a spare starts after an adopt or a take, in these cases. */
export const SPARE_AFTER_MS = 30;
/** How often the supervisor looks at its spare, in these cases. */
export const SPARE_CHECK_MS = 50;
/** Long enough for any spare these cases start to have started and warmed. */
export const SETTLED_MS = 600;

/** A supervisor keeping spares while `wanted` says so. */
export function keepingSpares(wanted: () => boolean = () => true): void {
	superviseAgain({
		clocks: {
			spares: wanted,
			spareAfterMs: SPARE_AFTER_MS,
			spareCheckMs: SPARE_CHECK_MS,
		},
	});
}

/** The mark a warm spare in `unit` writes once it is warm. */
export function warmMark(unit: string): string {
	return spareMarks(slotNamed(unit).file).warm;
}
