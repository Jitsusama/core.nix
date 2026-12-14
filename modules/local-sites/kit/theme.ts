// The theme switch every site carries in its list of keys (keylist.css draws it):
// light, the system's, or dark, kept across visits. The page's head sets the
// kept choice before the first paint; this checks its radio and keeps what
// Joel turns it to. The radios are real ones, so their keys are the
// browser's own.

type Choice = "light" | "system" | "dark";

const CHOICES: readonly Choice[] = ["light", "system", "dark"];

/** Whether `value` is one of the switch's choices. */
function isChoice(value: string | undefined): value is Choice {
  return CHOICES.some((choice) => choice === value);
}

/** Keeps `choice` for the next visit, where the browser keeps anything. */
function keep(choice: Choice): void {
  try {
    if (choice === "system") {
      localStorage.removeItem("theme");
    } else {
      localStorage.setItem("theme", choice);
    }
  } catch {
    // A browser that keeps nothing, as a private window may refuse to,
    // still switches for this visit, which is all it can be asked for.
  }
}

/** Shows the page in `choice`. */
function wear(choice: Choice): void {
  if (choice === "system") {
    document.documentElement.removeAttribute("data-theme");
  } else {
    document.documentElement.dataset["theme"] = choice;
  }
}

/**
 * Has `root` read the window's width for good, before a look is worn.
 *
 * The web kit keeps room for a scrollbar on the root, and Chromium lays the
 * page out first with the root's fluid size read against the window whole.
 * The first restyle of the root after that reads the window less that room,
 * so the first look worn in a visit moved every line of the page a little,
 * and far down a long page a lot. Restyling the root once as the page
 * starts, after a layout is read, which is what makes the restyle count,
 * rests the page where a look would leave it while nobody has read a line.
 */
function settle(root: HTMLElement): void {
  root.getBoundingClientRect();
  root.style.setProperty("--settled", "1");
}

/** Wires the switch's radios in `document`, its kept choice checked. */
function themeSwitch(): void {
  settle(document.documentElement);
  const kept = document.documentElement.dataset["theme"];
  const now: Choice = isChoice(kept) ? kept : "system";
  for (const radio of document.querySelectorAll<HTMLInputElement>(".switch input[type=radio]")) {
    radio.checked = radio.value === now;
    radio.addEventListener("change", () => {
      if (radio.checked && isChoice(radio.value)) {
        wear(radio.value);
        keep(radio.value);
      }
    });
  }
}

export { themeSwitch };
