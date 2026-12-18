#!/usr/bin/env python3
"""Count the rubric's script flags in a text.

Usage: measure.py [FILE]   (reads standard input when no file is given)
       measure.py --json [FILE]

The counts are flags that send a text to a reader. They are not a mark: a text
can clear every flag and still fail its readers. The thresholds are starting
points set by eye and have not been calibrated against readers.
"""
import json
import re
import sys

STOCK = (
    "delve delves delving crucial pivotal robust landscape tapestry underscore "
    "underscores underscoring showcase showcases showcasing foster fosters "
    "fostering testament intricate meticulous vibrant seamless comprehensive "
    "leverage leverages leveraging holistic nuanced multifaceted realm "
    "streamline streamlined bolster bolstered garner interplay"
).split()
HEDGES = (
    "might may could perhaps possibly seems seem appears apparently likely "
    "probably presumably somewhat arguably potentially"
).split()
BOOSTERS = (
    "very extremely clearly obviously significantly highly incredibly truly "
    "absolutely definitely certainly"
).split()
VAGUE = "most many several some few numerous various significantly".split()
CONNECTIVES = (
    r"\b(because|so|since|therefore|but|however|although|though|which means|"
    r"so that|as a result|instead)\b"
)
PROCESS = (
    r"\b(I|we) (then |first |next |also )?(ran|checked|looked|started|opened|"
    r"tried|searched|read|grepped|investigated|began|went|dug)\b|\bfirst,? I\b|"
    r"\bafter (running|checking|reading|looking)\b"
)
ADDRESS = (
    r"great question|i hope this helps|let me know|happy to help|feel free|"
    r"would you like me to|here's a|here is a|in summary|to summarize|overall,|"
    r"in conclusion"
)
BACKREF = (
    r"as discussed|as mentioned|the above|per the plan|as noted|see above|"
    r"earlier message|as before|option [A-D]\b|phase \d|step \d|item \d"
)
ING_TAIL = (
    r", (highlighting|ensuring|underscoring|reflecting|showcasing|emphasizing|"
    r"emphasising|fostering|enabling|allowing|making|leading|demonstrating|"
    r"providing|creating|resulting)\b"
)
NOT_BUT = (
    r"\bnot (just|only|merely)\b[^.?!]{0,80}\bbut\b|"
    r"\b(it's|it is|this is|that's) not\b[^.?!]{0,60}[,;] (it's|it is|but)\b|"
    r"\bisn't\b[^.?!]{0,60}[,;] it's\b"
)
ID = (
    r"\b[0-9a-f]{7,40}\b|\b[A-Z]{2,6}-\d{3,}[-A-Z0-9]*\b|`[^`]+`|"
    r"(?<![\w.])[\w.-]*/[\w./-]+\.\w{1,5}\b|#\d{2,}"
)
EMOJI = r"[\u2600-\u27bf\U0001f300-\U0001faff\u2705\u274c]"


def strip_code(text):
    text = re.sub(r"```.*?```", " ", text, flags=re.S)
    return re.sub(r"https?://\S+", " ", text)


def sentences(prose):
    flat = re.sub(r"\s+", " ", prose)
    parts = re.split(r"(?<=[.?!])[\"')\]]*\s+(?=[A-Z\"'(\[])", flat)
    return [p for p in parts if len(p.split()) > 1]


def per100(n, words):
    return round(100.0 * n / words, 2) if words else 0.0


def count(pattern, text, flags=re.I):
    return len(re.findall(pattern, text, flags))


def measure(raw):
    text = strip_code(raw)
    lines = [ln for ln in text.splitlines() if ln.strip()]
    list_lines = [ln for ln in lines if re.match(r"\s*([-*+]|\d+[.)])\s+", ln)]
    headings = [ln for ln in lines if re.match(r"\s*#{1,6}\s", ln)]
    bold_leads = [
        ln for ln in lines
        if re.match(r"\s*(([-*+]|\d+[.)])\s+)?\*\*[^*]+\*\*", ln)
    ]
    prose = re.sub(r"(?m)^\s*([-*+]|\d+[.)]|#{1,6})\s+", "", text)
    prose = re.sub(r"[*_`]", "", prose)
    words = re.findall(r"[A-Za-z][A-Za-z'-]*", prose)
    n = len(words)
    low = [w.lower() for w in words]
    sents = sentences(prose)
    lens = sorted(len(s.split()) for s in sents) or [0]
    p90 = lens[min(len(lens) - 1, int(0.9 * len(lens)))]
    passive = count(
        r"\b(is|are|was|were|be|been|being)\s+(\w+ly\s+)?\w+(ed|en)\b", prose)
    nominal = sum(
        1 for w in low
        if len(w) > 6 and re.search(r"(tion|tions|ment|ments|ness|ity|ities)$", w)
    )
    bare_pct = sum(
        1 for s in sents
        if re.search(r"\d\s?(%|percent)", s)
        and not re.search(r"\b(of|from|than|against|was|were)\b", s)
    )
    out = {
        "words": n,
        "sentences": len(sents),
        "sentence_words_mean": round(sum(lens) / len(lens), 1),
        "sentence_words_p90": p90,
        "sentences_over_35_words": sum(1 for x in lens if x > 35),
        "semicolons_per_100w": per100(prose.count(";"), n),
        "colons_per_100w": per100(len(re.findall(r":(?!\d)", prose)), n),
        "brackets_per_100w": per100(prose.count("("), n),
        "arrows_and_slashes": count(r"->|\u2192|=>|\bw/|\b\w+/\w+\b", prose),
        "connectives_per_100w": per100(count(CONNECTIVES, prose), n),
        "list_line_share": round(len(list_lines) / len(lines), 2) if lines else 0,
        "headings": len(headings),
        "bold_lead_ins": len(bold_leads),
        "bold_spans": count(r"\*\*[^*]+\*\*", text),
        "ids_paths_code_spans": count(ID, text, 0),
        "back_references": count(BACKREF, text),
        "bare_percentages": bare_pct,
        "vague_quantities_per_100w": per100(sum(low.count(w) for w in VAGUE), n),
        "process_narration": count(PROCESS, prose),
        "addressed_openers_closers": count(ADDRESS, prose),
        "stock_words": sum(low.count(w) for w in STOCK),
        "ing_tail_clauses": count(ING_TAIL, prose),
        "not_x_but_y": count(NOT_BUT, prose),
        "serves_as": count(r"\b(serves|stands|acts) as\b", prose),
        "dashes": count(r"\u2014|\u2013|\s--\s|\s-\s", text),
        "emoji": count(EMOJI, text, 0),
        "hedges_per_100w": per100(sum(low.count(w) for w in HEDGES), n),
        "boosters_per_100w": per100(sum(low.count(w) for w in BOOSTERS), n),
        "you_and_i_per_100w": per100(
            sum(low.count(w) for w in ("you", "your", "i", "i'm", "i've", "i'd")), n),
        "contractions_per_100w": per100(
            sum(1 for w in low if re.search(r"(n't|'s|'re|'ve|'ll|'d|'m)$", w)), n),
        "passives_per_100w": per100(passive, n),
        "nominalizations_per_100w": per100(nominal, n),
    }
    out["flags"] = flags(out)
    return out


def flags(m):
    found = []

    def flag(test, words):
        if test:
            found.append(words)

    flag(m["sentence_words_p90"] > 35 or m["sentences_over_35_words"] > 0,
         "long sentences (property 6)")
    flag(m["semicolons_per_100w"] > 1.0, "semicolons stand in for full stops (6)")
    flag(m["brackets_per_100w"] > 1.5, "asides in brackets (6)")
    flag(m["arrows_and_slashes"] > 1, "arrows or slashes stand in for words (5, 6)")
    flag(m["words"] > 60 and m["connectives_per_100w"] < 1.5,
         "few reasons joined to claims (5)")
    flag(m["list_line_share"] > 0.5 and m["words"] > 60,
         "more than half the lines are list items (11)")
    flag(m["bold_lead_ins"] >= 3, "bolded lead-ins (11, 16)")
    flag(m["ids_paths_code_spans"] > 0, "ids, paths or code spans (2)")
    flag(m["back_references"] > 0, "points at something not in the text (2)")
    flag(m["bare_percentages"] > 0, "a percentage with no base (8)")
    flag(m["process_narration"] > 0, "tells how the work was done (9)")
    flag(m["addressed_openers_closers"] > 0, "opener or closer addressed to the user (9, 16)")
    flag(m["stock_words"] > 0, "stock vocabulary (16)")
    flag(m["ing_tail_clauses"] > 0, "a clause tacked on with -ing (16)")
    flag(m["not_x_but_y"] > 0, "not X but Y (16)")
    flag(m["dashes"] > 0, "dashes (16)")
    flag(m["emoji"] > 0, "emoji (16)")
    flag(m["hedges_per_100w"] > 2.0, "hedges pile up (17)")
    flag(m["boosters_per_100w"] > 1.0, "boosters (17)")
    flag(m["words"] > 60 and m["you_and_i_per_100w"] < 0.5, "no you and no I (15)")
    flag(m["nominalizations_per_100w"] > 6.0, "noun-heavy (15, 16)")
    return found


def main(argv):
    as_json = "--json" in argv
    paths = [a for a in argv[1:] if a != "--json"]
    raw = open(paths[0], encoding="utf-8").read() if paths else sys.stdin.read()
    m = measure(raw)
    if as_json:
        print(json.dumps(m, indent=2))
        return 0
    for key, value in m.items():
        if key != "flags":
            print(f"{key:32} {value}")
    print()
    if m["flags"]:
        print("Flags, each a reason to give the text to a reader:")
        for f in m["flags"]:
            print(f"  - {f}")
    else:
        print("No flags. That is not a pass: give it to a reader.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
