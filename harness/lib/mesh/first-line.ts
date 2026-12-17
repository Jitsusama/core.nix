/**
 * The first whole line of a socket's text, which comes a piece at a
 * time: what reads a node's one-line answer.
 *
 * Each piece is searched for the line's end alone, and the pieces are
 * joined once, so a line costs its length. Joined to what was held and
 * searched whole at every piece, it cost the square of its length.
 * Every session's look asks the node for its sessions each minute, at
 * home twice, and that answer was 1.42 MB for 203 sessions, in pieces
 * of about 2 kB: an idle pi there spent 1.1 s of processor on the
 * second they arrived in, most minutes, the copies driving a collection
 * of its whole heap. Read so here, one such answer took 515 ms, where
 * 8 ms reads and parses it (HUEZT2, 16 December 2026).
 */

/**
 * What takes a socket's text a piece at a time and tells `heard` its
 * first whole line, once: whatever follows that line is never read.
 */
export function firstLine(
	heard: (line: string) => void,
): (chunk: string) => void {
	const pieces: string[] = [];
	let ended = false;
	return (chunk) => {
		if (ended) return;
		const end = chunk.indexOf("\n");
		if (end < 0) {
			pieces.push(chunk);
			return;
		}
		ended = true;
		pieces.push(chunk.slice(0, end));
		heard(pieces.join(""));
	};
}
