/**
 * The fence an arriving session's trees are made inside.
 *
 * The node starts an arrival with `PI_SANDBOX` set to the fence it
 * holds for the session, the stricter of what the session's presence
 * claimed and what the nodes saw, and the done file names the fence
 * the harness carried ([`fence.ts`](fence.ts)). The stricter of the
 * two is laid: the done file is the session's own words, so it may
 * tighten what the node says and never loosen it. Where both say none
 * the arrival runs its trees' git as it always has.
 *
 * An arrival loads no pi, so the fence's runs start in the system's
 * own bash (profile-bash.ts), and the fence is drawn from this
 * process's environment as a pi draws its own (`sandboxFor`), with
 * the kind laid named in it.
 */

import type { FenceKind } from "../../mesh/presence.ts";
import { SANDBOX_VARIABLE, sandboxFor } from "../sandbox/sandbox.ts";
import { systemShell } from "../shell/profile-bash.ts";
import type { ArrivalFence } from "./arrive-tree.ts";
import { fenceKindOf, sandboxAsking } from "./fence.ts";
import { fencedFor } from "./fenced-run.ts";

/** How tight each kind is, loosest first. */
const TIGHTNESS: readonly FenceKind[] = ["none", "fence", "strict"];

/** The stricter of what the node set and what the done file names. */
export function arrivalFenceKind(
	set: FenceKind,
	named: FenceKind | undefined,
): FenceKind {
	return named !== undefined &&
		TIGHTNESS.indexOf(named) > TIGHTNESS.indexOf(set)
		? named
		: set;
}

/**
 * The runs of `session` inside its fence on this machine, for an
 * arrival whose done file names the fence `named` and whose
 * environment is `env`; nothing where neither names one. Each fence
 * is laid standing in the folder asked for, and answers nothing where
 * this machine can lay none, which its caller refuses a tree for. The
 * shell is asked for as a fence is laid, so a machine with none says
 * so there, where a run would only fail to start.
 */
export function arrivalFence(
	session: string,
	named: FenceKind | undefined,
	env: NodeJS.ProcessEnv = process.env,
): ArrivalFence | undefined {
	const kind = arrivalFenceKind(fenceKindOf(env), named);
	if (kind === "none") return undefined;
	return {
		strict: kind === "strict",
		at: async (folder) => {
			systemShell();
			return fencedFor(
				{ session, cwd: folder },
				sandboxFor({ ...env, [SANDBOX_VARIABLE]: sandboxAsking(kind) }),
				systemShell,
			);
		},
	};
}
