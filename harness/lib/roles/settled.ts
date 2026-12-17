/**
 * This machine's roles table: the one the package ships, with each row
 * the machine's own config names laid over it.
 *
 * One table serves every machine, since each row is a list a machine
 * takes the first of that it can ask. A machine that wants a role on
 * another model says that role's row in the `roles` section of the
 * package's config, in the table's own shape:
 *
 *     "sections": { "roles": { "table": {
 *       "watch": ["anthropic/claude-opus-5-5:medium"] } } }
 *
 * A row named there replaces the shipped row whole, and an empty one
 * leaves the role to what the machine starts a session on with no
 * model named. A role it leaves out keeps the shipped row.
 */

import { readFileSync } from "node:fs";
import {
	type ConfigLoadResult,
	getSection,
	loadPackageConfig,
	type SectionParse,
} from "../internal/config/loader.ts";
import { parseRolesTable, type RolesTable } from "./work.ts";

/** The section of the package's config a machine's own rows are in. */
export const ROLES_SECTION = "roles";

/** Where the package keeps the table it ships. */
const SHIPPED_FILE = new URL("../../data/roles.json", import.meta.url);

/**
 * The table the package ships, read as the file holds it. A file the
 * reader refuses throws, saying why: it ships with the package, so it
 * is the package's fault and not a machine's to run without.
 */
export function shippedRoles(
	text: string = readFileSync(SHIPPED_FILE, "utf8"),
): RolesTable {
	const parsed = parseRolesTable(JSON.parse(text), "data/roles.json");
	if (!parsed.ok) throw new Error(parsed.error);
	return parsed.value;
}

/** Read the section, absent or not. An absent one names no row. */
export const parseRolesSettings: SectionParse<RolesTable> = (value) =>
	parseRolesTable(value, ROLES_SECTION);

/** A machine's table, and why its own rows aren't read where they can't be. */
export interface SettledRoles {
	readonly table: RolesTable;
	/** Why the config's rows aren't taken, where it holds some that can't be read. */
	readonly warning?: string;
}

/**
 * The shipped table under the rows the package's config holds. A
 * config or a section that can't be read lays nothing over it and is
 * said as a warning, so a role still resolves as the package ships it.
 * So is a `roles` written at the config's root, beside `sections`,
 * which nothing reads.
 * Both files are read at each ask, which a session makes as it starts
 * on a role and when it is asked what the roles run on.
 */
export async function settledRoles(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
	shipped: () => RolesTable = shippedRoles,
): Promise<SettledRoles> {
	const loaded = await load();
	if (!loaded.ok) return { table: shipped(), warning: loaded.error };
	const section = getSection(loaded.config, ROLES_SECTION, parseRolesSettings);
	const table = { ...shipped(), ...section.value };
	if (section.warning !== undefined) {
		return {
			table,
			warning: `the ${ROLES_SECTION} section of ${loaded.path} is not read: ${section.warning}`,
		};
	}
	if (loaded.strays?.includes(ROLES_SECTION)) {
		return {
			table,
			warning: `${loaded.path} holds ${ROLES_SECTION} beside sections, where nothing reads it: write it inside sections`,
		};
	}
	return { table };
}
