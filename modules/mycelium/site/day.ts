// The scale of the day, at the map's left edge: how he sees that the map
// can be drawn as it stood earlier today, and how he goes there. A hair for
// each hour since midnight, the first at its foot, so it grows through the
// day as the web does and now is its head; the moment shown is marked, at
// rest on now. A drag down it goes back through the day, ten minutes a
// step, and the map is drawn as it stood then; its head is now again. To a
// screen reader it is one slider, "The day, 14:10", which Tab reaches and
// the arrows move, Home and End going to midnight and to now. It draws no
// box and no button: ticks as thin as a hair, in the quiet ink, as the
// scale of the view's steps at the other edge does (scale.ts). What is
// drawn of a moment is past.ts's; this writes the moment and hears it.

import { SPAN_MS } from "./talked.ts";
import { clock } from "./when.ts";

const HOUR_MS = 3_600_000;

/** How far apart two hours' ticks stand, in px: a day is as tall as the view's scale. */
const PITCH = 8;

/** How many spans a longer step goes: an hour. */
const HOUR_SPANS = HOUR_MS / SPAN_MS;

/** A moment shown: a time earlier today, in milliseconds since the epoch, or none for now. */
type Moment = number | null;

/** When the day of `now` began, by the reader's clock. */
const dayStartOf = (now: number): number => new Date(now).setHours(0, 0, 0, 0);

/** The last moment a step lands on before `now`: the end of the last whole span. */
const lastStopOf = (now: number): number => {
  const stop = Math.floor(now / SPAN_MS) * SPAN_MS;
  return stop === now ? stop - SPAN_MS : stop;
};

/** `at` held to the day of `now`: its midnight at the earliest, and now past its last stop. */
function held(at: number, now: number): Moment {
  return at > lastStopOf(now) ? null : Math.max(dayStartOf(now), at);
}

/**
 * The moment `spans` steps of ten minutes from `at`, earlier where under
 * none, as `now` stands: on the ten minutes, no earlier than the day's
 * midnight, and now itself once past the last of them.
 */
function stepped(at: Moment, spans: number, now: number): Moment {
  const from = at ?? (spans < 0 ? lastStopOf(now) + SPAN_MS : now);
  return at === null && spans > 0 ? null : held(from + spans * SPAN_MS, now);
}

/** How far up the scale `at` stands, in px from its foot, which is the day's midnight. */
function heightOf(at: Moment, now: number): number {
  return (((at ?? now) - dayStartOf(now)) / HOUR_MS) * PITCH;
}

/** The moment `height` px up the scale names, on the ten minutes. */
function momentAt(height: number, now: number): Moment {
  const at = dayStartOf(now) + (Math.max(0, height) / PITCH) * HOUR_MS;
  return held(Math.round(at / SPAN_MS) * SPAN_MS, now);
}

/** What the scale says of `at`: its time by the reader's clock, or that it is now. */
function momentWords(at: Moment): string {
  return at === null ? "now" : clock(new Date(at).toISOString(), false);
}

/** How many spans each key goes on the scale, as every slider's do. */
const KEYS: Readonly<Record<string, number>> = {
  ArrowUp: 1,
  ArrowRight: 1,
  ArrowDown: -1,
  ArrowLeft: -1,
  PageUp: HOUR_SPANS,
  PageDown: -HOUR_SPANS,
};

/** The scale of the day as written into the page. */
class Day {
  readonly #scale: HTMLElement;
  readonly #go: (at: Moment) => void;
  readonly #thumb: HTMLElement;
  readonly #when: HTMLElement;
  #at: Moment = null;
  #now = Date.now();
  /** The pointer that drags it, while one is held down on it. */
  #dragging: number | undefined;

  /**
   * Writes the scale into `scale`; `go` shows the map as it stood at a moment, or now. A
   * press or a drag on it, once let go, gives the keys `back` to the map: only Tab leaves
   * them on the scale.
   */
  constructor(scale: HTMLElement, go: (at: Moment) => void, back: () => void) {
    this.#scale = scale;
    this.#go = go;
    scale.innerHTML = '<span class="at"><span class="when"></span></span>';
    this.#thumb = scale.querySelector<HTMLElement>(".at") ?? scale;
    this.#when = scale.querySelector<HTMLElement>(".when") ?? scale;
    scale.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) {
        return;
      }
      this.#dragging = event.pointerId;
      scale.setPointerCapture(event.pointerId);
      this.#point(event);
    });
    scale.addEventListener("pointermove", (event) => {
      if (event.pointerId === this.#dragging) {
        this.#point(event);
      }
    });
    for (const ends of ["pointerup", "pointercancel"] as const) {
      scale.addEventListener(ends, (event) => {
        if (event.pointerId === this.#dragging) {
          this.#dragging = undefined;
          back();
        }
      });
    }
    scale.addEventListener("keydown", (event) => this.#key(event));
  }

  /** Goes to the moment the pointer is at, by how far up the scale it is. */
  #point(event: PointerEvent): void {
    event.preventDefault();
    const foot = this.#scale.getBoundingClientRect().bottom;
    const at = momentAt(foot - event.clientY, this.#now);
    if (at !== this.#at) {
      this.#go(at);
    }
  }

  /**
   * The keys every slider answers: an arrow goes ten minutes, a page an hour, Home to the
   * day's midnight and End to now. They are the scale's own while it has the keys.
   */
  #key(event: KeyboardEvent): void {
    const spans = Object.hasOwn(KEYS, event.key) ? KEYS[event.key] : undefined;
    const ends = event.key === "Home" || event.key === "End";
    if ((spans === undefined && !ends) || event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (spans === undefined) {
      this.#go(event.key === "Home" ? dayStartOf(this.#now) : null);
    } else {
      this.#go(stepped(this.#at, spans, this.#now));
    }
  }

  /**
   * Says the moment `at` on the scale as `now` stands, or hides it for none: a cell open,
   * or the outline. The hours' hairs are the sheet's, painted as far up as the day has run.
   */
  say(shown: { readonly at: Moment; readonly now: number } | undefined): void {
    this.#scale.hidden = shown === undefined;
    if (shown === undefined) {
      return;
    }
    [this.#at, this.#now] = [shown.at, shown.now];
    const words = momentWords(shown.at);
    this.#scale.style.setProperty("--tall", `${heightOf(null, shown.now).toFixed(1)}px`);
    this.#thumb.style.setProperty("--up", `${heightOf(shown.at, shown.now).toFixed(1)}px`);
    this.#when.textContent = words;
    this.#scale.classList.toggle("past", shown.at !== null);
    this.#scale.setAttribute("aria-valuemax", String(Math.round(heightOf(null, shown.now))));
    this.#scale.setAttribute("aria-valuenow", String(Math.round(heightOf(shown.at, shown.now))));
    this.#scale.setAttribute("aria-valuetext", words);
  }
}

export type { Moment };
export { Day, dayStartOf, heightOf, momentAt, momentWords, PITCH, stepped };
