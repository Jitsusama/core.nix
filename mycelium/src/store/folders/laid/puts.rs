//! A put into the closed `messages/`: what says a message was said
//! already, and what is written over. And a filing there, straight
//! into a day's folder.

use std::io;

use serde_json::Value;

use super::LAID_MOST;
use crate::store::folder::Folder;
use crate::store::folders::{Folders, day_of, sent_at, write_in};

impl Folders {
    /// Puts `body` as the message `id`, whose file is `file`, in the
    /// closed folder `messages`, and says whether it was new: not
    /// where a copy is kept of it, nor where an end from before the
    /// copies wrote it, at the top or in its day's folder, nor where a
    /// file there with no copy says these very words: that one is
    /// kept as its copy, the words vouched for now by whoever put
    /// them, so a message a machine held before its folder was closed,
    /// sent again by a far end, wakes nobody a second time, one whose
    /// file says a `session` at its top besides among them. Where the
    /// close is at its strictest and that file is one of this
    /// account's own that others may write in place, as an end from
    /// before writes one, it is written over besides, so the node is
    /// told of a file it reads: that end woke the message's sessions
    /// as it wrote it, so it is no more new than the others. Anything
    /// else under its name is written over, and says nothing of
    /// whether the message was said.
    ///
    /// Only this account's own copy can fail the put for what it
    /// reads as. Whatever stands in the shared folder that can't be
    /// read for what it is, the day's folder among it, says nothing:
    /// any account that may write there can lay such a thing, under
    /// a day's name for every message of that day, and a put that
    /// failed for it would keep no message at all. Read as nothing, a
    /// message held already may be put again and wake its session
    /// twice, which is the lesser harm.
    pub(in crate::store::folders) fn put_closed(
        &self,
        messages: &Folder,
        id: &str,
        file: &str,
        body: &Value,
    ) -> io::Result<bool> {
        if Self::copy_of(messages, id, file)?.is_some() {
            return Ok(false);
        }
        let day = sent_at(id)
            .and_then(day_of)
            .and_then(|day| messages.folder_closed(&day).ok());
        let folders = || std::iter::once(messages).chain(day.as_ref());
        let own = |folder: &Folder| matches!(folder.read(file), Ok(Some(_)));
        if folders().any(own) {
            return Ok(false);
        }
        // One that holds more than any laid file may says no words.
        // A `session` at its top is none of them: what is put never
        // says one, so an end from before that wrote one for a far
        // end wrote these words but for it. Nor is where this machine
        // heard it, which each link says by its own far end's name:
        // the same line sent again by another machine is the same.
        let words = |mut said: Value| {
            if let Some(words) = said.as_object_mut() {
                words.remove("session");
                words.remove("heardFrom");
            }
            said
        };
        let put = words(body.clone());
        let same = |folder: &Folder| {
            let laid = folder.stands_within(file, LAID_MOST).ok().flatten();
            let laid = laid.and_then(|laid| serde_json::from_slice::<Value>(&laid).ok());
            laid.is_some_and(|laid| words(laid) == put)
        };
        let new = !folders().any(same);
        // A file of this account's own that others may write in
        // place, where the close is at its strictest, is one this
        // node left unread: written over, it is read. It is told of
        // only where its words are new, since the end that wrote the
        // file woke its sessions then.
        let unread = || self.strict() && folders().any(|folder| folder.loose(file));
        if new || unread() {
            write_in(messages, file, body)?;
        } else {
            let bytes = serde_json::to_vec(body).map_err(io::Error::other)?;
            messages.keep(file, &bytes)?;
        }
        self.forgets(id);
        self.hourly();
        Ok(new)
    }

    /// Files `body` as the message `id`, whose file is `file`, in
    /// the folder `day` of the closed folder `messages`, its day's,
    /// and says whether it was new, by the looks
    /// [`Self::put_closed`] makes: not where a copy is kept of it,
    /// nor where a file of this account's stands under its name at
    /// the top or in its day's folder, nor where a file there with
    /// no copy says these very words, whether or not it says it was
    /// filed, which are kept as its copy as they are filed.
    /// One that is new is written in its day's folder, made where
    /// there is none, with its copy. Nothing is written at the top,
    /// so no file there is written over as a put writes over one:
    /// whatever stands under the name of a line this old is read
    /// behind its copy from then on, as any laid over a put is.
    pub(in crate::store::folders) fn file_closed(
        &self,
        messages: &Folder,
        (id, file): (&str, &str),
        day: &str,
        body: &Value,
    ) -> io::Result<bool> {
        if Self::copy_of(messages, id, file)?.is_some() {
            return Ok(false);
        }
        let its_day = messages.folder_closed(day).ok();
        let folders = || std::iter::once(messages).chain(its_day.as_ref());
        let own = |folder: &Folder| matches!(folder.read(file), Ok(Some(_)));
        if folders().any(own) {
            return Ok(false);
        }
        // The words a put reads a file there for, a `session` and
        // where it was heard apart, and that a link files it, which
        // no file laid says (council 000136: F10, F21).
        let words = |mut said: Value| {
            if let Some(words) = said.as_object_mut() {
                words.remove("session");
                words.remove("heardFrom");
                words.remove(crate::store::FILED);
            }
            said
        };
        let put = words(body.clone());
        let same = |folder: &Folder| {
            let laid = folder.stands_within(file, LAID_MOST).ok().flatten();
            let laid = laid.and_then(|laid| serde_json::from_slice::<Value>(&laid).ok());
            laid.is_some_and(|laid| words(laid) == put)
        };
        let new = !folders().any(same);
        if new {
            messages.make_folder(day)?;
            write_in(&messages.folder_closed(day)?, file, body)?;
        } else {
            // Kept as the link files it, the word that it was filed
            // with it: a file that stands with no copy is one this
            // store took from nobody, since a link files only what
            // the store answers as no message, so the line is told
            // to nobody still (council 000137: F1, F6, F12, F14).
            let bytes = serde_json::to_vec(body).map_err(io::Error::other)?;
            messages.keep(file, &bytes)?;
        }
        self.forgets(id);
        self.hourly();
        Ok(new)
    }
}
