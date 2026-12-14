// The scale of the view's steps, at the map's right edge: how he sees that
// the map goes closer, how far in he is, and the way back. A tick for each
// view a step by key comes to, from the whole web at its foot to the
// closest at its head, the one he is at marked; a plus over them and a
// minus under, as the keys say them. A press on a tick goes to that view,
// and on an end a step that way, and leaves the keys with the map, where
// the arrows walk its marks. To a screen reader it is one slider, "The
// view, step 2 of 6", which Tab reaches after the map and the arrows move,
// Home and End going to its ends. It draws no box and no button: ticks as
// thin as a hair, in the quiet ink. What a step is, is zoom.ts's; this
// writes it and hears it.

import { CLOSEST, STEP } from "./zoom.ts";

/** The views a step by key comes to from the whole web, the closest last. */
const STOPS: readonly number[] = (() => {
  const stops = [1];
  for (let z = STEP; z < CLOSEST; z *= STEP) {
    stops.push(z);
  }
  return [...stops, CLOSEST];
})();

/** Which of the stops a view `z` times in is at, from 1 at the whole web: the nearest, as steps go. */
function stepOf(z: number): number {
  const far = (stop: number): number => Math.abs(Math.log(stop / z));
  const nearest = STOPS.reduce((best, stop) => (far(stop) < far(best) ? stop : best));
  return STOPS.indexOf(nearest) + 1;
}

/** How near a view counts as a stop it is at: a rounding's worth. */
const AT_STOP = 1e-6;

/**
 * How many times closer a step from the view `z` goes, `closer` or back
 * out: from a stop to the next that way, so the steps out retrace the
 * steps in and each is a tick of the scale; and from where a wheel left
 * the view to the stop that way nearest a step's one and a half times.
 * From the whole web that is one and a half times at each step but the
 * last, which the closest view cuts short. Once, where no stop lies that
 * way.
 */
function stepBy(z: number, closer: boolean): number {
  const at = STOPS.findIndex((stop) => Math.abs(stop / z - 1) < AT_STOP);
  const beyond = STOPS.filter((stop) =>
    closer ? stop > z * (1 + AT_STOP) : stop < z * (1 - AT_STOP),
  );
  const [first] = beyond;
  if (first === undefined) {
    return 1;
  }
  const to = z * (closer ? STEP : 1 / STEP);
  const far = (stop: number): number => Math.abs(Math.log(stop / to));
  const nearest = beyond.reduce((best, stop) => (far(stop) < far(best) ? stop : best), first);
  const next = at < 0 ? nearest : STOPS[at + (closer ? 1 : -1)];
  return (next ?? z) / z;
}

/** What the scale says of the step `step` to a screen reader, after its name. */
function stepWords(step: number): string {
  return `step ${step} of ${STOPS.length}`;
}

/** How many times closer each key goes on the scale, as every slider's do: Home and End to its ends. */
const KEYS: Readonly<Record<string, (z: number) => number>> = {
  ArrowUp: (z) => stepBy(z, true),
  ArrowRight: (z) => stepBy(z, true),
  ArrowDown: (z) => stepBy(z, false),
  ArrowLeft: (z) => stepBy(z, false),
  Home: (z) => 1 / z,
  End: (z) => CLOSEST / z,
};

/** The scale as written into the page. */
class Scale {
  readonly #scale: HTMLElement;
  readonly #go: (by: number) => void;
  /** How many times in the view is, as last said. */
  #z = 1;

  /**
   * Writes the scale into `scale`; `go` goes `by` times closer about the keys' mark, under
   * 1 back out, as plus and minus do, and says at the foot where it can't. A press on it,
   * wherever it lands, gives the keys `back` to the map: only Tab leaves them on the scale.
   */
  constructor(scale: HTMLElement, go: (by: number) => void, back: () => void) {
    this.#scale = scale;
    this.#go = go;
    const ticks = STOPS.map((_, at) => `<i data-step="${STOPS.length - at}"></i>`).join("");
    scale.innerHTML = `<span data-by="closer">+</span>${ticks}<span data-by="wider">-</span>`;
    scale.addEventListener("click", (event) => {
      this.#press(event);
      back();
    });
    scale.addEventListener("keydown", (event) => this.#key(event));
  }

  /** A press on a tick goes to its view, and on an end a step that way, as its key does. */
  #press(event: MouseEvent): void {
    const { step, by } = event.target instanceof HTMLElement ? event.target.dataset : {};
    const to = STOPS[Number(step) - 1];
    if (by !== undefined) {
      this.#go(stepBy(this.#z, by === "closer"));
    } else if (to !== undefined && to !== this.#z) {
      this.#go(to / this.#z);
    }
  }

  /**
   * The keys every slider answers: an arrow goes a step, Home to the whole web and End to
   * the closest. They are the scale's own while it has the keys, so no arrow walks the map.
   */
  #key(event: KeyboardEvent): void {
    const by = Object.hasOwn(KEYS, event.key) ? KEYS[event.key] : undefined;
    if (by === undefined || event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    this.#go(by(this.#z));
  }

  /** Says the view `z` times in on the scale, or hides it for none: a cell open, or the outline. */
  say(z: number | undefined): void {
    this.#scale.hidden = z === undefined;
    if (z === undefined) {
      return;
    }
    this.#z = z;
    const step = stepOf(z);
    this.#scale.setAttribute("aria-valuenow", String(step));
    this.#scale.setAttribute("aria-valuetext", stepWords(step));
    for (const tick of this.#scale.querySelectorAll<HTMLElement>("[data-step]")) {
      tick.classList.toggle("at", tick.dataset["step"] === String(step));
    }
  }
}

export { STOPS, Scale, stepBy, stepOf, stepWords };
