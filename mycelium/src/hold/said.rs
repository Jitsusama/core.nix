//! What a joined terminal says to its holder, and the frames it is
//! sent as; and the one frame its node sends it, joined as nothing.

use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt as _;

use tokio::io::{AsyncRead, AsyncReadExt};

use super::Size;
use crate::hosted_attach::viewer;
use crate::record::Window;

/// What a joined terminal says to its holder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// Bytes typed, for the program.
    Typed(Vec<u8>),
    /// The terminal's size, first on joining and again on each change.
    Size(Size),
    /// The window the terminal is, once on joining, if it can say.
    Window(Window),
    /// The names of what the terminal's viewer draws, once on joining
    /// and before its size, where it has a viewer that says. Only a
    /// holder whose record says `viewers_say` is sent it: one that
    /// doesn't know the frame stops reading the terminal that said it.
    Viewers(Vec<String>),
    /// Its node's ask that the program be frozen where it stands, its
    /// hold parked ([`super::holder::frozen`]): said by no terminal,
    /// first and alone on a connection that says no size, and
    /// answered there in a last line. Only a holder whose record's
    /// `honours` names it is sent it.
    Freeze,
}

const TYPED: u8 = 0;
const SIZE: u8 = 1;
const WINDOW: u8 = 2;
const VIEWERS: u8 = 3;
const FREEZE: u8 = 4;

impl Said {
    /// The frame this is sent as: a tag, a length of two bytes, and what
    /// it carries. Bytes typed past a frame's length go in several.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut frames = Vec::new();
        match self {
            Self::Typed(bytes) => {
                for piece in bytes.chunks(usize::from(u16::MAX)) {
                    frames.push(TYPED);
                    frames.extend_from_slice(&length(piece).to_be_bytes());
                    frames.extend_from_slice(piece);
                }
            }
            Self::Size(size) => {
                frames.push(SIZE);
                frames.extend_from_slice(&4u16.to_be_bytes());
                frames.extend_from_slice(&size.rows.to_be_bytes());
                frames.extend_from_slice(&size.cols.to_be_bytes());
            }
            Self::Window(window) => {
                // A window is a few short names, far under a frame's length.
                let body = serde_json::to_vec(window).unwrap_or_default();
                frames.push(WINDOW);
                frames.extend_from_slice(&length(&body).to_be_bytes());
                frames.extend_from_slice(&body);
            }
            Self::Viewers(names) => {
                // As the viewer's own variable has them, a comma between:
                // eight names of 32 bytes at most, far under a frame's length.
                let body = names.join(",").into_bytes();
                frames.push(VIEWERS);
                frames.extend_from_slice(&length(&body).to_be_bytes());
                frames.extend_from_slice(&body);
            }
            Self::Freeze => frames.extend_from_slice(&[FREEZE, 0, 0]),
        }
        frames
    }

    /// The next frame from `reading`, or nothing once it has closed.
    /// Names that break the shape a viewer's list has are read as none
    /// said ([`viewer::named`]), not as an error: the terminal that
    /// said them is served all the same, and no name of a list its
    /// viewer got wrong is kept.
    pub async fn read(reading: &mut (impl AsyncRead + Unpin)) -> io::Result<Option<Self>> {
        let mut head = [0u8; 3];
        match reading.read_exact(&mut head).await {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(error) => return Err(error),
        }
        let mut body = vec![0u8; usize::from(u16::from_be_bytes([head[1], head[2]]))];
        reading.read_exact(&mut body).await?;
        match (head[0], body.as_slice()) {
            (TYPED, _) => Ok(Some(Self::Typed(body))),
            (SIZE, [r0, r1, c0, c1]) => Ok(Some(Self::Size(Size {
                rows: u16::from_be_bytes([*r0, *r1]),
                cols: u16::from_be_bytes([*c0, *c1]),
            }))),
            (WINDOW, _) => serde_json::from_slice(&body)
                .map(|window| Some(Self::Window(window)))
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
            (VIEWERS, _) => {
                let names = viewer::named(Some(OsStr::from_bytes(&body)));
                Ok(Some(Self::Viewers(names.unwrap_or_default())))
            }
            (FREEZE, []) => Ok(Some(Self::Freeze)),
            (tag, _) => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("a terminal sent a frame this holder doesn't know, tagged {tag}"),
            )),
        }
    }
}

fn length(piece: &[u8]) -> u16 {
    u16::try_from(piece.len()).unwrap_or(u16::MAX)
}
