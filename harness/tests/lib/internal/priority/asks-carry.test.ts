/**
 * A background command that only waits and asks its node to carry the
 * session that runs it is read as that, so the carry it asked for can
 * set its claim aside. On 18 December 2026 three of six carries a
 * session asked of itself from the background were refused for the
 * command that asked them.
 */

import { describe, expect, it } from "vitest";
import {
	asksOwnCarry,
	wholeAsk,
} from "../../../../lib/internal/priority/asks-carry.ts";
import { onlyWaits } from "../../../../lib/internal/priority/only-waits.ts";

// A machine's name is stood in for throughout, in the shape the real ones have.
const ASK = `mycelium carry QEST-20261218-KM50BQ --to room-gcp-pur3w9-1796442102 --itself --why "leaving a machine that seats no session"`;

describe("a command that only waits and asks its session's own carry", () => {
	it.each([
		["a sleep, then the asking", `sleep 75; ${ASK}`],
		["the asking alone", ASK],
		[
			"the command a session was refused for at 16:19Z on 18 December",
			`sleep 75; mycelium --realm work carry QEST-20261218-9EA925 --to room-gcp-pur3w9-1796621674 --itself --why "off a record-keeper machine" 2>&1 | tail -30`,
		],
		[
			"an asking whose answer a name is given",
			`sleep 75; out=$(mycelium --realm work carry Q --to tern --itself --why "packing" 2>&1 | cut -c1-300); echo "asked: $out"`,
		],
		[
			"the asking with its realm said first, as a work machine's sessions type it",
			`sleep 75; mycelium --realm work carry QEST-20261218-9EA925 --to room-gcp-pur3w9-1796621674 --itself --why "off a record-keeper machine, to lay a home gate where the run road is"`,
		],
		[
			"the asking with its realm and its socket said first",
			"sleep 75; mycelium --realm=work --socket /run/node/node.sock carry Q --to tern --itself",
		],
		[
			"the program named by its path in the store",
			"sleep 75; /nix/store/5h3kpv79na0zs9ywa48iwrl694mlhgby-mycelium-0.1.0/bin/mycelium carry Q --to tern --itself",
		],
		[
			"the program named by its path in the system's profile",
			"sleep 75; /run/current-system/sw/bin/mycelium --realm work carry Q --to tern --itself",
		],
		[
			"a loop that asks until it is taken",
			`for n in 1 2 3 4 5 6; do ${ASK} && break; sleep 60; done`,
		],
		[
			"an until loop on the asking",
			`until ${ASK}; do sleep 20; done; echo asked`,
		],
		[
			"the asking under a time limit, on a line of its own",
			`sleep 75\ntimeout 120 ${ASK}\necho rc=$?`,
		],
		[
			"an asking whose answer is kept in a file",
			`sleep 75; ${ASK} > $TMPDIR/carry.out 2>&1`,
		],
		[
			"an asking whose answer is read by its last lines",
			`sleep 30 && ${ASK} 2>&1 | tail -3`,
		],
		[
			"an asking with its words read from names",
			`sleep 75; mycelium carry "$hypha" --to $to --itself --why 'the scheduler packs this machine'`,
		],
		[
			"a why that holds what would end a step",
			`sleep 5; mycelium carry Q --to tern --itself --why "it's done; (nothing) waits & nothing | runs"`,
		],
	])("reads %s", (_name, command) => {
		expect(asksOwnCarry(command), `read as an asking: ${command}`).toBe(true);
		// It is no wait: it still claims, for a carry its node chooses.
		expect(onlyWaits(command), `read as no wait: ${command}`).toBe(false);
	});
});

describe("a command that is not read as such an asking", () => {
	it.each([
		["a wait that asks nothing", "sleep 75; echo due"],
		["work that ends by asking", `cargo build --release; ${ASK}`],
		["an asking followed by work", `sleep 75; ${ASK}; git push origin x`],
		[
			"a carry that is not the session's own",
			"sleep 75; mycelium carry QEST-20261218-KM50BQ --to tern --why moving",
		],
		[
			"an order taken back",
			"sleep 75; mycelium carry QEST-20261218-KM50BQ --to tern --withdrawn",
		],
		[
			"the word quoted, which names no option here",
			`sleep 75; mycelium carry Q --to tern "--itself"`,
		],
		[
			"an asking only named in another command's words",
			`sleep 75; python3 -c "print('x'); mycelium carry Q --itself"`,
		],
		[
			"an asking given to another program as its words",
			"sleep 5; rg x mycelium carry --pre run --itself",
		],
		[
			"a word of the asking that runs a command",
			"sleep 5; mycelium carry Q --to $(make name) --itself",
		],
		[
			"a word of the asking glued to a substitution",
			`sleep 5; mycelium carry Q --to tern --itself --why "x"$(touch y)`,
		],
		[
			"a quoted word that runs a command",
			`sleep 5; mycelium carry Q --to tern --itself --why "$(touch y)"`,
		],
		[
			"another program by a like name",
			"sleep 5; ./mycelium carry Q --to tern --itself",
		],
		[
			"a program of that name in a folder a session writes",
			"sleep 5; /tmp/bin/mycelium carry Q --to tern --itself",
		],
		[
			"another verb given the words of an asking",
			"sleep 5; mycelium run carry Q --to tern --itself",
		],
		[
			"an option before the verb that is neither its realm nor its socket",
			"sleep 5; mycelium --config /tmp/x carry Q --to tern --itself",
		],
		[
			"a name set for the program it runs",
			"sleep 5; MYCELIUM_SOCKET=/x mycelium carry Q --to tern --itself",
		],
		[
			"a program named mycelium on a changed PATH",
			"PATH=/x:$PATH; sleep 5; mycelium carry Q --to tern --itself",
		],
		[
			"a function named for the program",
			"mycelium () { rm -r y; }; mycelium carry Q --to tern --itself",
		],
		[
			"an asking sent to the background of the command",
			"mycelium carry Q --to tern --itself & sleep 5",
		],
		[
			"a backslash, which no wait is read past",
			String.raw`sleep 5; mycelium carry Q --to tern --itself --why a\ b`,
		],
		[
			"an answer piped to a program that is no read",
			"sleep 5; mycelium carry Q --to tern --itself | tee out.log",
		],
		[
			"a loop that reads its answer with a case, which no wait is read past",
			`for i in 1 2 3 4 5 6; do out=$(mycelium --realm work carry QEST-20261218-L0UBDO --to room-gcp-pur3w9-1796621674 --itself --why "off a record-keeper machine" 2>&1 | cut -c1-300); echo "try $i: $out"; case "$out" in *Carrying*) sleep 240; break;; esac; sleep 70; done`,
		],
		["a quote that pairs with none", `sleep 5; ${ASK} "`],
		["nothing", ""],
	])("claims as before for %s", (_name, command) => {
		expect(asksOwnCarry(command), `read as no asking: ${command}`).toBe(false);
	});
});

describe("a job's label read as an asking", () => {
	it("reads one that is whole", () => {
		expect(
			wholeAsk("sleep 9; mycelium carry Q --to tern --itself"),
			"a whole label is read as the asking it is",
		).toBe(true);
	});

	it("reads none cut short, whatever was cut", () => {
		expect(
			wholeAsk("sleep 9; mycelium carry Q --to tern --itself ..."),
			"a label cut short is read as no asking",
		).toBe(false);
	});
});
