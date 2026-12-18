/**
 * Fetch one commit of a repository for a session on a machine the
 * repository's host refuses, as the act a home machine declares runs
 * it, and hand it over as a bundle: its file's name, bytes and sum,
 * one JSON object, on the last line of stdout.
 *
 * A machine made for the work has an address of its own, which an
 * owner that lists the addresses its repositories answer refuses, so
 * a snapshot there asks its node for the act `commit-carry` on the
 * machine that made it (lib/core/work/snapshot-home.ts). That
 * machine's configuration declares the act as the words of one
 * command, to which its node adds the one page asked, the commit's,
 * and says the act hands a file (`"hands": true`):
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-commit-carry-at-home.ts \
 *         --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE
 *
 * The sign-in never crosses. The program asks no node and knows
 * nothing of who asked. It fetches the commit at depth one into a
 * folder of its own, leaves `<commit>.bundle` in the folder its node
 * names in MYCELIUM_ACT_HANDS, and the node sends that file to the
 * machine the ask came from. A row that names repositories, each as
 * OWNER/NAME or OWNER/* for every one of an owner's, holds it to
 * them; one that names none lets it fetch from any repository on a
 * listed host that this machine's sign-in reads
 * (lib/core/work/snapshot-at-home.ts).
 *
 * It needs of the fence an act runs in: `git` and `gh` on its path
 * with this machine's sign-in to the host, and the host's git address
 * in reach; a temporary folder, which is removed; the run's folder,
 * to write; and the folder `for-machines` in the review state
 * folder, to write, where every pass and refusal is a line. It
 * writes nothing else there.
 *
 * It ends 0 with its answer; 3 where its words or the page are in no
 * shape it reads, the row lists neither the host nor the repository,
 * no folder was given or the bundle is past its bound; and 1 where
 * the host gave no such commit. Each but 0 says why in one line on
 * stderr.
 */

import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnExec } from "../lib/core/exec/index.ts";
import { type ActEnded, endAs } from "../lib/core/review/posting/home/acted.ts";
import {
	recordedIn,
	writtenForMachinesFile,
} from "../lib/core/review/posting/posted.ts";
import {
	carryAtHome,
	HANDS_VARIABLE,
} from "../lib/core/work/snapshot-at-home.ts";
import { tidyTree } from "../lib/internal/files/remove-tree.ts";

const folder = await mkdtemp(join(tmpdir(), "pi-commit-carry-at-home-"));
let ended: ActEnded;
try {
	ended = await carryAtHome(
		{
			exec: spawnExec(),
			record: recordedIn(writtenForMachinesFile()),
			folder,
			hands: process.env[HANDS_VARIABLE],
		},
		process.argv.slice(2),
	);
} finally {
	// A store left behind is the temporary folder's to lose: how the
	// fetch ended is said either way.
	tidyTree(folder);
}
endAs("pi-commit-carry-at-home", ended);
