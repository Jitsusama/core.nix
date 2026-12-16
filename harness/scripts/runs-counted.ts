/**
 * The day's runs across machines as a count a run asked from another
 * machine may read.
 */

import type { Counted } from "./counts-shared.ts";
import type { RunsReport } from "./runs-by-pair.ts";

export function whyWord(_why: string): string {
	return "";
}

export function runsCounted(
	_report: RunsReport,
	day: string,
	_machines: ReadonlySet<string> | undefined,
): Counted {
	return { name: "runs-by-pair", day, rows: [] };
}
