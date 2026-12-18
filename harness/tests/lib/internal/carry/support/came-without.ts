/**
 * A session that came on without its scratch's archive, as its
 * arrival recorded it, with the archive packed and held back as a
 * slow share holds one: for the tests of what lays it once it lands
 * that don't run an arrival themselves.
 */

import { mkdirSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { recordArrival } from "../../../../../lib/internal/carry/arrival-record.ts";
import { absentSaid } from "../../../../../lib/internal/carry/crossing.ts";
import {
	readHandover,
	writeHandover,
} from "../../../../../lib/internal/carry/handover.ts";
import { packedWhole } from "../../../../../lib/internal/carry/scratch-parts-packed.ts";

/**
 * The scratch of `quest` under `workspaces`, on a machine `session`
 * came to from kestrel at `came` without its scratch's archive; `left`
 * and `held` are empty folders for the scratch it left and for the
 * archive until `lands` puts it beside its done file. The scratch it
 * left holds one file, `labs/out.txt`, of four bytes. Its archive
 * crossed gzipped where `gzipped` says so, and `archive` is then
 * the gzipped file.
 */
export async function cameWithout(at: {
	readonly workspaces: string;
	readonly left: string;
	readonly held: string;
	readonly session: string;
	readonly quest: string;
	readonly came: number;
	readonly gzipped?: boolean;
}) {
	const { workspaces, left, held, session, quest } = at;
	const plain = `${session}.scratch.tar`;
	const scratch = join(workspaces, quest);
	const from = join(scratch, "handover", "kestrel");
	mkdirSync(join(left, "labs"), { recursive: true });
	writeFileSync(join(left, "labs", "out.txt"), "ran\n");
	const leaving = { scratch: left, session: { id: session } };
	const packed = await packedWhole(
		{ ...leaving, gzipped: at.gzipped === true },
		held,
		[[], []],
	);
	const [archive] = packed?.placed ?? [];
	if (packed === undefined || archive === undefined) {
		throw new Error("the scratch wasn't packed");
	}
	mkdirSync(from, { recursive: true });
	const done = writeHandover(from, {
		session,
		quest,
		cwd: "~",
		trees: [],
		scratch: packed.said,
		// When it left, as each carry of a session writes.
		at: new Date(at.came - 60_000).toISOString(),
		sizes: { [archive]: statSync(join(held, archive)).size },
	});
	const handover = readHandover(done);
	if (handover === undefined) throw new Error("the done file doesn't read");
	recordArrival(scratch, session, {
		at: new Date(at.came).toISOString(),
		from: "kestrel",
		whole: true,
		said: [],
		scratch: {
			laid: false,
			files: 0,
			bytes: 0,
			stayed: [
				{ path: plain, why: absentSaid(handover, archive), needed: true },
			],
			stayedNeeded: 1,
		},
	});
	return {
		workspaces,
		scratch,
		/** Where the archive lies once it has landed. */
		archive: join(from, archive),
		lands: () => renameSync(join(held, archive), join(from, archive)),
	};
}
