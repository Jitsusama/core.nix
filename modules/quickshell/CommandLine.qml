// The command line, the : line, as Vim's command line after a colon
// (VKCF3Z's spec, The Command Line): while it's open it takes the head, the
// find line's place, since Vim's : and / are one line (Joel, 2026-11-06:
// "the top bar should be taken over when you go into :, it is basically /
// by default"). The accent's : stands in the head's first column, where the
// find's / does, and what's typed in the mono at Figure on the rows' names'
// column, with the mono's bar caret in the accent, as insert's is
// (docs/design.md, Vi's Keys). What its menu lists, how typing narrows it
// and what Return runs are Commands.js's; this holds how the keys stand,
// and the launcher lists its menu as its rows. The launcher makes it only
// while : is open (a Loader), so a launcher that never sees : makes
// nothing.
//
// Its keys are Vim's command line's and his cmp's (modules/neovim/keys.nix):
// letters type, ← → Home End move the caret, Backspace, Ctrl+H, Ctrl+W and
// Ctrl+U delete, Ctrl+R then + or * puts the clipboard in; Tab, Shift+Tab,
// ↓ ↑, Ctrl+N and Ctrl+P choose a line, writing it in; Ctrl+Y takes what's
// chosen and Ctrl+E puts the menu away;
// Return runs exactly what's typed; Escape and Ctrl+C drop the line, and
// Backspace on an empty line gives normal. Return, Escape and Backspace
// leaving act only on a fresh press, so a held key never runs or leaves
// what it only reached.
pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import "Bands.js" as Bands
import "Commands.js" as Commands
import "LineEditing.js" as LineEditing

Item {
    id: line

    // The menu's lines, as Commands.listed made them when : was pressed.
    property var menu: []
    // A named command's arguments, listed after a space (Commands.narrowed):
    // (entry, arg) => [{ value, note }], or null for one that has none.
    property var argued: null
    // How choosing stands: what was typed, the line chosen and what the
    // line holds (Commands.typing).
    property var choosing: Commands.typing("")
    // Whether Ctrl+Y or Ctrl+E has put the menu away, until the next letter.
    property bool away: false
    // Whether Ctrl+R waits for the register it puts, as the launcher's
    // line reads it (LineEditing.js).
    property bool register: false
    // The menu as typed narrows it, which Tab and the arrows choose among.
    readonly property var shown: away ? [] : Commands.narrowed(menu, choosing.typed, argued)
    // The line chosen, or null.
    readonly property var chosenLine: choosing.at >= 0 ? shown[choosing.at] ?? null : null
    readonly property string text: input.text
    readonly property int caret: input.cursorPosition

    // Return, with what it runs (Commands.ran): { entry, bang, arg }, { go }
    // or { error }.
    signal ran(var read)
    // The line let go: "dropped" by Escape or Ctrl+C, putting back what it
    // covered, or "normal" by Backspace on an empty line, with the key's
    // name, as key() says it.
    signal letGo(string how, string key)

    implicitHeight: 4 * Theme.space.beat
    // On what's typed's baseline, so a surface can set the line on its own.
    baselineOffset: input.y + input.baselineOffset
    // Where its : stands and what's typed starts, which the launcher sets
    // to the find's / and its rows' names (Choice.qml): by themselves, an
    // inset in and a glyph's column on, a mark's square cell, a line pitch
    // wide, and the mark rung before its text.
    property real markAt: Theme.space.rung.inset
    // Given, where the : centres its ink across instead, as the launcher
    // stands it in its place glyph's cell, where the find's / stands.
    property real markMiddle: -1
    property real typedAt: Theme.space.rung.inset + Theme.level.name.pitch
        + Theme.space.rung.mark

    // Takes the keys, as : opens it, with the range it opens on written in,
    // as a count's .,.+2 or visual's '<,'>, and after it the command it
    // opens with, as Return on a row that ends something writes its own.
    // Written each time, the empty line too: a line kept between openings, as
    // the talk line's is, opened again on what its last had typed, so a plain
    // : after `in PLACE` stood on that (a council, 2026-12-10); and its menu
    // is back, where Ctrl+Y or Ctrl+E had put the last one away, with no
    // register waited on.
    function take(range, typed) {
        input.forceActiveFocus();
        away = false;
        register = false;
        write(Commands.typing(`${range}${typed ?? ""}`));
    }

    function write(choosing) {
        line.choosing = choosing;
        input.text = choosing.line;
        input.cursorPosition = input.text.length;
    }

    function choose(step) {
        write(Commands.chosen(choosing, step, shown));
    }

    // A key of the line's own, by its name, as Prompt.qml names keys.
    function key(event) {
        const control = (event.modifiers & Qt.ControlModifier) !== 0;
        const letter = control && event.key >= Qt.Key_A && event.key <= Qt.Key_Z
            ? String.fromCharCode(event.key + 32) : "";
        if (control)
            return letter === "" ? "" : `Ctrl+${letter}`;
        switch (event.key) {
        case Qt.Key_Return:
        case Qt.Key_Enter:
            return "Return";
        case Qt.Key_Escape:
            return "Escape";
        case Qt.Key_Tab:
            return (event.modifiers & Qt.ShiftModifier) !== 0 ? "Shift+Tab" : "Tab";
        case Qt.Key_Backtab:
            return "Shift+Tab";
        case Qt.Key_Down:
            return "Down";
        case Qt.Key_Up:
            return "Up";
        case Qt.Key_Backspace:
            return "Backspace";
        default:
            return "";
        }
    }

    // The key after Ctrl+R, a modifier alone passed over: + or * puts the
    // clipboard's first line in at the caret, as Vim's Ctrl+R + does, and
    // any other is taken, putting nothing.
    function registered(event) {
        line.register = false;
        const read = LineEditing.edit({ text: input.text, caret: input.cursorPosition,
            register: true }, event.text, false);
        if (read.act === "paste") {
            input.insert(input.cursorPosition, (Quickshell.clipboardText ?? "").split("\n")[0]);
            line.choosing = Commands.typing(input.text);
            line.away = false;
        }
    }

    function pressed(event) {
        const held = event.isAutoRepeat;
        if (line.register && event.text !== "") {
            line.registered(event);
            event.accepted = true;
            return;
        }
        const named = key(event);
        switch (named) {
        case "Escape":
        case "Ctrl+c":
            if (!held)
                line.letGo("dropped", named);
            break;
        case "Return":
            if (!held)
                line.ran(Object.assign(Commands.ran(input.text, line.menu),
                    { typed: input.text }));
            break;
        case "Tab":
        case "Down":
        case "Ctrl+n":
            line.choose(1);
            break;
        case "Shift+Tab":
        case "Up":
        case "Ctrl+p":
            line.choose(-1);
            break;
        case "Ctrl+y":
            line.choosing = Commands.taken(line.choosing);
            line.away = true;
            break;
        case "Ctrl+e":
            line.write(Commands.dropped(line.choosing));
            line.away = true;
            break;
        case "Backspace":
        case "Ctrl+h":
            // A held Backspace stops at empty, and only a fresh press
            // leaves the line.
            if (input.text === "") {
                if (!held)
                    line.letGo("normal", named);
            } else if (input.selectionStart !== input.selectionEnd) {
                input.remove(input.selectionStart, input.selectionEnd);
            } else if (input.cursorPosition > 0) {
                input.remove(input.cursorPosition - 1, input.cursorPosition);
            }
            break;
        case "Ctrl+w":
            input.remove(Commands.wordStart(input.text, input.cursorPosition),
                input.cursorPosition);
            break;
        case "Ctrl+u":
            input.remove(0, input.cursorPosition);
            break;
        case "Ctrl+r":
            line.register = LineEditing.edit(LineEditing.line(input.text, input.cursorPosition),
                "Ctrl+R", false).line.register;
            break;
        default:
            // A letter held types once, as every field of ours does, and
            // the rest are the field's own: letters, the arrows along the
            // line, Home and End.
            if (held && event.text !== "" && event.text >= " ")
                break;
            return;
        }
        event.accepted = true;
    }

    FontMetrics {
        id: face
        font: input.font
    }

    // How tall its capitals and small letters stand, which it centres in
    // its height by eye, as the find line centres its own (Bands.js), so
    // the : sits where the / did: TextMetrics, which measures once the face
    // has loaded, as a FontMetrics' call in a binding doesn't.
    TextMetrics {
        id: caps
        text: "H"
        font: input.font
    }
    TextMetrics {
        id: smalls
        text: "x"
        font: input.font
    }

    TextMetrics {
        id: colonInk
        text: ":"
        font: input.font
    }

    Text {
        id: sigil
        x: line.markMiddle < 0 ? line.markAt
            : line.markMiddle - colonInk.tightBoundingRect.x - colonInk.tightBoundingRect.width / 2
        anchors.baseline: input.baseline
        text: ":"
        color: Theme.accent
        font: input.font
    }

    TextInput {
        id: input
        x: line.typedAt
        width: parent.width - x - Theme.space.rung.inset
        y: Bands.baseline(line.height, caps.tightBoundingRect.height,
            smalls.tightBoundingRect.height) - baselineOffset
        focus: true
        clip: true
        color: Theme.strong
        selectionColor: Theme.selection
        selectedTextColor: Theme.strong
        font.family: Theme.level.figure.family
        font.pointSize: Theme.level.figure.pointSize
        font.weight: Theme.level.figure.weight
        font.features: Theme.level.figure.features
        font.letterSpacing: Theme.level.figure.letterSpacing
        // Qt gives these handlers of their own before Keys.onPressed, so
        // they're handed to the line's here.
        Keys.onReturnPressed: event => line.pressed(event)
        Keys.onEnterPressed: event => line.pressed(event)
        Keys.onTabPressed: event => line.pressed(event)
        Keys.onBacktabPressed: event => line.pressed(event)
        Keys.onEscapePressed: event => line.pressed(event)
        Keys.onPressed: event => line.pressed(event)
        // A letter typed narrows the menu again, from what's typed now.
        onTextEdited: {
            line.choosing = Commands.typing(text);
            line.away = false;
        }

        // The mono's bar, a quarter of a letter wide, as his guicursor's
        // ver25 draws insert's, in the accent, since it's where the keys go.
        cursorDelegate: Rectangle {
            width: Math.max(1, Math.round(face.advanceWidth("M") / 4))
            color: Theme.accent
            visible: input.cursorVisible
        }
    }
}
