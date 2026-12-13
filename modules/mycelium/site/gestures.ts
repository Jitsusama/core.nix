// The hands that move the view of the web, as they move every map: the
// wheel goes closer about the pointer, and so does a trackpad's pinch, which
// a browser tells as a wheel with Control held; two fingers pinch about
// their middle; a drag moves the web; and a double press on open ground goes
// a step closer there. The keys' steps come through here too, and the view
// following the keys to a mark out of sight (follow.ts), so one place holds
// the view he has of the web with nothing open. It tells the page that view
// moved, and whether to glide there, and nothing else: a press stays the
// page's own, and a drag ends in none.

import { holding } from "./follow.ts";
import type { Frame, Place } from "./layout.ts";
import { type View, WHOLE } from "./view.ts";
import type { Ground } from "./zoom.ts";
import { about, CLOSEST, held, middleOf, moved, nearness, STEP, spanOf, turned } from "./zoom.ts";

/** How far a pointer may wander, in px, and its press still be a press and no drag. */
const SLOP = 4;

/** The web as the page holds it: where each mark sits and in which window, once laid out. */
interface Laid {
  readonly places: ReadonlyMap<string, Place> | undefined;
  readonly frame: Frame | undefined;
}

/** The view he has of the web, and what moves it. */
class Gestures {
  readonly #map: HTMLElement;
  readonly #laid: () => Laid | undefined;
  readonly #told: (glided: boolean) => void;
  #view: View = WHOLE;
  /** Each pointer held down on the map, and where it last was. */
  readonly #down = new Map<number, Place>();
  /** Where the press under way began, and what it has become: still a press, or a drag. */
  #began: Place | undefined;
  #kind: "press" | "drag" = "press";
  /** Whether the press before this one was on open ground, as a double press's first is. */
  #open = [false, false];
  #frame: number | undefined;

  /**
   * Listens on `map`. `laid` answers the web as laid out while the view may
   * move, and nothing while a cell is open; `told` is told each time the
   * view moved, and whether the map should glide to it.
   */
  constructor(map: HTMLElement, laid: () => Laid | undefined, told: (glided: boolean) => void) {
    this.#map = map;
    this.#laid = laid;
    this.#told = told;
    map.addEventListener("wheel", (event) => this.#wheel(event), { passive: false });
    map.addEventListener("pointerdown", (event) => this.#press(event));
    map.addEventListener("pointermove", (event) => this.#drag(event));
    map.addEventListener("pointerup", (event) => this.#lift(event));
    map.addEventListener("pointercancel", (event) => this.#lift(event));
    // A drag's end is no press: the click it ends in goes no further than here.
    map.addEventListener("click", (event) => this.#swallow(event), { capture: true });
    map.addEventListener("dblclick", (event) => this.#twice(event));
    // A drag selects none of the page's words.
    map.addEventListener("selectstart", (event) => event.preventDefault());
  }

  /** The view he has of the web with nothing open, held to the window as it now is. */
  get view(): View {
    return this.#on()?.view ?? this.#view;
  }

  /** Whether that view is closer than the whole web. */
  get closer(): boolean {
    return this.view !== WHOLE;
  }

  /** Whether that view is as close as the map goes, where a step closer moves nothing. */
  get closest(): boolean {
    return this.#on()?.view.z === CLOSEST;
  }

  /**
   * Goes `by` times closer about the point `at` on screen, or the ground's middle, gliding:
   * whether the view moved, which it doesn't at the closest, nor while a cell is open.
   */
  step(by: number, at?: Place): boolean {
    const on = this.#on();
    return on !== undefined && this.#set(about(on, at ?? middleOf(on.frame), by), true);
  }

  /**
   * Has the view follow the keys to the mark `id`: where that mark is out of sight it
   * glides, as near as it is, just far enough to hold it in sight (follow.ts), and
   * answers that it moved. Nothing moves under a pointer held down, whose drag the view is,
   * nor before a wheel's turn is drawn.
   */
  hold(id: string | null): boolean {
    const on = this.#on();
    const at = id === null ? undefined : this.#laid()?.places?.get(id);
    if (on === undefined || at === undefined || this.#down.size > 0 || this.#frame !== undefined) {
      return false;
    }
    return this.#set(holding(on, at), true);
  }

  /** Shows the whole web again, gliding out to it. */
  whole(): void {
    this.#set(WHOLE, true);
  }

  /** The web where the view may move, with the view held to its window. */
  #on(): Ground | undefined {
    const laid = this.#laid();
    if (laid?.places === undefined || laid.frame === undefined) {
      return undefined;
    }
    const on = { view: this.#view, frame: laid.frame, span: spanOf(laid.places.values()) };
    return { ...on, view: held(on) };
  }

  /**
   * Takes `to` as the view, and tells the page where it moved, at once or in the next
   * frame: whether it moved at all.
   */
  #set(to: View, glided: boolean): boolean {
    const was = this.view;
    this.#view = to;
    if (to.z === was.z && to.dx === was.dx && to.dy === was.dy) {
      return false;
    }
    // The map says how many times in it is seen, for its sheet and for whoever checks it.
    const near = nearness(to);
    if (near === undefined) {
      this.#map.removeAttribute("data-closer");
    } else {
      this.#map.dataset["closer"] = near;
    }
    if (glided) {
      this.#told(true);
    } else if (this.#frame === undefined) {
      // A wheel tells many turns a frame, and a drag many moves: each is drawn once.
      this.#frame = requestAnimationFrame(() => {
        this.#frame = undefined;
        this.#told(false);
      });
    }
    return true;
  }

  /** Where `event` fell on the map, in its own px. */
  #at(event: MouseEvent): Place {
    const box = this.#map.getBoundingClientRect();
    return { x: event.clientX - box.left, y: event.clientY - box.top };
  }

  /** A turn of the wheel goes closer about the pointer, and the page under it scrolls nowhere. */
  #wheel(event: WheelEvent): void {
    const on = this.#on();
    if (on !== undefined) {
      event.preventDefault();
      const by = turned(event.deltaY, event.deltaMode, event.ctrlKey);
      this.#set(about(on, this.#at(event), by), false);
    }
  }

  /** A pointer goes down: a press begins, or a second finger joins the first. */
  #press(event: PointerEvent): void {
    if (event.pointerType === "mouse" && event.button !== 0) {
      return;
    }
    if (this.#down.size === 0) {
      this.#began = this.#at(event);
      this.#kind = "press";
      const ground = event.target instanceof Element && event.target.closest("[data-key]") === null;
      this.#open = [this.#open[1] ?? false, ground && this.#on() !== undefined];
    }
    this.#down.set(event.pointerId, this.#at(event));
  }

  /** A pointer held down moves: one drags the web once past a press's slop, two pinch it. */
  #drag(event: PointerEvent): void {
    const was = this.#down.get(event.pointerId);
    const on = this.#on();
    // With a cell open nothing moves, and a press that wanders is still the page's press.
    if (was === undefined || this.#began === undefined || on === undefined) {
      return;
    }
    const now = this.#at(event);
    const [other] = [...this.#down].filter(([id]) => id !== event.pointerId).map(([, at]) => at);
    const far = Math.hypot(now.x - this.#began.x, now.y - this.#began.y);
    if (other === undefined && this.#kind === "press" && far < SLOP) {
      return;
    }
    this.#down.set(event.pointerId, now);
    // From here it is a drag: the map holds the pointer, wherever it goes, until it lifts.
    this.#kind = "drag";
    this.#map.setPointerCapture(event.pointerId);
    this.#map.style.cursor = "grabbing";
    if (other === undefined) {
      this.#set(moved(on, { x: now.x - was.x, y: now.y - was.y }), false);
      return;
    }
    // Two fingers: closer by how far apart they have come, about their middle, which the
    // web then follows.
    const middle = (one: Place): Place => ({ x: (one.x + other.x) / 2, y: (one.y + other.y) / 2 });
    const apart = (one: Place): number => Math.hypot(one.x - other.x, one.y - other.y) || 1;
    const [from, to] = [middle(was), middle(now)];
    const pinched = about(on, from, apart(now) / apart(was));
    this.#set(moved({ ...on, view: pinched }, { x: to.x - from.x, y: to.y - from.y }), false);
  }

  /** A pointer lifts: with the last of them the drag is over. */
  #lift(event: PointerEvent): void {
    this.#down.delete(event.pointerId);
    if (this.#down.size === 0) {
      this.#map.style.cursor = "";
    }
  }

  /** The click a drag ends in is kept from the page, which would take it for a press. */
  #swallow(event: MouseEvent): void {
    if (this.#kind === "drag") {
      this.#kind = "press";
      event.stopPropagation();
      event.preventDefault();
    }
  }

  /** A double press on open ground goes a step closer there, where both presses fell on it. */
  #twice(event: MouseEvent): void {
    if (this.#open.every(Boolean)) {
      this.step(STEP, this.#at(event));
    }
  }
}

export { Gestures };
