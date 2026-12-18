/**
 * What `pi-carry --help` says, whether its words ask for it and how
 * its words are read, before any of the person's state so its help
 * answers on any machine.
 */

import { parseArgs } from "node:util";

/**
 * What pi-carry exits with when it was asked wrongly: sysexits' usage
 * code, as core.nix's commands give, which its help says and
 * mycelium's settle reads as a pi-carry that can't settle. A settle
 * asked of one tree ends so too where the carry left no tree at the
 * path named, and mycelium tells the session its ask was refused as
 * put, with the line of why.
 */
export const ASKED_WRONGLY = 64;

/**
 * What `pi-carry begins` exits with where a record of the session lies
 * beneath pi's sessions folder and no one folder can be told for it:
 * sysexits' code for data that can't be used, which a launcher starts
 * on as it always did.
 */
export const NO_BEGINNING = 65;

/**
 * What `pi-carry lays` exits with where what a scratch lacks hasn't
 * all landed, so nothing was laid: sysexits' code for a failure that
 * passes, so a node that asks it as a part lands tells that from 1,
 * a scratch read and not laid.
 */
export const LAYS_AWAITS = 75;

/**
 * What `pi-carry brings` exits with where the folder couldn't be read:
 * sysexits' code for input that can't be opened, so that whoever asks
 * tells it from 1, a carry that would not bring the folder.
 */
export const BRINGS_UNREAD = 66;

/**
 * What `pi-carry brings` exits with where only the session's own
 * carry can say: a checkout read inside that session's fence, which
 * a session with no fence leaves behind. Not 0, so whoever asks and
 * doesn't know of it keeps the session, and not 1, so whoever knows
 * its sessions run fenced may let one go.
 */
export const BRINGS_BY_FENCE = 2;

/** What `pi-carry --help` says, each line within 72 columns. */
export const CARRY_HELP = `pi-carry carries a hypha's work from one of the person's machines
to another, as \`mycelium carry\` asks it. A carry, an arrival and a
settling print a JSON line for each thing they do, as every form does
when asked wrongly. Where, fence, begins and takes print a bare answer:
fence says off for a session that runs unfenced, and nothing when
its carry kept no fence. Where and fence say on stderr why they
couldn't. Begins prints nothing, and ends well, where a plain start
reads what there is. Its answer is taken only when it exits 0 and
prints one line that is a whole path.
Left prints a JSON line for each session: left is carrying, flight,
yes or no, and why says which no. Brings prints one line of words.
Reads and packs answer the carry that runs them, as their forms say.
Lays prints a line where it read an archive or said one home, and
none where it had nothing to do.

Usage:
  pi-carry QUEST --to MACHINE [--session ID --parked [--hypha]]
  pi-carry arrive QUEST --from MACHINE --session ID
      [--by ADDRESS --why REASON] [--say where,fence]
  pi-carry arrive QUEST --from MACHINE --session ID --parked
  pi-carry where QUEST --from MACHINE --session ID
  pi-carry fence QUEST --from MACHINE --session ID
  pi-carry settle QUEST --session ID [--tree PATH | --landed]
  pi-carry settle QUEST --retire ID [--claimed-at MOMENT]
  pi-carry lands HYPHA --session ID
  pi-carry shed HYPHA
  pi-carry begins --session ID
  pi-carry takes
  pi-carry trees-ahead HYPHA --session ID --from MACHINE [--dropped]
  pi-carry left [--session ID]
  pi-carry brings FOLDER
  pi-carry reads FOLDER [BEGAN]
  pi-carry packs FOLDER [BEGAN]
  pi-carry packs-tree GIVEN
  pi-carry lays --session ID
  pi-carry ahead HYPHA --session ID --to MACHINE
      [--whole | --landed PASS]
  pi-carry ahead HYPHA --session ID --from MACHINE [--dropped]

Forms:
  --to     carry the sessions no pi runs and the trees no session
           holds into the hypha's handover, on the machine it leaves;
           with --session and --parked, asked by a node, pack only
           the session named, where it lies parked and with no pi
           started, so that it lands parked: it exits 1, nothing
           written, where the session isn't parked or can't go
           whole; --hypha takes the rest of the hypha's work
           first, and then exits 1 too where the session went
           and some of that rest didn't
  arrive   put one session's trees in place and place its file, on
           the machine it goes to; --by and --why tell it who
           carried it and why; --say has one that came whole
           print what where and fence print as its last lines,
           one for each word asked, empty where one says nothing;
           with --parked, run by a node as a hold's own program,
           it then lands a session that left at rest parked, with
           no pi started, and exits 75 as a parking pi does; where
           a step of that is refused it starts no pi and says what
           --say asked last, for a launcher to start it, or asked
           no --say becomes the session's pi itself; a line of
           kind landed says which and the machine it left, with
           the step refused and why, or why its cache carry wasn't
           laid where no live session here would warm it.
           It exits 1, nothing started, where the session didn't
           arrive whole
  where    print the folder the arrived session starts in
  fence    print what PI_SANDBOX the arrived session starts under
  settle   let go of the trees a confirmed carry left here, or of
           the one --tree names by its whole path, as its session
           asks from where it landed; a path the carry left no
           tree at is asked wrongly. Asked of the whole carry it
           writes this machine's record of how the session left
           and says it last, a line of kind record: whole, or
           what it lacks. With --landed it touches no
           tree: it lets go of what the session's scratch still
           holds here, by what its landing said, handed on
           standard input as {"on", "arrival"}; a machine's first
           ask lists it and takes nothing. Where it ran it
           writes that record too, by the word handed, and
           says it last. With --retire, started by a node as the
           last program of a hold whose session was packed parked
           and stands where it went, it lets go of no tree: it
           retires that session's park here, its marker, cache
           carry and timed wake, and says one line of kind park,
           retired, or kept and why, exiting 0 for either and 1
           where a park stands that it could neither retire nor
           tell from the one that was packed; --claimed-at says
           when its node laid its claim on that park, so the park
           made by then is retired and one made since is kept,
           and without it the session's done file here is read
  lands    say what this machine's arrival would refuse of a
           session's trees by what stands here now, before the
           session quits where it runs: handed the trees as one
           JSON object on standard input, it prints one line
           naming each refusal and counting the trees it could
           tell nothing of, changes nothing and exits 1 where
           it names any
  shed     take an ended hypha's scratch away here, asked by a
           node that couldn't empty it; a machine's first ask
           lists it and takes nothing
  begins   print the folder a start made again begins a session a
           carry brought in, for a room's launcher to enter
  takes    print what this pi-carry's arrival takes here, the line
           a room's declaration holds for machines sessions leave
  trees-ahead  cut the trees a session's ahead file names, on
           the machine it will land on, before any carry of it
           is ordered, asked by that machine's launcher beside
           the pass that lays its scratch: each stands on no
           branch at a commit its remote holds, for its arrival
           to take up. One named no more is taken away, as all
           are where no file stands, or with --dropped, which
           reads none. Its one line counts those
           cut, standing, left to their arrival, taken and kept,
           and it exits 0 whatever came of each tree
  left     say of each session this machine holds, or of one,
           whether a carry took it from here, for whoever would
           stop the machine: carrying while its carry is staged,
           flight once its done file stands, yes once a machine
           said here that it arrived whole, and no otherwise. A
           session whose record can't be read gets no line, why
           is said on stderr, and it exits 1. Where it exits 1,
           stop a machine on no line that says no: a scratch it
           couldn't open, or a carry under way that names no
           session, may hold that session's leaving. A yes says
           it arrived whole, not that nothing needed stayed here:
           whole says that, true or false, where this machine
           wrote its record of the carry as it settled, and lacks
           names each thing that keeps it from whole. A session
           gone with no whole has no such record
  brings   say whether the carry of a session a pi runs, started
           in FOLDER, in a git checkout on no record of the work
           tool's, would bring that checkout whole: its branch,
           its commits no remote has and its changes. It exits 0
           where it would, or where the checkout holds nothing of
           its own to leave behind, 1 where it would not, one line
           saying why, and ${BRINGS_UNREAD} where the folder couldn't be read,
           why said on stderr. It writes nothing, and reads no
           worktree linked to the checkout. Of a checkout whose
           git settings a sandboxed command can write, outside
           the folders the fence keeps them in, it starts no git
           and exits ${BRINGS_BY_FENCE}: that session's carry reads it inside the
           session's fence, and brings it or is refused for it
           by that read, where a session whose commands run in
           no fence goes and leaves it behind. Any exit but 0
           means the session stays, unless whoever asks knows
           its sessions run fenced and lets ${BRINGS_BY_FENCE} go
  reads    for a session's own carry to run inside that session's
           fence, and nobody else: print as one JSON line what
           the carry would do with the checkout whose top is
           FOLDER, read with git. BEGAN is when the session
           began, in milliseconds or as unknown: a file never
           added that is older stays, counted and not named
  packs    for the same carry, run the same way: print one JSON
           line, then the bytes of the checkout's bundle and of
           its patch, each as long as the line says
  packs-tree  for a carry leaving a cloud room to run for each
           of its trees, and nobody else: make the bundle and
           the patch of the tree GIVEN names, where it says,
           and print as one JSON line what came of it
  lays     lay the archive of a scratch that landed after its
           session started here without it, write the arrival's
           record anew and, on a room, say the same home; then
           take away the archive a scratch was laid whole from,
           once each file it holds stands in the scratch, the
           record saying so first, or saying why it stays; the
           session's pi asks it as a turn begins, its machine's
           node as the last part lands, and a hand may for any
           archive that record says wasn't laid or stays; one
           asking at a time lays, and another waits for it to end
  ahead    send a session's scratch ahead of any carry, asked by
           a node: with --to, on the machine the session runs
           on, pack what changed since the last pass that
           landed on MACHINE, in parts the node sends, the line
           saying the pass and its parts, the pass that stands
           where nothing changed, or why none is due; --whole
           packs the scratch whole, and --landed packs nothing
           and keeps that PASS stands whole on MACHINE. With
           --from, on the machine it is sent to, lay the pass
           MACHINE's ahead file names in a folder of its own,
           the line saying the pass that stands and whether
           whole; a failed line says wholeNext where only a
           pass that holds the scratch whole would be laid;
           --dropped lays nothing and takes away what the
           session's passes left here, for a landing named
           ahead that is not taken

A value starting with a dash goes in one word, as --why=-h.

It exits 0 when done, 1 when it couldn't do all it was asked, a line
saying why, and ${ASKED_WRONGLY} when asked wrongly. Begins exits ${NO_BEGINNING}, a line
saying why, where a carried session's record leads to no one folder.
Lays exits ${LAYS_AWAITS} where what the scratch lacks hasn't all landed, and
1 where it was read and not laid; either way its last line says which.
`;

/**
 * Whether `words` ask for pi-carry's help, by `--help` or `-h` anywhere
 * before `--`. Its parser refuses a value starting with a dash given as
 * the next word, so no value is lost to help; one given in the same word,
 * as `--why=--help`, is that word and never asks.
 */
export function asksForHelp(words: readonly string[]): boolean {
	for (const word of words) {
		if (word === "--") return false;
		if (word === "--help" || word === "-h") return true;
	}
	return false;
}

/** Each flag a form of pi-carry takes, but `--landed`. */
const FLAGS = {
	to: { type: "string" },
	from: { type: "string" },
	session: { type: "string" },
	tree: { type: "string" },
	by: { type: "string" },
	why: { type: "string" },
	whole: { type: "boolean" },
	dropped: { type: "boolean" },
	parked: { type: "boolean" },
	hypha: { type: "boolean" },
	retire: { type: "string", multiple: true },
	"claimed-at": { type: "string" },
	say: { type: "string", multiple: true },
} as const;

/**
 * pi-carry's `words` as its forms read them, throwing where a flag is
 * none of theirs or lacks its value. A settle says `--landed` bare and
 * a pass ahead says it with its pass, which one parser can't declare
 * both ways: the form is read first, loosely, and says which this is.
 * Every other form reads it with a value, so said bare it is refused.
 */
export function carryWords(words: readonly string[]) {
	const args = [...words];
	const loosely = { args, allowPositionals: true, strict: false } as const;
	const form = parseArgs({ ...loosely, options: FLAGS }).positionals[0];
	const landed = { type: form === "settle" ? "boolean" : "string" } as const;
	const options = { ...FLAGS, landed };
	return parseArgs({ args, allowPositionals: true, options });
}
