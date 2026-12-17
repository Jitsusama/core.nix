/**
 * What `/model-roles` reads of a session: what each kind of work runs
 * on here, and premium, primary and light per provider with the
 * archaic audit, both from the live registry.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	type ArchaicFinding,
	deriveRoles,
	findArchaic,
	type RoleAssignment,
} from "../../lib/roles/index.ts";
import {
	plainModels,
	type RolesDeps,
	type RunsOn,
	resolvedHere,
} from "./started.ts";

/** A session's reading of its models' roles. */
export interface ModelRolesReading {
	/** What each kind of work runs on, in the order the kinds are said. */
	readonly work: readonly RunsOn[];
	/** Why this machine's own rows of the roles table aren't read, where they can't be. */
	readonly warning?: string;
	readonly roles: readonly RoleAssignment[];
	readonly archaic: readonly ArchaicFinding[];
}

/**
 * Read the roles for the session `ctx` is of. The kinds of work are
 * listed in the registry as models too, and are left out of the
 * derivation: one prices nothing, so it would rank as every provider's
 * lightest model.
 */
export async function readModelRoles(
	ctx: ExtensionContext,
	deps?: RolesDeps,
): Promise<ModelRolesReading> {
	const models = plainModels(ctx.modelRegistry.getAvailable()).map(
		({ id, provider, cost }) => ({ id, provider, cost }),
	);
	const archaic = findArchaic(models);
	const archaicIds = new Set(archaic.map((finding) => finding.id));
	const roles = deriveRoles(
		models.filter((model) => !archaicIds.has(model.id)),
	);
	const { resolved, warning } = await resolvedHere(ctx, deps);
	return {
		work: resolved,
		roles,
		archaic,
		...(warning === undefined ? {} : { warning }),
	};
}
