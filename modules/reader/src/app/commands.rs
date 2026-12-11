//! The command line's side: the file followed, what it says, the commands it
//! runs and their history.

use super::{Landing, Reload, desktop_open};
use crate::{App, ex, keys_logged, links, outline, search};

impl App {
    /// gf: with the cursor on a character, goes by the name under it or
    /// after it on its line, by a link or written, and none behind it, or
    /// says it can't find that one, as vi's gf does with the name under the
    /// cursor; with the cursor on a whole line, by the first link from it
    /// down to another file, or the first path written from there that is
    /// a file. A link goes on to the heading it names, here or in its file,
    /// as Ctrl+] goes; a markdown file opens in this window, at its heading
    /// or where it was left, and anything else as the desktop opens it.
    pub(crate) fn follow_file(&mut self) {
        if self.character_waits() {
            return self.say(super::STILL_READING);
        }
        let page = self.painter.page();
        let is_file = std::path::Path::is_file;
        let going = if let Some((line, x_pt)) = self.character_on() {
            let pieces = links::pieces(&page.frame);
            match links::file_here(&pieces, line, x_pt, &self.file, is_file) {
                Ok(going) => Some(going),
                Err(None) => None,
                Err(Some(said)) => {
                    return self.say(&format!("E447: Can't find file \"{said}\" in path"));
                }
            }
        } else {
            let lines = self.words.as_deref().unwrap_or_default();
            let (from, (_, foot)) = (self.cursor_pt(), self.view_pt());
            links::going_down(
                links::links(&page.frame),
                lines,
                (from, foot),
                &self.file,
                is_file,
            )
        };
        self.go(going);
    }

    /// gf over a selection: goes by what it held on one line as a file's
    /// name, as Vim's `v_gf` does, or says it can't find that one.
    pub(crate) fn follow_named(&mut self, name: String) {
        let name = links::Name::Written(name);
        match links::going(&name, &self.file, std::path::Path::is_file) {
            None => self.say(&format!(
                "E447: Can't find file \"{}\" in path",
                name.said()
            )),
            going => self.go(going),
        }
    }

    /// Goes where gf found: a heading here, another file, or nowhere, the
    /// page shown itself said by its name, lines and bytes, as Vim says a
    /// file it edits again.
    fn go(&mut self, going: Option<links::Going>) {
        match going {
            None => self.say("E446: No file name under cursor"),
            Some(links::Going::Here) => {
                if keys_logged() {
                    eprintln!("file: here");
                }
                // Counted from the file as this page's lines were read from
                // it, as Vim counts its buffer, and from the disk only
                // before they're read.
                let shown = (self.layout.as_ref())
                    .and_then(|layout| layout.of(self.painter.version))
                    .map(crate::select::Layout::source);
                let read = || {
                    crate::page::files::words(&self.file).inspect_err(|error| {
                        eprintln!("reader: can't read {}: {error}", self.file.display());
                    })
                };
                let said = links::staying(&self.file, shown, read);
                self.say(&said);
            }
            Some(links::Going::Heading(anchor)) => self.follow(&format!("#{anchor}")),
            Some(links::Going::File(file, heading)) => {
                if keys_logged() {
                    eprintln!("file: {}", file.display());
                }
                if links::markdown(&file) {
                    self.remember(self.heading() / self.px_per_pt());
                    // A name in a waiting page's words is its writer's to choose.
                    crate::web::led_to(&self.file, &file);
                    self.open(file, heading.map_or(Landing::Kept, Landing::Heading));
                } else {
                    desktop_open(&file.to_string_lossy());
                }
            }
        }
    }

    /// Says something in the prompt's row until the next key, as Neovim
    /// says an error on its command line.
    pub(crate) fn say(&mut self, said: &str) {
        if keys_logged() {
            eprintln!("said: {said}");
        }
        self.said = Some(said.to_string());
        self.ask_prompt();
    }

    /// Takes a key while a command is typed after :, doing it on Return.
    pub(crate) fn commanded(&mut self, said: search::Typed) {
        match said {
            search::Typed::Changed => {
                self.menu_away = false;
                self.narrow_menu();
                self.ask_prompt();
            }
            search::Typed::Done => {
                let Some(typing) = self.commanding.take() else {
                    return;
                };
                self.close_menu();
                self.prompt_shown = false;
                self.remember_line(&typing.typed);
                self.run_line(&typing.typed);
            }
            search::Typed::Cancelled => {
                self.commanding = None;
                self.close_menu();
                self.prompt_shown = false;
            }
            search::Typed::Nothing => {}
        }
        if !self.frame_pending {
            self.draw();
        }
    }

    /// Keeps a line run for :his and @:, as Vim's history keeps them: once
    /// each, the newest last, fifty at most, as the launcher's are.
    pub(crate) fn remember_line(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        self.earlier.retain(|earlier| earlier != line);
        self.earlier.push(line.to_string());
        let over = self.earlier.len().saturating_sub(EARLIER_KEPT);
        self.earlier.drain(..over);
    }

    /// @: the last line run, run again, or Vim's E30 with none yet.
    pub(crate) fn again_command(&mut self) {
        match self.earlier.last().cloned() {
            Some(line) => self.run_line(&line),
            None => self.say("E30: No previous command line"),
        }
    }

    /// :his: the lines run, oldest first and the newest chosen, each by its
    /// number as Vim's :his numbers them; Return runs the one chosen.
    fn list_history(&mut self) {
        let rows: Vec<outline::Row> = self
            .earlier
            .iter()
            .enumerate()
            .map(|(at, line)| outline::Row {
                level: 1,
                words: format!("{}  {line}", at + 1),
                to: outline::To::Command(line.clone()),
            })
            .collect();
        if rows.is_empty() {
            return self.say("E30: No previous command line");
        }
        let newest = rows.len() - 1;
        self.list(rows, newest);
    }

    /// :pic: asks for the pictures on the web this page names, where it
    /// waits to be asked (web.rs), and sets the page again, so each is
    /// fetched and shown as it comes. The ask is for what is named in the
    /// words the page shown was set from: one its writer adds after waits
    /// for another, and where the file no longer reads as shown he is
    /// told the ask fetched none as the page next takes the screen
    /// (`take_incoming`), or as its set fails (`saved`), or as another
    /// file is opened in its place (`open`). A page that asks for its own,
    /// or may ask for none, says so, and while another file is opening
    /// in this one's place the next set is that file's, so none is taken.
    fn ask_pictures(&mut self) {
        let page = crate::web::Page::of(&self.file);
        if page.copy {
            return self.say("A copy of another machine's words has no picture fetched");
        }
        if !page.waits {
            return self.say("This page's pictures are fetched as it opens");
        }
        if self.following.is_some() || !crate::web::ask_of(&self.file) {
            return self.say(super::STILL_READING);
        }
        if let Some(to) = self.reload_to.as_ref() {
            let _ = to.send(Reload::Fetched);
        }
        self.say("Asking for the pictures this page names now");
    }

    /// Runs a command line's words, as Return on it does.
    pub(crate) fn run_line(&mut self, typed: &str) {
        let command = ex::parse(typed);
        match &command {
            ex::Command::Go(range) => self.go_to_range(*range),
            ex::Command::Quit => self.exit = true,
            ex::Command::NoHighlight => self.highlighting = false,
            ex::Command::Change => self.say(ex::CANNOT_CHANGE),
            ex::Command::Copy(range) => self.copy_range(*range),
            ex::Command::Edit(file) => self.edit(file.as_deref()),
            ex::Command::File { on, times } => self.file_beside(*on, *times),
            ex::Command::Help => self.show_keys(true),
            ex::Command::Global { pattern, range } => self.list_global(pattern, *range),
            ex::Command::Marks(letters) => self.list_marks(letters),
            ex::Command::Jumps => self.list_jumps(),
            ex::Command::History => self.list_history(),
            ex::Command::Pictures => self.ask_pictures(),
            ex::Command::Nothing => {}
            ex::Command::Refused(said) => self.say(said),
        }
        if keys_logged() {
            eprintln!(
                "command: {typed:?} is {command:?}: heading {:.1} pt",
                self.heading() / self.px_per_pt()
            );
        }
    }
}

/// How many lines the command line's history keeps, as the launcher's.
const EARLIER_KEPT: usize = 50;
