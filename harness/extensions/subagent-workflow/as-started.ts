/**
 * What starts an unisolated subagent as its session was started, where
 * the session was told what to load on its command line.
 *
 * An unisolated child is meant to load what its session loads: its
 * guards, its bash and every tool an extension registers. It is started
 * as a plain pi, which reads the person's settings, so that holds only
 * where the settings are what the session loaded from. A session
 * started with `--no-extensions` and each extension named, as a cloud
 * machine's launcher starts one, loads nothing its settings name, and
 * there the settings name none. Its unisolated child loaded none of the
 * session's extensions, so a job naming a tool one of them registers
 * had no tool at all. Such a child is started as its session was: with
 * `--no-extensions`, and each extension and skill the session's command
 * line named, in its order, before the job's own.
 *
 * A session started without `--no-extensions` loaded what its settings
 * name, which its child reads too, so its children start as before.
 *
 * Only where the children run unfenced. A fenced session's child loads
 * its code outside the fence, and what a command line names is held to
 * no folder the fence keeps, so a fenced session's children are left to
 * its gate (`installed-only.ts`), which starts no unisolated child
 * whose settings name no harness. Its refusal then says who is handed
 * them.
 */

import { existsSync } from "node:fs";
import { isAbsolute, resolve } from "node:path";
import { parseArgs } from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import type { FleetAssignment } from "./run.ts";

/** What a session's own command line named for it to load. */
export interface StartedWith {
	/** Each extension named with `-e`, a path named from its folder made whole. */
	readonly extensions: readonly string[];
	/** Each skill named with `--skill`, made whole the same way. */
	readonly skills: readonly string[];
}

/**
 * What this session's command line named for it to load, where it was
 * started with `--no-extensions`, and nothing where it wasn't, or where
 * pi's own parser can't read the words. `cwd` is the session's folder,
 * which a path named without its root is read from. A host's
 * conversations share a process whose command line is the host's, so a
 * hosted one reads none.
 */
export function startedWith(
	cwd: string | undefined,
	args: readonly string[] = hosted() ? [] : process.argv.slice(2),
): StartedWith | undefined {
	let extensions: readonly string[];
	let skills: readonly string[];
	try {
		const parsed = parseArgs([...args]);
		if (parsed.noExtensions !== true) return undefined;
		extensions = parsed.extensions ?? [];
		skills = parsed.skills ?? [];
	} catch {
		// Words pi's parser can't read name nothing a child could load.
		return undefined;
	}
	// A child starts in its job's folder, not this one, so a path named
	// from here is handed on whole. A name that is no path here, such as
	// `builtin:mcp`, goes on as it was said.
	const whole = (named: string): string => {
		if (cwd === undefined || isAbsolute(named)) return named;
		const here = resolve(cwd, named);
		return existsSync(here) ? here : named;
	};
	return { extensions: extensions.map(whole), skills: skills.map(whole) };
}

/** `own`, then each of `named` it doesn't hold, or nothing when both are empty. */
function ahead(
	own: readonly string[],
	named: readonly string[] | undefined,
): string[] | undefined {
	const all = [...own, ...(named ?? []).filter((one) => !own.includes(one))];
	return all.length > 0 ? all : undefined;
}

/**
 * Each unisolated assignment started as this session was, where it was
 * started with `--no-extensions` (`own` says what with) and its
 * children run unfenced (`sandbox` undefined); every other assignment
 * as it is.
 */
export function asStarted(
	assignments: readonly FleetAssignment[],
	sandbox: string | undefined,
	own: StartedWith | undefined,
): FleetAssignment[] {
	if (sandbox !== undefined || own === undefined) return [...assignments];
	return assignments.map(({ spec, job }) => {
		if (job.isolated !== false) return { spec, job };
		const extraExtensions = ahead(own.extensions, job.extraExtensions);
		const extraSkills = ahead(own.skills, job.extraSkills);
		return {
			spec,
			job: {
				...job,
				namedExtensionsOnly: true,
				...(extraExtensions ? { extraExtensions } : {}),
				...(extraSkills ? { extraSkills } : {}),
			},
		};
	});
}

/**
 * What a fenced session's refusal of an unisolated child adds where the
 * session was started with `--no-extensions`: who is handed what its
 * command line named, and so where such a child starts.
 */
export function fencedAsStarted(own: StartedWith | undefined): string {
	return own === undefined
		? ""
		: " This session's own extensions were named as it was started, and only a session whose subagents run unfenced hands those to an unisolated one; ask for the subagent from a session that runs unfenced.";
}
