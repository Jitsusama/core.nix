/**
 * A made-up host of changes, for the tests of the change reader and
 * of the register a host tells its reads through: its changes are
 * those of one repository, read by a tool of its own and by one
 * command, as another package's host would tell its own.
 */
import type {
	ChangeRead,
	ChangeReadHost,
} from "../../lib/change-reads/index.ts";

/** The change `number` of the made-up host's one repository. */
export const skiff = (number: string | number): ChangeRead => ({
	unit: `changes/shoal/tideline/skiff/${number}`,
	label: `tideline/skiff#${number}`,
});

/** A unit of the made-up host's, its group the change's number. */
const UNIT = /^changes\/shoal\/tideline\/skiff\/(\d+)$/;

/** The made-up host's command: `tern view N`. */
const VIEW = /\btern view (\d+)\b/g;

/**
 * The made-up host: its tool `shoal_change` reads each change its
 * `numbers` name, and its command `tern view N` reads change N.
 */
export const SHOAL: ChangeReadHost = {
	id: "shoal",
	reads(tool, input) {
		if (tool === "shoal_change" && Array.isArray(input.numbers)) {
			return input.numbers.map((number) => skiff(String(number)));
		}
		return tool === "bash" && typeof input.command === "string"
			? [...input.command.matchAll(VIEW)].map(([, number = ""]) =>
					skiff(number),
				)
			: [];
	},
	readOf(unit) {
		const [, number] = UNIT.exec(unit) ?? [];
		return number === undefined ? undefined : skiff(number);
	},
};
