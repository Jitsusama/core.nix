/**
 * A released command's output as the agent is given it, where the
 * command ran on this machine: the value, and the forms a command most
 * often prints it in (base64, URL escaping and JSON escaping), each
 * replaced, as the passwords daemon on the person's own machine
 * replaces them (core's secret-asks `mask.rs`), and the whole cut at a
 * cap.
 *
 * A command that means to show the value can always show it some other
 * way, so this keeps it out of a session by accident, not by force:
 * the person's yes to the command in its tree is what the value is
 * trusted to.
 */

/** What stands in for the value wherever it was printed, as the daemon's does. */
export const MASK = "[released value]";

/**
 * The most output an answer carries: what one line from the person's
 * own machine could, when the command ran there.
 */
export const MOST_OUTPUT_BYTES = 64 * 1024;

/** The value with every byte but URL's unreserved ones escaped. */
function urlEscaped(value: string): string {
	return Array.from(Buffer.from(value, "utf8"), (byte) => {
		const each = String.fromCharCode(byte);
		return /[A-Za-z0-9\-_.~]/.test(each)
			? each
			: `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
	}).join("");
}

/** The forms of `value` that are masked, the longest first, none empty. */
function formsOf(value: string): string[] {
	const base64 = Buffer.from(value, "utf8").toString("base64");
	const forms = new Set([
		value,
		base64,
		// Printed inside a longer text, base64 may lose its padding.
		base64.replace(/[=]+$/, ""),
		urlEscaped(value),
		JSON.stringify(value).slice(1, -1),
	]);
	forms.delete("");
	return [...forms].sort((one, other) => other.length - one.length);
}

/**
 * `output` with `value` masked in each of its forms, cut to
 * {@link MOST_OUTPUT_BYTES} on a whole character, and whether it was
 * cut. Masked before it is cut, so no half of the value is left at the
 * cut. Where `short` says the output was already cut short as it was
 * read, the longest form's length is taken off the end first, since a
 * form cut in half there would not have been masked.
 */
export function masked(
	output: string,
	value: string,
	short = false,
): { readonly said: string; readonly cut: boolean } {
	const forms = formsOf(value);
	let said = output;
	for (const form of forms) said = said.replaceAll(form, MASK);
	if (short) {
		const longest = forms[0]?.length ?? 0;
		said = said.slice(0, Math.max(0, said.length - longest));
	}
	const bytes = Buffer.from(said, "utf8");
	if (bytes.length <= MOST_OUTPUT_BYTES) return { said, cut: short };
	let end = MOST_OUTPUT_BYTES;
	// A byte that continues a character isn't where one is cut.
	while (end > 0 && ((bytes[end] ?? 0) & 0xc0) === 0x80) end -= 1;
	return { said: bytes.subarray(0, end).toString("utf8"), cut: true };
}
