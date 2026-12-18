/**
 * Weighs the code that hears a session's shutdown against the table
 * that says what each does when the session is frozen at a park in
 * place of quitting (`every-shutdown-says-its-freeze.test.ts`).
 */

/** The folder of the table's rows, a file each, from the package's top. */
export const SHUTDOWN_ROWS = "data/shutdowns/";

/** What a row may say its file does at a freeze. */
const AT = ["before-freeze", "harmless", "at-thaw"] as const;

/** How a file joins a freeze, as `lib/internal/session/freeze.ts` has it. */
const JOINS = /\bacrossFreeze\(/;

/**
 * A file that hears a session's shutdown names the event as a string;
 * prose that speaks of it, in a comment's backticks, hears nothing.
 */
const HEARS = /(["'])session_shutdown\1/;

/** Whether a file's text hears a session's shutdown. */
export function hearsShutdown(text: string): boolean {
	return HEARS.test(text);
}

/** The file a row for `where` is kept in. */
export function shutdownRowFile(where: string): string {
	return `${SHUTDOWN_ROWS}${where.split("/").join("+")}.json`;
}

/** A row, as far as it reads as one. */
interface Row {
	readonly where: string;
	readonly at: (typeof AT)[number];
	readonly by?: string;
	readonly why: string;
}

/** `held` as a row, or why it is none. */
function rowOf(held: unknown): Row | string {
	if (typeof held !== "object" || held === null) return "is no JSON object";
	const { where, at, by, why } = held as Record<string, unknown>;
	if (typeof where !== "string" || where === "") return "names no `where`";
	if (!AT.some((one) => one === at)) {
		return `says \`at\` is ${JSON.stringify(at)}, which is none of ${AT.join(", ")}`;
	}
	if (typeof why !== "string" || why.trim() === "") return "says no `why`";
	if (by !== undefined && (typeof by !== "string" || by === "")) {
		return "says a `by` that names no file";
	}
	return held as Row;
}

/**
 * What is wrong between `sources`, each code file's text by its path,
 * and `rows`, what each file under {@link SHUTDOWN_ROWS} holds by its
 * path; nothing where each file that hears a shutdown has its row and
 * each row holds.
 */
export function shutdownFaults(
	sources: ReadonlyMap<string, string>,
	rows: ReadonlyMap<string, unknown>,
): string[] {
	const faults: string[] = [];
	for (const [file, text] of sources) {
		if (!hearsShutdown(text) || rows.has(shutdownRowFile(file))) continue;
		faults.push(
			`${file} hears a session's shutdown and has no row: say in ${shutdownRowFile(file)} what it does when the session is frozen at a park in place of quitting (\`at\`: ${AT.join(", ")}), and \`why\``,
		);
	}
	for (const [file, held] of rows) {
		const row = rowOf(held);
		if (typeof row === "string") {
			faults.push(`${file} ${row}`);
			continue;
		}
		if (file !== shutdownRowFile(row.where)) {
			faults.push(
				`${file} is a row for ${row.where}, whose file is ${shutdownRowFile(row.where)}`,
			);
			continue;
		}
		const text = sources.get(row.where);
		if (text === undefined || !hearsShutdown(text)) {
			faults.push(
				`${file} is a row for ${row.where}, which hears no shutdown: take the row out`,
			);
			continue;
		}
		faults.push(...heldTo(file, row, sources));
	}
	return faults.sort();
}

/** What a row that reads says of its file that the code doesn't bear out. */
function heldTo(
	file: string,
	row: Row,
	sources: ReadonlyMap<string, string>,
): string[] {
	if (row.at === "harmless") {
		return row.by === undefined
			? []
			: [`${file} says harmless, and a \`by\` that does nothing`];
	}
	if (row.at === "at-thaw" && row.by === undefined) {
		return [`${file} says at-thaw and names no \`by\`, the file that does it`];
	}
	const by = row.by ?? row.where;
	const text = sources.get(by);
	if (text === undefined) return [`${file} names ${by}, which is no file`];
	// What is done at the thaw is the freeze's own to do, or joined to it.
	if (row.at === "at-thaw" || JOINS.test(text)) return [];
	return [
		`${file} says before-freeze, and ${by} joins no freeze: it calls no acrossFreeze`,
	];
}
