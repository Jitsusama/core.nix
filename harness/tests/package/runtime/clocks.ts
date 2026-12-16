/**
 * Reads the number each of a file's constants says, and weighs what the
 * package's code says against its table of clocks, paces and bounds
 * (`data/clocks.json`), for `every-clock-has-its-row.test.ts`.
 *
 * A constant's number is read from its source, never by loading the
 * module: a literal, or arithmetic over literals and the file's own
 * constants, as `6 * 60 * 1000` or `24 * HOUR_MS`. Anything else, a call,
 * an imported name, a bigint, an object of numbers, is not read, and a
 * row can't yet be written for it.
 */
import { parse } from "@babel/parser";

type Node = Record<string, unknown> & { type: string };

function node(value: unknown): value is Node {
	return (
		!!value &&
		typeof value === "object" &&
		"type" in value &&
		typeof value.type === "string"
	);
}

/** A constant's name as the package writes one: capitals, digits and underscores. */
const CONSTANT = /^[A-Z][A-Z0-9_]*$/;

/** What a name ends in when it is named like a clock or a pace. */
const CLOCK = /(?:_MS|_AN_HOUR|_A_DAY)$/;

/**
 * What a name ends in when it says how many of a finer unit make a
 * millisecond, as `NS_PER_MS`: a conversion, which bounds nothing.
 */
const CONVERSION = /_PER_MS$/;

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/**
 * The names that say a unit of time in milliseconds and no bound, each
 * with the number it must say. One needs no row, since it bounds
 * nothing, and is held to its unit instead.
 */
const UNITS: Readonly<Record<string, number>> = {
	SECOND_MS: SECOND,
	MINUTE_MS: MINUTE,
	HOUR_MS: HOUR,
	DAY_MS: DAY,
	WEEK_MS: 7 * DAY,
};

/** The units a row may say a time in, each in milliseconds. */
const TIME_UNITS: Readonly<Record<string, number>> = {
	ms: 1,
	s: SECOND,
	min: MINUTE,
	h: HOUR,
	d: DAY,
};

/** Where the table is, for the words a fault says. */
const TABLE = "data/clocks.json";

/** Where the waiting list is, for the words a fault says. */
const WAITING = "tests/package/runtime/clocks-waiting.txt";

/** Whether a constant's name reads as a clock's or a pace's. */
export function namedLikeAClock(name: string): boolean {
	return CLOCK.test(name) && !CONVERSION.test(name);
}

/** The initializer of every constant a file declares, at any depth, in order. */
function declared(source: string): [name: string, init: unknown][] {
	const file = parse(source, {
		sourceType: "unambiguous",
		plugins: ["typescript"],
	});
	const found: [string, unknown][] = [];
	function walk(value: unknown): void {
		if (Array.isArray(value)) {
			for (const each of value) walk(each);
			return;
		}
		if (!node(value)) return;
		if (value.type === "VariableDeclaration" && value.kind === "const") {
			const declarators = Array.isArray(value.declarations)
				? value.declarations
				: [];
			for (const declarator of declarators) {
				if (!node(declarator) || !node(declarator.id)) continue;
				const name = declarator.id.name;
				if (typeof name === "string" && CONSTANT.test(name)) {
					found.push([name, declarator.init]);
				}
			}
		}
		for (const [key, child] of Object.entries(value)) {
			if (key !== "loc" && key !== "extra") walk(child);
		}
	}
	walk(file.program);
	return found;
}

/** What two numbers make under one of arithmetic's signs. */
function reckoned(
	sign: unknown,
	left: number,
	right: number,
): number | undefined {
	switch (sign) {
		case "+":
			return left + right;
		case "-":
			return left - right;
		case "*":
			return left * right;
		case "/":
			return left / right;
		case "**":
			return left ** right;
		default:
			return undefined;
	}
}

/**
 * The number each constant of a file says, by name: one entry for each
 * place the name is declared, and `undefined` where what it is set to is
 * not arithmetic this reads.
 */
export function constantsSaid(
	source: string,
): Map<string, (number | undefined)[]> {
	const all = declared(source);
	const first = new Map<string, unknown>();
	for (const [name, init] of all) {
		if (!first.has(name)) first.set(name, init);
	}
	const reading = new Set<string>();
	function numberOf(value: unknown): number | undefined {
		if (!node(value)) return undefined;
		switch (value.type) {
			case "NumericLiteral":
				return typeof value.value === "number" ? value.value : undefined;
			case "TSAsExpression":
			case "TSSatisfiesExpression":
			case "ParenthesizedExpression":
				return numberOf(value.expression);
			case "UnaryExpression": {
				const of = numberOf(value.argument);
				if (of === undefined) return undefined;
				if (value.operator === "-") return -of;
				return value.operator === "+" ? of : undefined;
			}
			case "BinaryExpression": {
				const left = numberOf(value.left);
				const right = numberOf(value.right);
				if (left === undefined || right === undefined) return undefined;
				return reckoned(value.operator, left, right);
			}
			case "Identifier": {
				const name = value.name;
				// A name set to itself by way of others says no number.
				if (typeof name !== "string" || reading.has(name)) return undefined;
				reading.add(name);
				const said = numberOf(first.get(name));
				reading.delete(name);
				return said;
			}
			default:
				return undefined;
		}
	}
	const said = new Map<string, (number | undefined)[]>();
	for (const [name, init] of all) {
		const number = numberOf(init);
		said.set(name, [
			...(said.get(name) ?? []),
			number !== undefined && Number.isFinite(number) ? number : undefined,
		]);
	}
	return said;
}

/** A row of the table: one clock, pace or bound the package's code keeps. */
interface Row {
	/** The constant's name in source. */
	readonly name: string;
	/** The file that declares it, by its path from the package's top. */
	readonly where: string;
	/** Its number, in `unit`. */
	readonly number: number;
	/** What the number counts: a unit of time, or words for anything else. */
	readonly unit: string;
	/** Why it is that number, or what it bounds. */
	readonly why: string;
}

/** Whether `value` is a row, every field of its kind and said. */
function isRow(value: unknown): value is Row {
	if (typeof value !== "object" || value === null) return false;
	const row: Record<string, unknown> = { ...value };
	const words = ["name", "where", "unit", "why"].every(
		(field) => typeof row[field] === "string" && row[field].trim() !== "",
	);
	return words && typeof row.number === "number" && Number.isFinite(row.number);
}

/** The table's rows, and a fault for each entry that is no row. */
function rowsOf(table: unknown): { rows: Row[]; faults: string[] } {
	const entries =
		typeof table === "object" && table !== null && "rows" in table
			? table.rows
			: undefined;
	if (!Array.isArray(entries)) {
		return {
			rows: [],
			faults: [
				`${TABLE} holds no list of rows: write it as { "version": 1, "rows": [...] }`,
			],
		};
	}
	const rows: Row[] = [];
	const faults: string[] = [];
	for (const entry of entries) {
		if (isRow(entry)) rows.push(entry);
		else {
			faults.push(
				`${TABLE} holds ${JSON.stringify(entry)}, which is no row: say its name, where, number, unit and why`,
			);
		}
	}
	return { rows, faults };
}

/** A row's key, and a waiting line: the file, a space, the name. */
function keyOf(where: string, name: string): string {
	return `${where} ${name}`;
}

/** Whether two numbers are one, past what arithmetic in floats loses. */
function same(one: number, other: number): boolean {
	return Math.abs(one - other) <= 1e-9 * Math.max(1, Math.abs(one));
}

/** What a row says its constant's number is, as source would say it. */
function inSource(row: Row): number | undefined {
	if (!row.name.endsWith("_MS")) return row.number;
	const unit = TIME_UNITS[row.unit];
	return unit === undefined ? undefined : row.number * unit;
}

/** What is wrong with one row, set against what its file says. */
function rowFaults(
	row: Row,
	said: ReadonlyMap<
		string,
		ReadonlyMap<string, readonly (number | undefined)[]>
	>,
): string[] {
	const at = `${row.where} ${row.name}`;
	const file = said.get(row.where);
	if (file === undefined) {
		return [
			`${TABLE} has a row for ${at}, and the package has no code file ${row.where}: say where the constant lives now, or take the row out with the constant`,
		];
	}
	const numbers = file.get(row.name);
	if (numbers === undefined) {
		return [
			`${TABLE} has a row for ${at}, and ${row.where} declares no constant ${row.name}: name it as it is now, or take the row out with the constant`,
		];
	}
	const wanted = inSource(row);
	if (wanted === undefined) {
		return [
			`${TABLE} says ${at} in "${row.unit}", and a constant named _MS is said in one of ${Object.keys(TIME_UNITS).join(", ")}`,
		];
	}
	return numbers.flatMap((number) => {
		if (number === undefined) {
			return [
				`${at} is set to something the rule can't read as a number: say it as arithmetic over numbers and the file's own constants`,
			];
		}
		if (same(number, wanted)) return [];
		return [
			`${at} says ${number} and its row in ${TABLE} says ${row.number} ${row.unit}: change the row's number in the change that changes the constant, and its why with it`,
		];
	});
}

/** The lines of `lines` that come before the line ahead of them, or say it again. */
function outOfOrder(lines: readonly string[]): string[] {
	return lines.filter((line, at) => at > 0 && line <= (lines[at - 1] ?? ""));
}

/**
 * Everything wrong between the table, the waiting list and the code: a
 * fault a line, each saying what to do. `said` is what every code file's
 * constants say ({@link constantsSaid}), by the file's path from the
 * package's top; `waiting` is the waiting list's lines, a file and a
 * name each.
 */
export function clockFaults(
	table: unknown,
	waiting: readonly string[],
	said: ReadonlyMap<
		string,
		ReadonlyMap<string, readonly (number | undefined)[]>
	>,
): string[] {
	const { rows, faults } = rowsOf(table);
	const rowed = rows.map((row) => keyOf(row.where, row.name));
	for (const key of outOfOrder(rowed)) {
		faults.push(
			`${TABLE} has the row for ${key} out of order or twice: rows go by where, then name, once each`,
		);
	}
	for (const row of rows) faults.push(...rowFaults(row, said));

	for (const line of outOfOrder(waiting)) {
		faults.push(
			`${WAITING} has the line "${line}" out of order or twice: lines are sorted, once each`,
		);
	}
	const held = new Set(rowed);
	const waits = new Set(waiting);
	const clocks = new Set<string>();
	for (const [where, constants] of said) {
		for (const [name, numbers] of constants) {
			if (!namedLikeAClock(name)) continue;
			const unit = UNITS[name];
			if (unit !== undefined) {
				if (!numbers.every((number) => number === unit)) {
					faults.push(
						`${where} ${name} is named as a unit and doesn't say ${unit}: say the unit's own number, or give the constant a name of its own and a row`,
					);
				}
				continue;
			}
			const key = keyOf(where, name);
			clocks.add(key);
			if (!held.has(key) && !waits.has(key)) {
				faults.push(
					`${key} is named like a clock and has no row: add one to ${TABLE} saying its number, unit and why`,
				);
			}
		}
	}
	for (const line of waiting) {
		if (held.has(line)) {
			faults.push(
				`${WAITING} still lists "${line}", which has its row now: take the line off`,
			);
		} else if (!clocks.has(line)) {
			faults.push(
				`${WAITING} lists "${line}", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row`,
			);
		}
	}
	return faults;
}
