/**
 * pi-ask's one tool: the launcher's own catalogue of places and actions,
 * reached as the launcher's tests reach it, through `qs ipc call launcher`
 * ($ASK_LAUNCHER is that qs). Listing reads what is there, each entry with
 * the place it sits in, its words, what its row says now and its id (opaque:
 * its steps are joined by "›", and it may hold colons and spaces, so it is
 * said last and whole in quotes); running one does it at once
 * when it is harmless, and when it is disruptive the launcher only shows it
 * as a row ready for Return, so nothing disruptive happens from an answer.
 * Either way it lands in the launcher's own history.
 */
import { execFile } from "node:child_process";
import { Type } from "@earendil-works/pi-ai";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/** How long the launcher has to answer before the tool gives up on it. */
const ANSWER_MS = 5000;

/** One place or action as the launcher lists it. */
interface Entry {
  id: string;
  kind: string;
  in?: string;
  words: string;
  says?: string;
  disruptive?: boolean;
  args?: { name: string; words?: string }[];
}

/** What the launcher says after being asked to run something. */
interface Ran {
  done?: boolean;
  offered?: boolean;
  said?: string;
  error?: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isEntry(value: unknown): value is Entry {
  return isRecord(value) && typeof value.id === "string" && typeof value.words === "string";
}

/** Asks the launcher, answering what it printed or why it couldn't. */
function askLauncher(args: string[], signal?: AbortSignal): Promise<string> {
  const qs = process.env.ASK_LAUNCHER || "qs";
  return new Promise((resolve, reject) => {
    execFile(
      qs,
      ["ipc", "call", "launcher", ...args],
      { timeout: ANSWER_MS, signal },
      (error, stdout, stderr) => {
        if (error) {
          const why = String(stderr).trim() || error.message;
          reject(new Error(`The launcher didn't answer: ${why}`));
        } else {
          resolve(String(stdout).trim());
        }
      },
    );
  });
}

/**
 * What the launcher answered. Quickshell's qs prints a failed call's
 * error on stdout, in colour, and still exits 0, so anything that isn't
 * JSON is the launcher not answering.
 */
function answerOf(printed: string): unknown {
  try {
    return JSON.parse(printed);
  } catch (error) {
    const plain = printed
      // biome-ignore lint/suspicious/noControlCharactersInRegex: qs colours its error with ANSI escapes, which open with ESC.
      .replace(/\x1b\[[0-9;]*m/gu, "")
      .replace(/\s+/gu, " ")
      .trim();
    throw new Error(`The launcher didn't answer: ${plain || "it printed nothing"}`, {
      cause: error,
    });
  }
}

/**
 * Words as a listing line carries them: on one line, with no double quote. A
 * window's title is a page's to choose, and one holding a newline or a quoted
 * id of its own would otherwise read as an entry the launcher doesn't have.
 */
function onOneLine(words: string): string {
  return words.replace(/\s+/gu, " ").replace(/"/gu, "'").trim();
}

/**
 * The id a listing's quotes held, where it was copied with them or with the
 * escapes they put on a quote or a backslash; nothing where it reads the same.
 */
function asListed(id: string): string | undefined {
  const quoted = id.length > 1 && id.startsWith('"') && id.endsWith('"') ? id : `"${id}"`;
  try {
    const held: unknown = JSON.parse(quoted);
    return typeof held === "string" && held !== id ? held : undefined;
  } catch {
    return undefined;
  }
}

/** Whether the launcher refused a run outright, having done nothing. */
function refused(printed: string): boolean {
  const parsed = answerOf(printed);
  return isRecord(parsed) && typeof parsed.error === "string";
}

/**
 * One line for each entry, closing on its id in quotes, as the model needs it
 * to run one. An id opening the line before a colon couldn't be told from the
 * words after it ("…›session:Log Out: Machine › Power › Log Out"), and a
 * small model ran ids that aren't there. A disruptive entry's mark says
 * nothing is offered until it is run: said as "offered for Return", a listing
 * alone had an answer tell him to press Return on a row never shown. The id's
 * are the only double quotes on a line, and an entry is one line, whatever a
 * window's title holds (onOneLine).
 */
export function listing(printed: string, match?: string): string {
  const parsed = answerOf(printed);
  const entries = Array.isArray(parsed) ? parsed.filter(isEntry) : [];
  const needle = match?.toLowerCase();
  const shown = needle
    ? entries.filter((entry) =>
        [entry.words, entry.in ?? "", entry.id].some((text) => text.toLowerCase().includes(needle)),
      )
    : entries;
  if (shown.length === 0) {
    return match ? `Nothing in the launcher matches "${match}".` : "The launcher lists nothing.";
  }
  return shown
    .map((entry) => {
      const where = entry.in ? `${onOneLine(entry.in)} › ` : "";
      const now = entry.says ? ` (now ${onOneLine(entry.says)})` : "";
      const takes = entry.args?.length
        ? ` (takes ${entry.args.map((arg) => onOneLine(arg.words ?? arg.name)).join(", ")})`
        : "";
      const care = entry.disruptive
        ? " [disruptive: run it to offer it as a row for Return; nothing is offered until you do]"
        : "";
      return `${where}${onOneLine(entry.words)}${now}${takes}${care}; its id is ${JSON.stringify(entry.id)}`;
    })
    .join("\n");
}

/** What running an entry did, said so the answer can pass it on plainly. */
export function outcome(printed: string): string {
  const parsed = answerOf(printed);
  const ran: Ran = isRecord(parsed) ? parsed : {};
  if (typeof ran.error === "string") {
    return `Not done: ${ran.error}`;
  }
  if (ran.done) {
    return `Done${ran.said ? `: ${ran.said}` : "."}`;
  }
  if (ran.offered) {
    // The launcher's own words for the row end it: of an act taking words they say
    // Return asks for them and that words given were not kept, so nothing here says
    // what Return does.
    const row = ran.said ? `: ${ran.said}` : "";
    return `Not done yet: it's disruptive, so the launcher shows it as a row for Return${row}.`;
  }
  // One the launcher ran and was refused, or one that didn't get where it
  // went, as a yes to a secret ask it withholds without Joel's key press.
  if (ran.done === false) {
    return `Not done${ran.said ? `: ${ran.said}` : "."}`;
  }
  return `The launcher answered something unexpected: ${printed}`;
}

/** What the tool says to a call: a listing, or what running an entry did. */
async function answer(
  params: { action: "list" | "run"; match?: string; id?: string; arg?: string },
  signal: AbortSignal | undefined,
): Promise<string> {
  if (params.action === "list") {
    return listing(await askLauncher(["list"], signal), params.match);
  }
  if (!params.id) {
    return "Name the id to run, as list gives it between quotes.";
  }
  const call = (id: string) => (params.arg ? ["runWith", id, params.arg] : ["run", id]);
  const printed = await askLauncher(call(params.id), signal);
  // An id the launcher doesn't have may be one copied with its quotes or its
  // escapes on: a refusal did nothing, so the id those held is tried once.
  const held = asListed(params.id);
  if (held === undefined || !refused(printed)) {
    return outcome(printed);
  }
  const again = await askLauncher(call(held), signal);
  return outcome(refused(again) ? printed : again);
}

/** Registers the launcher tool. */
export default function (pi: ExtensionAPI) {
  pi.registerTool({
    name: "launcher",
    label: "Launcher",
    description:
      "The desktop launcher's places and actions: open a place or a program, change a setting such as brightness or volume, or do something to the machine. list reads them, filtered by match; run does one by its id. A disruptive one is only offered as a row for Return, so say it's ready to confirm, never that it happened.",
    promptGuidelines: [
      "When asked to open, show, change or do something on the machine, call the launcher tool before writing any words, then say in a few words what it did.",
      "A disruptive action, such as a reboot, sleep, logging out or ending a call, is only offered as a row for Return: say it's ready to confirm, never that it happened, and pass on what the answer says of its words.",
      "List with a match of a word or two from the request rather than listing everything.",
    ],
    parameters: Type.Object({
      action: Type.Union([Type.Literal("list"), Type.Literal("run")], {
        description: "list: read what the launcher offers. run: do one by its id.",
      }),
      match: Type.Optional(
        Type.String({ description: "For list: only entries whose words, place or id hold this." }),
      ),
      id: Type.Optional(
        Type.String({
          description: "For run: the entry's id, whole, as list gives it between quotes.",
        }),
      ),
      arg: Type.Optional(
        Type.String({ description: "For run: the words or number an entry that takes one needs." }),
      ),
    }),
    async execute(_toolCallId, params, signal) {
      const text = await answer(params, signal);
      return { content: [{ type: "text", text }], details: {} };
    },
  });
}
