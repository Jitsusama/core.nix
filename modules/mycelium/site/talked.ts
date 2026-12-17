// The day's talk as the node tells it when asked (its `talked` read), and
// the ties and the questions waiting as they stood at a moment of it. The
// node folds the messages it holds into spans of ten minutes: for each,
// which pairs talked, how many messages each end sent the other, how strong
// the pair stood at the span's end, and each question that waited then.
// Never what was said. A span in which no pair talked and nothing waited is
// no record, so a moment between two spans reads from the one before it.
//
// So the map's day is played back from the node's own record and no log of
// the page's: a tie at a moment is its pair's last span by then, faded to
// the moment as the node fades one, its hour the spans of the hour before.

import { type Fields, text } from "../../local-sites/kit/records.ts";
import type { Tie } from "./model.ts";
import type { Wait } from "./waits.ts";

/** How long a span is: ten minutes, as the node cuts the day. */
const SPAN_MS = 600_000;

const HOUR_MS = 3_600_000;
const DAY_MS = 24 * HOUR_MS;

/** How long a tie's strength takes to halve, as the node fades one: two hours. */
const HALF_LIFE_MS = 2 * HOUR_MS;

/** A pair in a span: its ends, what each sent the other in it, and its strength at the span's end. */
interface Said {
  readonly ends: readonly [string, string];
  readonly sent: readonly [number, number];
  readonly strength: number;
}

/** A question waiting at a span's end: who asked, who owed the answer, and since when. */
interface Stood {
  readonly from: string;
  readonly on: string;
  readonly since: string;
}

/** One span of the day's talk: when it began, the pairs that talked in it, what waited at its end. */
interface Span {
  readonly start: number;
  readonly pairs: readonly Said[];
  readonly waits: readonly Stood[];
}

/** `value` where it is a count: a whole number, none below nothing. */
const count = (value: unknown): number | undefined =>
  typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : undefined;

/** `value` where it is a name: text that says something. */
const name = (value: unknown): string | undefined =>
  typeof value === "string" && value !== "" ? value : undefined;

/** A pair as a span says one, [A, B, a, b, strength], or nothing where it says otherwise. */
function saidOf(value: unknown): Said[] {
  const [a, b, fromA, fromB, strength] = Array.isArray(value) ? (value as unknown[]) : [];
  const [one, other] = [name(a), name(b)];
  const [sentA, sentB, strong] = [count(fromA), count(fromB), count(strength)];
  const read =
    one !== undefined &&
    other !== undefined &&
    one !== other &&
    sentA !== undefined &&
    sentB !== undefined &&
    strong !== undefined;
  return read ? [{ ends: [one, other], sent: [sentA, sentB], strength: strong }] : [];
}

/** A question as a span says one, [from, waiting_on, since], or nothing where it says otherwise. */
function stoodOf(value: unknown): Stood[] {
  const [asked, owes, when] = Array.isArray(value) ? (value as unknown[]) : [];
  const [from, on, since] = [name(asked), name(owes), name(when)];
  const read = from !== undefined && on !== undefined && since !== undefined && from !== on;
  return read && !Number.isNaN(Date.parse(since)) ? [{ from, on, since }] : [];
}

/** Each entry of `value` read by `each`, where it is a list at all. */
const eachOf = <T>(value: unknown, each: (entry: unknown) => T[]): T[] =>
  Array.isArray(value) ? value.flatMap(each) : [];

/**
 * The spans `records` tell, the earliest first, one for each start: a
 * record that says no time is none, and what a span says that isn't a pair
 * or a question is passed over, since a record is untyped JSON from the node.
 */
function spansOf(records: readonly Fields[]): Span[] {
  const spans = new Map<number, Span>();
  for (const record of records) {
    const start = Date.parse(text(record, "at") ?? "");
    if (!Number.isNaN(start)) {
      spans.set(start, {
        start,
        pairs: eachOf(record["pairs"], saidOf),
        waits: eachOf(record["waits"], stoodOf),
      });
    }
  }
  return [...spans.values()].sort((one, other) => one.start - other.start);
}

/** The spans of `spans` that had begun by `at`, the earliest first: all the day knew by then. */
const by = (spans: readonly Span[], at: number): readonly Span[] =>
  spans.filter((span) => span.start < at);

/** When what `span` says was so, read at `at`: its end, or `at` where it was still open then. */
const endOf = (span: Span, at: number): number => Math.min(span.start + SPAN_MS, at);

/**
 * The ties as they stood at `at`, the strongest first: each pair that
 * talked in the day before it, heard last at the end of its last span by
 * then, as strong as that span says faded to `at`, with what each end sent
 * in the hour before `at` and in the day.
 */
function tiesAt(spans: readonly Span[], at: number): Tie[] {
  const ties = new Map<string, { tie: Said; heard: number; hour: number[]; today: number[] }>();
  for (const span of by(spans, at)) {
    const heard = endOf(span, at);
    if (at - heard >= DAY_MS) {
      continue;
    }
    for (const said of span.pairs) {
      const key = said.ends.join("~");
      const was = ties.get(key) ?? { tie: said, heard, hour: [0, 0], today: [0, 0] };
      const lately = at - span.start <= HOUR_MS;
      ties.set(key, {
        tie: said,
        heard,
        hour: was.hour.map((sent, end) => sent + (lately ? (said.sent[end] ?? 0) : 0)),
        today: was.today.map((sent, end) => sent + (said.sent[end] ?? 0)),
      });
    }
  }
  return [...ties.values()]
    .map(({ tie, heard, hour, today }) => ({
      ends: [tie.ends[0], tie.ends[1]] as [string, string],
      at: new Date(heard).toISOString(),
      hour,
      today,
      strength: Math.round(tie.strength * 0.5 ** ((at - heard) / HALF_LIFE_MS) * 1000) / 1000,
    }))
    .sort((one, other) => other.strength - one.strength || one.at.localeCompare(other.at));
}

/**
 * The questions waiting at `at`, one for each pair of who asked and who
 * owed, the oldest first: those of the span `at` ends or falls in, and none
 * where the node tells no such span, in which nothing waited.
 */
function waitsAt(spans: readonly Span[], at: number): Wait[] {
  const span = by(spans, at).findLast((each) => each.start + SPAN_MS >= at);
  const pairs = new Map<string, Wait>();
  for (const { from, on, since } of span?.waits ?? []) {
    const was = pairs.get(`${from}~${on}`);
    pairs.set(`${from}~${on}`, {
      from,
      on,
      since: was === undefined || since < was.since ? since : was.since,
      count: (was?.count ?? 0) + 1,
    });
  }
  return [...pairs.values()].sort(
    (one, other) => one.since.localeCompare(other.since) || one.from.localeCompare(other.from),
  );
}

/** The cells that said something to another in the span `at` ends or falls in. */
function spokeAt(spans: readonly Span[], at: number): Set<string> {
  const span = by(spans, at).findLast((each) => each.start + SPAN_MS >= at);
  const spoke = new Set<string>();
  for (const { ends, sent } of span?.pairs ?? []) {
    ends.forEach((end, which) => {
      if ((sent[which] ?? 0) > 0) {
        spoke.add(end);
      }
    });
  }
  return spoke;
}

/** When a cell first and last talked in the day told: the start of its first span, the end of its last. */
interface Lived {
  readonly from: number;
  readonly to: number;
}

/** When each cell of `spans` first and last talked, by its name. */
function livedOf(spans: readonly Span[]): Map<string, Lived> {
  const lived = new Map<string, Lived>();
  for (const span of spans) {
    for (const end of span.pairs.flatMap((said) => said.ends)) {
      lived.set(end, { from: lived.get(end)?.from ?? span.start, to: span.start + SPAN_MS });
    }
  }
  return lived;
}

export type { Lived, Said, Span, Stood };
export { livedOf, SPAN_MS, spansOf, spokeAt, tiesAt, waitsAt };
