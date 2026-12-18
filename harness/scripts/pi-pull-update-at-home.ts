/**
 * Bring the branch of one of the person's own open pull requests up
 * from its base, for a session on a machine the pull's host refuses,
 * as the act a home machine declares runs it: the commit the branch
 * stood at and whether it held its base already, one JSON object, on
 * stdout.
 *
 * A machine made for the work has an address of its own, which an
 * owner that lists the addresses its repositories answer refuses, so
 * a session there asks its node for the act `pull-update` on the
 * machine that made it (lib/core/review/posting/home/update.ts). That
 * machine's configuration declares the act as the words of one
 * command, to which its node adds the one page asked:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-pull-update-at-home.ts \
 *         --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE
 *
 * A row that names repositories, each as OWNER/NAME or OWNER/* for
 * every one of an owner's, holds the act to them; one that names
 * none lets it go to any repository on a listed host.
 *
 * The sign-in never crosses, and the page is all the asker sends.
 * Whether the host is asked is judged here, from what the host says
 * of the pull: it is open, and its author is the account signed in
 * on this machine.
 *
 * It needs of the fence an act runs in: `gh` on its path with this
 * machine's sign-in to the host, and the host's API in reach; and the
 * folder `for-machines` in the review state folder, to write, where
 * every pass and refusal is a line. It writes nothing else there.
 *
 * It ends 0 with its answer; 3 where its words or the page are in no
 * shape it reads; 4 where the pull is not open or its branch moved
 * while it was asked; 5 where the pull is not the signed-in
 * account's; and 1 where the host could not be read or did not bring
 * the branch up. Each but 0 says why in one line on stderr.
 */

import { spawnExec } from "../lib/core/exec/index.ts";
import { endAs } from "../lib/core/review/posting/home/acted.ts";
import { updateAtHome } from "../lib/core/review/posting/home/update.ts";
import {
	recordedIn,
	writtenForMachinesFile,
} from "../lib/core/review/posting/posted.ts";

endAs(
	"pi-pull-update-at-home",
	await updateAtHome(
		{ exec: spawnExec(), record: recordedIn(writtenForMachinesFile()) },
		process.argv.slice(2),
	),
);
