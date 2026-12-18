/**
 * Model roles, of two kinds. Derived from what a provider's registry
 * actually exposes: which models are archaic, and which of the rest
 * are premium, primary and light. And named at a session's start: the
 * kinds of work a session is started for, the table that names each
 * kind's models, and what a kind runs on on a machine. And said by a
 * session that hands work on: the kinds it names, the role each
 * folds to, the kind a start's seed hands its session, and whether
 * this pi holds the roles as models.
 */

export {
	type ArchaicFinding,
	findArchaic,
} from "./archaic.ts";
export { levelAsked, modelAsked } from "./asked.ts";
export {
	deriveRoles,
	type RoleAssignment,
} from "./derive.ts";
export {
	handKind,
	isKindHanded,
	KIND_HANDED,
	type KindHanded,
	seedKind,
} from "./handed.ts";
export {
	isWorkKind,
	KIND_SAYS,
	roleOfKind,
	WORK_KINDS,
	type WorkKind,
} from "./kinds.ts";
export type { RoleModel } from "./model.ts";
export { unnamedRole } from "./named.ts";
export { rolesHeld, rolesRegistered } from "./registered.ts";
export {
	type SettledRoles,
	settledRoles,
	shippedRoles,
} from "./settled.ts";
export {
	candidateFrom,
	candidateWord,
	isWorkRole,
	parseRolesTable,
	ROLE_PROVIDER,
	type RoleCandidate,
	type RolesTable,
	resolveRole,
	WORK_ROLE_NAMES,
	WORK_ROLES,
	type WorkRole,
} from "./work.ts";
