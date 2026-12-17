// The hands that move the view of the web, as they move every map: the
// wheel goes closer about the pointer, and so does a trackpad's pinch, which
// a browser tells as a wheel with Control held; two fingers pinch about
// their middle; a drag moves the web; and a double press on open ground goes
// a step closer there. The keys' steps come through here too, and the view
// following the keys to a mark out of sight (follow.ts), so one place holds
// the view he has of the web with nothing open. It tells the page that view
// moved, and whether to glide there, and nothing else: a press stays the
// page's own, and a drag ends in none. What the pointers held down come to
// is presses.ts's; this hears them.

import { fitted, holding } from "./follow.ts";
import type { Box, Frame, Place } from "./layout.ts";
import { Presses } from "./presses.ts";
import { type View, WHOLE } from "./view.ts";
import type { Ground } from "./zoom.ts";
import { about, CLOSEST, held, middleOf, nearness, STEP, spanOf, turned } from "./zoom.ts";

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
  readonly #presses = new Presses();
  #frame: number | undefined;
  /** The box the marks span, kept for as long as they sit where they do. */
  #span: { readonly of: ReadonlyMap<string, Place>; readonly box: Box } | undefined;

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
    // A pointer is let go wherever it is by then, over what hangs from the map or a word
    // at the foot as over the map, so its lift is heard on the window, before any of them.
    for (const lifted of ["pointerup", "pointercancel"] as const) {
      globalThis.addEventListener(lifted, (event) => this.#lift(event), { capture: true });
    }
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
   * Goes `by` times closer about the keys' mark `at`, where it is in sight, or the ground's
   * middle, gliding: whether the view moved, which it doesn't at the closest, nor while a
   * cell is open. A view held in its bounds may not keep that mark where it was, so the
   * step itself ends where the mark is still in sight (follow.ts): one step is one glide,
   * and no reading that lands in it has the view to aim again.
   */
  step(by: number, at?: Place & { readonly id: string }): boolean {
    const on = this.#on();
    if (on === undefined) {
      return false;
    }
    const to = about(on, at ?? middleOf(on.frame), by);
    const mark = at === undefined ? undefined : this.#laid()?.places?.get(at.id);
    return this.#set(mark === undefined ? to : holding({ ...on, view: to }, mark), true);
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
    if (on === undefined || at === undefined || this.#presses.held || this.#frame !== undefined) {
      return false;
    }
    return this.#set(holding(on, at), true);
  }

  /**
   * Fits the view to the marks `ids`, gliding (follow.ts's fitted), as when the map is
   * opened on one network: whether it moved. With a cell open the view is in on that cell,
   * and nothing is fitted.
   */
  fit(ids: Iterable<string>): boolean {
    const [on, places] = [this.#on(), this.#laid()?.places];
    if (on === undefined || places === undefined) {
      return false;
    }
    return this.#set(
      fitted(
        on,
        [...ids].flatMap((id) => places.get(id) ?? []),
      ),
      true,
    );
  }

  /**
   * Shows the whole web again, gliding out to it. With a cell open the page is in on that
   * cell, and glides out as it is stepped out of: here the view he had is let go, and
   * nothing is told, so that step out is the one glide.
   */
  whole(): void {
    if (this.#laid() === undefined) {
      this.#view = WHOLE;
      this.#map.removeAttribute("data-closer");
    } else {
      this.#set(WHOLE, true);
    }
  }

  /** The web where the view may move, with the view held to its window. */
  #on(): Ground | undefined {
    const laid = this.#laid();
    if (laid?.places === undefined || laid.frame === undefined) {
      return undefined;
    }
    // The view is asked for several times a frame, and the span is a walk of every mark.
    if (this.#span?.of !== laid.places) {
      this.#span = { of: laid.places, box: spanOf(laid.places.values()) };
    }
    const on = { view: this.#view, frame: laid.frame, span: this.#span.box };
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

  /**
   * A turn of the wheel goes closer about the pointer, and the page under it scrolls
   * nowhere. A pinch on a trackpad, a wheel with Control held, is the map's wherever it
   * falls on it: with a cell open it moves nothing, and the browser never takes it to
   * zoom its own page.
   */
  #wheel(event: WheelEvent): void {
    const on = this.#on();
    if (on !== undefined || event.ctrlKey) {
      event.preventDefault();
    }
    if (on !== undefined) {
      const by = turned(event.deltaY, event.deltaMode, event.ctrlKey);
      this.#set(about(on, this.#at(event), by), false);
    }
  }

  /** A pointer goes down: a press begins, or a second finger joins the first. */
  #press(event: PointerEvent): void {
    if (event.pointerType === "mouse" && event.button !== 0) {
      return;
    }
    const ground = event.target instanceof Element && event.target.closest("[data-key]") === null;
    this.#presses.down(event.pointerId, this.#at(event), ground && this.#on() !== undefined);
  }

  /** A pointer moves: held down, it drags the web or pinches it, as presses.ts decides. */
  #drag(event: PointerEvent): void {
    const to = this.#presses.move(
      event.pointerId,
      this.#at(event),
      this.#on(),
      event.buttons !== 0,
    );
    if (to !== undefined) {
      // From here it is a drag: the map holds the pointer, wherever it goes, until it lifts.
      this.#map.setPointerCapture(event.pointerId);
      this.#map.style.cursor = "grabbing";
      this.#set(to, false);
    }
  }

  /** A pointer lifts, wherever it was let go: with the last of them the drag is over. */
  #lift(event: PointerEvent): void {
    this.#presses.up(event.pointerId);
    if (!this.#presses.held) {
      this.#map.style.cursor = "";
    }
  }

  /** The click a drag ends in is kept from the page, which would take it for a press. */
  #swallow(event: MouseEvent): void {
    if (this.#presses.strays()) {
      event.stopPropagation();
      event.preventDefault();
    }
  }

  /** The last press did work of its own, so it is half of no double press. */
  spent(): void {
    this.#presses.spent();
  }

  /**
   * A double press on open ground goes a step closer there, where both presses fell on it
   * and neither was spent.
   */
  #twice(event: MouseEvent): void {
    const on = this.#on();
    if (this.#presses.twice && on !== undefined) {
      this.#set(about(on, this.#at(event), STEP), true);
    }
  }
}

export { Gestures };
