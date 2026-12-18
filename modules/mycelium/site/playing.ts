// The day played back: the moment the map is drawn at and the outline
// lists, now or earlier today, and what is drawn of it. The scale of the
// day (day.ts) and two keys move the moment; the first time it leaves now the page asks the node
// once for the day's talk (talked.ts, once.ts), and after that only for the
// spans since, so neither holds anything while he looks at now. A moment
// earlier is drawn of the reading as it stood then (past.ts), on the places
// the web has now: no mark moves as the day is played, a cell that ended
// since lent a place once, by who it talked with and clear of every mark
// it is drawn with (lent.ts), for as long as the past is shown. The reading
// drawn of a moment is the one the page held as he came to it, so nothing
// moves under him there but what he moves; now is live again the moment he
// is back on it.

import { Day, type Moment, momentWords, stepped } from "./day.ts";
import type { Now } from "./model.ts";
import { readOnce } from "./once.ts";
import { type Day as Told, endedOf, pastOf, wholeDayOf } from "./past.ts";
import { type Lived, SPAN_MS, type Span, spansOf } from "./talked.ts";
import { type Web, webOf } from "./web.ts";

/** How long the day's talk as last read is taken as it stands, before the spans since are asked. */
const FRESH_MS = 60_000;

/** The most spans asked by their keys before the day is read whole again: two hours' worth. */
const MOST_KEYS = 12;

/** What the foot says while the day is read, and where the node gives none. */
const READING = "Reading the day from the node.";
const unreadWords = (why: string): string => `The day can't be played back: ${why}.`;

/** What the foot says as he comes back to now. */
const NOW_AGAIN = "Now again.";

/** A reading and the web drawn of it. */
interface Drawn {
  readonly now: Now;
  readonly web: Web | undefined;
}

/** The scale of the day, and the turn of the page's title, which says the moment. */
interface Parts {
  readonly scale: HTMLElement;
  readonly turn: HTMLElement;
}

/** Every mark the day's playing may draw, and when each cell ended since stood in it. */
interface Whole {
  readonly web: Web | undefined;
  readonly stood: ReadonlyMap<string, Lived>;
}

/** What the playing asks of the page. */
interface Page {
  /** The work each cell had landed by a moment, as the node's landings say. */
  readonly landed: Told["landed"];
  /** Draws the page again, what is drawn having changed; `note` is said at the foot. */
  readonly show: (note: string) => void;
  /** Gives the keys back to the map. */
  readonly back: () => void;
}

/** The key of the span that began at `start`, as the node names it. */
const keyOf = (start: number): string =>
  `talked:${new Date(start).toISOString().replace(".000Z", "Z")}`;

/** The day's playing. */
class Playing {
  readonly #page: Page;
  readonly #turn: HTMLElement;
  readonly #day: Day;
  readonly #root = document.documentElement;
  /** What the title's turn says of now, kept to say again. */
  readonly #turned: string;
  #at: Moment = null;
  #live: Drawn | undefined;
  /** The reading held as he left now, which every earlier moment is drawn of until he is back. */
  #held: Drawn | undefined;
  /** Every mark the playing may draw, and the spans it was made of. */
  #whole: (Whole & { readonly spans: readonly Span[] }) | undefined;
  #spans: readonly Span[] | undefined;
  /** When the day's talk was last read, and whether a read is under way. */
  #read = 0;
  #reading = false;
  /** What is drawn of the moment shown, and the moment, spans and reading it was made of. */
  #past:
    | { readonly at: number; readonly spans: readonly Span[]; readonly drawn: Drawn }
    | undefined;

  constructor(parts: Parts, page: Page) {
    this.#page = page;
    this.#turn = parts.turn;
    this.#turned = parts.turn.textContent;
    this.#day = new Day(parts.scale, (at) => this.go(at), page.back);
  }

  /** The moment shown, or none for now. */
  get at(): Moment {
    return this.#at;
  }

  /** Whether an earlier moment is shown. */
  get past(): boolean {
    return this.#at !== null;
  }

  /** Comes back to now from an earlier moment, where one is shown. */
  toNow(): void {
    if (this.past) {
      this.go(null);
    }
  }

  /** Takes the reading as it stands now, and makes the web drawn of it. */
  hear(now: Now): void {
    this.#live = { now, web: webOf(now) };
  }

  /** The reading now, and the web drawn of it, whatever moment is shown. */
  get live(): Drawn | undefined {
    return this.#live;
  }

  /** What is drawn: the reading now, or as it stood at the moment shown once the day is read. */
  get drawn(): Drawn | undefined {
    const [at, spans, live] = [this.#at, this.#spans, this.#held];
    if (at === null || spans === undefined || live === undefined) {
      return this.#live;
    }
    if (this.#past?.at !== at || this.#past.spans !== spans) {
      const now = pastOf(live.now, { spans, landed: this.#page.landed }, at);
      this.#past = { at, spans, drawn: { now, web: webOf(now) } };
    }
    return this.#past.drawn;
  }

  /**
   * Every mark the day's playing may draw, for the page to lend a place to each beside
   * the web's own, and when each that ended since stood; none while now is shown, or the
   * day isn't read yet.
   */
  get whole(): Whole | undefined {
    const [spans, live] = [this.#spans, this.#held];
    if (this.#at === null || spans === undefined || live === undefined) {
      return undefined;
    }
    if (this.#whole?.spans !== spans) {
      const web = webOf(wholeDayOf(live.now, { spans, landed: this.#page.landed }));
      this.#whole = { spans, web, stood: endedOf(live.now, spans) };
    }
    return this.#whole;
  }

  /** Shows the map as it stood at `at`, or now for none, reading the day where it must. */
  go(at: Moment): void {
    const was = this.#at;
    this.#at = at;
    if (at === null) {
      [this.#past, this.#held, this.#whole] = [undefined, undefined, undefined];
      this.#page.show(was === null ? "" : NOW_AGAIN);
      return;
    }
    this.#held ??= this.#live;
    const due = this.#spans === undefined || Date.now() - this.#read > FRESH_MS;
    if (due && !this.#reading) {
      this.#ask();
    }
    this.#page.show(this.#spans === undefined ? READING : "");
  }

  /** Goes `spans` steps of ten minutes from the moment shown, earlier where under none. */
  step(spans: number): void {
    this.go(stepped(this.#at, spans, this.#clock()));
  }

  /** The time the day is told by: the reading's own, as the page holds it. */
  #clock(): number {
    return this.#live === undefined ? Date.now() : Date.parse(this.#live.now.at);
  }

  /** Asks the node for the day's talk: whole the first time, and after that the spans since. */
  #ask(): void {
    const held = this.#spans;
    const since = Math.floor(this.#read / SPAN_MS) * SPAN_MS;
    const count = Math.floor((Date.now() - since) / SPAN_MS) + 1;
    const keys =
      held === undefined || count > MOST_KEYS
        ? undefined
        : Array.from({ length: count }, (_, at) => keyOf(since + at * SPAN_MS));
    const asked = Date.now();
    this.#reading = true;
    readOnce({ feed: "node", kind: "talked", ...(keys === undefined ? {} : { keys }) })
      .then((records) => {
        const told = spansOf(records);
        const starts = new Set(told.map((span) => span.start));
        const kept =
          keys === undefined ? [] : (held ?? []).filter((span) => !starts.has(span.start));
        this.#spans = [...kept, ...told].sort((one, other) => one.start - other.start);
        this.#read = asked;
        return "";
      })
      .catch((error: unknown) => {
        // A day never read can't be played: back to now, saying why. One read before
        // stands as it was read, a little behind.
        if (this.#spans === undefined) {
          [this.#at, this.#held] = [null, undefined];
        }
        return this.#spans === undefined
          ? unreadWords(error instanceof Error ? error.message : String(error))
          : "";
      })
      .then((note) => {
        this.#reading = false;
        this.#page.show(note);
      })
      .catch(() => undefined);
  }

  /**
   * Says the moment shown: on the scale, hidden where `hidden`, as over a cell open and over
   * the outline, whose edge holds its rows' marks; and in the title and on the root, which
   * say it there too.
   */
  say(hidden: boolean): void {
    const shown = this.#at !== null && this.#spans !== undefined;
    this.#day.say(hidden ? undefined : { at: this.#at, now: this.#clock() });
    this.#turn.textContent = shown ? `at ${momentWords(this.#at)}` : this.#turned;
    if (shown && this.#at !== null) {
      this.#root.dataset["past"] = new Date(this.#at).toISOString();
    } else {
      this.#root.removeAttribute("data-past");
    }
  }
}

export type { Drawn };
export { Playing };
