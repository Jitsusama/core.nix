/**
 * Reads the number each constant of the package's code says, and weighs
 * what the code says against its table of clocks, paces and bounds
 * (a row a file under `data/clocks/`, and the rows `data/clocks.json`
 * still holds), for `every-clock-has-its-row.test.ts`.
 *
 * A constant's number is read from its source, never by loading the
 * module: a literal, or arithmetic over literals and other constants by
 * name, as `6 * 60 * 1000` or `24 * HOUR_MS`. A name is followed to a
 * constant declared at the top of the same file, or imported by name
 * from a file of the package, so a number said once and borrowed is
 * read wherever it is borrowed. Anything else, a call, a bigint, an
 * object of numbers, a name from outside the package, is not read, and
 * a row can't yet be written for it. Nor is a name inside a function
 * followed: which declaration it means there is the scope's to say,
 * and this reads no scopes.
 *
 * A script's constant is read by its line: in a `.sh` or `.bash` file,
 * a name in capitals set at the left margin, its number the digits it
 * is set to where the line holds nothing else but a comment. A name
 * set inside a function, by a command or from another name is not a
 * number this reads, and a line of a here-document that looks like one
 * is read as one.
 */
import { posix } from "node:path";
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
const UNITS: ReadonlyMap<string, number> = new Map([
	["SECOND_MS", SECOND],
	["MINUTE_MS", MINUTE],
	["HOUR_MS", HOUR],
	["DAY_MS", DAY],
	["WEEK_MS", 7 * DAY],
]);

/** The units a row may say a time in, each in milliseconds. */
const TIME_UNITS: ReadonlyMap<string, number> = new Map([
	["ms", 1],
	["s", SECOND],
	["min", MINUTE],
	["h", HOUR],
	["d", DAY],
]);

/** A file read as a script, by its line and not as a module. */
const SCRIPT = /\.(?:sh|bash)$/;

/**
 * A script's line that sets a constant at the left margin: what may
 * come before the name, the name, and what it is set to.
 */
const SCRIPT_SETS =
	/^(?:(?:readonly|export)[ \t]+|declare[ \t]+-r[ \t]+)?([A-Z][A-Z0-9_]*)=(.*)$/;

/** What a script's constant is set to when it is a number: digits, then at most a comment. */
const SCRIPT_NUMBER = /^(\d+)[ \t]*(?:#.*)?$/;

/** The table's version this rule reads. */
const VERSION = 1;

/** Where the rows not yet in files of their own are, for the words a fault says. */
const TABLE = "data/clocks.json";

/** The folder that holds a row a file. */
const ROWS = "data/clocks";

/** Where the waiting list is, for the words a fault says. */
const WAITING = "tests/package/runtime/clocks-waiting.txt";

/** Whether a constant's name reads as a clock's or a pace's. */
export function namedLikeAClock(name: string): boolean {
	return CLOCK.test(name) && !CONVERSION.test(name);
}

/** A constant a file declares, and whether at the file's top. */
interface Declared {
	readonly name: string;
	readonly init: unknown;
	readonly top: boolean;
}

/** A name a file imports: the file it comes from and its name there. */
interface Borrowed {
	readonly from: string;
	readonly name: string;
}

/** What one file declares and imports, as far as a number is read. */
interface FileRead {
	/** Every constant it declares, at any depth, in order. */
	readonly declared: readonly Declared[];
	/** What each constant at its top is set to, by name. */
	readonly top: ReadonlyMap<string, unknown>;
	/** The names it imports from the package's own files, by their name here. */
	readonly imports: ReadonlyMap<string, Borrowed>;
}

/** The constants one declaration makes, as `[name, init]`. */
function declarators(statement: unknown): [name: string, init: unknown][] {
	if (
		!node(statement) ||
		statement.type !== "VariableDeclaration" ||
		statement.kind !== "const" ||
		!Array.isArray(statement.declarations)
	) {
		return [];
	}
	return statement.declarations.flatMap(
		(declarator: unknown): [string, unknown][] => {
			if (!node(declarator) || !node(declarator.id)) return [];
			const name = declarator.id.name;
			return typeof name === "string" && CONSTANT.test(name)
				? [[name, declarator.init]]
				: [];
		},
	);
}

/** The names a statement imports from a file beside this one, by their name here. */
function imported(statement: Node, file: string): [string, Borrowed][] {
	const source = node(statement.source) ? statement.source.value : undefined;
	if (typeof source !== "string" || !source.startsWith(".")) return [];
	const from = posix.normalize(posix.join(posix.dirname(file), source));
	const specifiers = Array.isArray(statement.specifiers)
		? statement.specifiers
		: [];
	return specifiers.flatMap((specifier: unknown): [string, Borrowed][] => {
		if (!node(specifier) || specifier.type !== "ImportSpecifier") return [];
		const there = node(specifier.imported) ? specifier.imported : undefined;
		const name = there?.name ?? there?.value;
		const here = node(specifier.local) ? specifier.local.name : undefined;
		return typeof name === "string" && typeof here === "string"
			? [[here, { from, name }]]
			: [];
	});
}

/** What the file at `file` declares and imports. Throws where it doesn't parse. */
function fileRead(file: string, source: string): FileRead {
	const program = parse(source, {
		sourceType: "unambiguous",
		plugins: ["typescript"],
	}).program;
	const top = new Map<string, unknown>();
	const imports = new Map<string, Borrowed>();
	for (const statement of program.body) {
		if (!node(statement)) continue;
		if (statement.type === "ImportDeclaration") {
			for (const [here, from] of imported(statement, file)) {
				imports.set(here, from);
			}
		}
		const declaration =
			statement.type === "ExportNamedDeclaration"
				? statement.declaration
				: statement;
		for (const [name, init] of declarators(declaration)) top.set(name, init);
	}
	const declared: Declared[] = [];
	function walk(value: unknown): void {
		if (Array.isArray(value)) {
			for (const each of value) walk(each);
			return;
		}
		if (!node(value)) return;
		for (const [name, init] of declarators(value)) {
			declared.push({ name, init, top: top.get(name) === init });
		}
		for (const [key, child] of Object.entries(value)) {
			if (key !== "loc" && key !== "extra") walk(child);
		}
	}
	walk(program);
	return { declared, top, imports };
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

/** The number each constant of each file says, by file and by name. */
type Said = Map<string, Map<string, (number | undefined)[]>>;

/** What a script's constants say, each line that sets one at the margin an entry. */
function scriptSaid(source: string): Map<string, (number | undefined)[]> {
	const constants = new Map<string, (number | undefined)[]>();
	for (const line of source.split("\n")) {
		const [, name, set] = SCRIPT_SETS.exec(line) ?? [];
		if (name === undefined || set === undefined) continue;
		const [, digits] = SCRIPT_NUMBER.exec(set) ?? [];
		constants.set(name, [
			...(constants.get(name) ?? []),
			digits === undefined ? undefined : Number(digits),
		]);
	}
	return constants;
}

/** The same, as the weighing reads it. */
type SaidRead = ReadonlyMap<
	string,
	ReadonlyMap<string, readonly (number | undefined)[]>
>;

/**
 * The number each constant of the code says. `sources` is each code
 * file's text by its path from the package's top. `said` holds, for
 * each file and each constant's name, one entry for each place the name
 * is declared: its number, or `undefined` where what it is set to is
 * not arithmetic this reads. `faults` names each file that doesn't
 * parse, whose constants are then not read at all. A script is read by
 * its lines ({@link scriptSaid}), and so always reads.
 */
export function codeSaid(sources: ReadonlyMap<string, string>): {
	said: Said;
	faults: string[];
} {
	const files = new Map<string, FileRead>();
	const faults: string[] = [];
	for (const [file, source] of sources) {
		if (SCRIPT.test(file)) continue;
		try {
			files.set(file, fileRead(file, source));
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			faults.push(
				`${file} can't be read as code (${why}), so no constant of it is weighed: mend it, or teach the rule its syntax`,
			);
		}
	}
	/** Names being followed, so one set to itself by way of others says no number. */
	const following = new Set<string>();
	function named(file: string, name: string): number | undefined {
		const key = `${file} ${name}`;
		const read = files.get(file);
		if (read === undefined || following.has(key)) return undefined;
		following.add(key);
		const borrowed = read.imports.get(name);
		const number = read.top.has(name)
			? numberOf(read.top.get(name), file, true)
			: borrowed && named(borrowed.from, borrowed.name);
		following.delete(key);
		return number;
	}
	function numberOf(
		value: unknown,
		file: string,
		names: boolean,
	): number | undefined {
		if (!node(value)) return undefined;
		switch (value.type) {
			case "NumericLiteral":
				return typeof value.value === "number" ? value.value : undefined;
			case "TSAsExpression":
			case "TSSatisfiesExpression":
			case "ParenthesizedExpression":
				return numberOf(value.expression, file, names);
			case "UnaryExpression": {
				const of = numberOf(value.argument, file, names);
				if (of === undefined) return undefined;
				if (value.operator === "-") return -of;
				return value.operator === "+" ? of : undefined;
			}
			case "BinaryExpression": {
				const left = numberOf(value.left, file, names);
				const right = numberOf(value.right, file, names);
				if (left === undefined || right === undefined) return undefined;
				return reckoned(value.operator, left, right);
			}
			case "Identifier":
				return names && typeof value.name === "string"
					? named(file, value.name)
					: undefined;
			default:
				return undefined;
		}
	}
	const said: Said = new Map();
	for (const [file, read] of files) {
		const constants = new Map<string, (number | undefined)[]>();
		for (const { name, init, top } of read.declared) {
			const number = numberOf(init, file, top);
			constants.set(name, [
				...(constants.get(name) ?? []),
				number !== undefined && Number.isFinite(number) ? number : undefined,
			]);
		}
		said.set(file, constants);
	}
	for (const [file, source] of sources) {
		if (SCRIPT.test(file)) said.set(file, scriptSaid(source));
	}
	return { said, faults };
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
	const words = ["name", "where", "unit", "why"].every((field) => {
		const said = row[field];
		return typeof said === "string" && said.trim() !== "";
	});
	return words && typeof row.number === "number" && Number.isFinite(row.number);
}

/** The table's rows, and a fault for each entry that is no row. */
function rowsOf(table: unknown): { rows: Row[]; faults: string[] } {
	const held: Record<string, unknown> =
		typeof table === "object" && table !== null ? { ...table } : {};
	if (held.version !== VERSION || !Array.isArray(held.rows)) {
		return {
			rows: [],
			faults: [
				`${TABLE} is not a table this rule reads: write it as { "version": ${VERSION}, "rows": [...] }`,
			],
		};
	}
	const rows: Row[] = [];
	const faults: string[] = [];
	for (const entry of held.rows) {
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

/**
 * The waiting line that names a file's constant by the file's folder,
 * ending `/`, and not by the file. It is for the file whose own name a
 * list under `tests/` may not say, and stands for one constant alone.
 */
function folderKeyOf(where: string, name: string): string {
	return keyOf(where.slice(0, where.lastIndexOf("/") + 1), name);
}

/**
 * The file a constant's row is kept in: its code file's path with `+`
 * for each `/`, a `+`, and its name. Two changes that each add a clock
 * then add two files, and git joins them with nothing to settle, where
 * two rows added to one table met at the same line.
 */
export function rowFileOf(where: string, name: string): string {
	return `${ROWS}/${where.replaceAll("/", "+")}+${name}.json`;
}

/** Whether two numbers are one, past what arithmetic in floats loses. */
function same(one: number, other: number): boolean {
	return Math.abs(one - other) <= 1e-9 * Math.max(1, Math.abs(one));
}

/** What a row says its constant's number is, as source would say it. */
function inSource(row: Row): number | undefined {
	if (!row.name.endsWith("_MS")) return row.number;
	const unit = TIME_UNITS.get(row.unit);
	return unit === undefined ? undefined : row.number * unit;
}

/**
 * What is wrong with one row, set against what its file says. `from`
 * is where the row is kept, the table or a file of its own.
 */
function rowFaults(row: Row, said: SaidRead, from: string): string[] {
	const at = keyOf(row.where, row.name);
	const file = said.get(row.where);
	if (file === undefined) {
		return [
			`${from} has a row for ${at}, and the rule read no code file ${row.where}: say where the constant lives now, or take the row out with the constant`,
		];
	}
	const numbers = file.get(row.name);
	if (numbers === undefined) {
		return [
			`${from} has a row for ${at}, and ${row.where} declares no constant ${row.name}: name it as it is now, or take the row out with the constant`,
		];
	}
	const wanted = inSource(row);
	if (wanted === undefined) {
		return [
			`${from} says ${at} in "${row.unit}", and a constant named _MS is said in one of ${[...TIME_UNITS.keys()].join(", ")}`,
		];
	}
	return numbers.flatMap((number) => {
		if (number === undefined) {
			const how = SCRIPT.test(row.where)
				? "in a script, say it as NAME=digits at the left margin, alone on its line but for a comment"
				: "say it as arithmetic over numbers and constants named at a file's top, its own or one it imports by name";
			return [
				`${at} is set to something the rule can't read as a number: ${how}`,
			];
		}
		if (same(number, wanted)) return [];
		return [
			`${at} says ${number} and its row in ${from} says ${row.number} ${row.unit}: change the row's number in the change that changes the constant, and its why with it`,
		];
	});
}

/** The lines of `lines` that come before the line ahead of them, or say it again. */
function outOfOrder(lines: readonly string[]): string[] {
	return lines.filter((line, at) => at > 0 && line <= (lines[at - 1] ?? ""));
}

/**
 * The rows kept a file each, by their key, and a fault for each file
 * that is no row, is named for another constant than the one it says,
 * or says a constant the table says too.
 */
function rowsInFiles(
	files: ReadonlyMap<string, unknown>,
	tabled: ReadonlySet<string>,
): { rows: [row: Row, from: string][]; faults: string[] } {
	const rows: [Row, string][] = [];
	const faults: string[] = [];
	for (const [file, entry] of files) {
		if (!isRow(entry)) {
			faults.push(
				`${file} holds ${JSON.stringify(entry)}, which is no row: say its name, where, number, unit and why`,
			);
			continue;
		}
		const key = keyOf(entry.where, entry.name);
		const named = rowFileOf(entry.where, entry.name);
		if (file !== named) {
			faults.push(
				`${file} holds the row for ${key}, and a row's file is named for its code file and its constant: name it ${named}`,
			);
		}
		if (tabled.has(key)) {
			faults.push(
				`${key} has a row in ${TABLE} and another in ${file}: a clock has one row, so take one of the two out`,
			);
		}
		rows.push([entry, file]);
	}
	return { rows, faults };
}

/**
 * Everything wrong between the table, the waiting list and the code: a
 * fault a line, each saying what to do. `said` is what every code file's
 * constants say ({@link codeSaid}); `waiting` is the waiting list's
 * lines, a file and a name each, or a folder ending `/` and a name
 * ({@link folderKeyOf}); `files` is what each file under the rows'
 * folder holds, by its path ({@link rowFileOf}).
 */
export function clockFaults(
	table: unknown,
	waiting: readonly string[],
	said: SaidRead,
	files: ReadonlyMap<string, unknown> = new Map(),
): string[] {
	const { rows, faults } = rowsOf(table);
	const rowed = rows.map((row) => keyOf(row.where, row.name));
	for (const key of outOfOrder(rowed)) {
		faults.push(
			`${TABLE} has the row for ${key} out of order or twice: rows go by where, then name, each as LC_ALL=C sort orders it, once each`,
		);
	}
	for (const row of rows) faults.push(...rowFaults(row, said, TABLE));
	const filed = rowsInFiles(files, new Set(rowed));
	faults.push(...filed.faults);
	for (const [row, from] of filed.rows) {
		faults.push(...rowFaults(row, said, from));
		rowed.push(keyOf(row.where, row.name));
	}

	for (const line of outOfOrder(waiting)) {
		faults.push(
			`${WAITING} has the line "${line}" out of order or twice: lines go as LC_ALL=C sort orders them, once each`,
		);
	}
	const held = new Set(rowed);
	const waits = new Set(waiting);
	const clocks = new Set<string>();
	/** How many constants each folder's line stands for. */
	const byFolder = new Map<string, number>();
	for (const [where, constants] of said) {
		for (const [name, numbers] of constants) {
			if (!namedLikeAClock(name)) continue;
			const unit = UNITS.get(name);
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
			if (held.has(key) || waits.has(key)) continue;
			const folder = folderKeyOf(where, name);
			if (waits.has(folder)) {
				byFolder.set(folder, (byFolder.get(folder) ?? 0) + 1);
			} else {
				faults.push(
					`${key} is named like a clock and has no row: add the file ${rowFileOf(where, name)} saying its name, where, number, unit and why`,
				);
			}
		}
	}
	for (const line of waiting) {
		if (held.has(line)) {
			faults.push(
				`${WAITING} still lists "${line}", which has its row now: take the line off`,
			);
		} else if ((byFolder.get(line) ?? 0) > 1) {
			faults.push(
				`${WAITING} lists "${line}" by its folder, and ${byFolder.get(line)} constants of that name wait there with no line of their own: a folder's line stands for one, so list the others by their files`,
			);
		} else if (!clocks.has(line) && !byFolder.has(line)) {
			faults.push(
				`${WAITING} lists "${line}", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row`,
			);
		}
	}
	return faults;
}
