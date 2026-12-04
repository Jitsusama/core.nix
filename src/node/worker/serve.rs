//! One client of the worker socket, from its first line: what it opens
//! with, a presence, a watch or an ask that stands alone, and what
//! answers it.

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;

use super::super::{Shared, write};
use super::{
    Asked, Holdings, Present, Reply, SINCE_AT_MOST, Said, Watch, cells, lend, own, sprout,
};
use crate::store::Store;

/// Serves one client of the worker socket: a presence and what it sends,
/// or a watch, as its first line asks. A client of any account but
/// `uid`'s, or one the kernel won't name, is refused.
pub(in crate::node) async fn serve<S: Store>(
    stream: UnixStream,
    shared: Shared<S>,
    uid: u32,
    holdings: Holdings,
) {
    let cred = stream.peer_cred().ok();
    let (reading, mut writing) = stream.into_split();
    let Some(pid) = cred
        .filter(|cred| cred.uid() == uid)
        .and_then(|cred| cred.pid())
    else {
        let refused: Reply = Err("the worker socket answers only its worker's account".to_owned());
        // A client that hung up already hears nothing either way.
        let _ = write(&mut writing, &refused).await;
        return;
    };
    let mut lines = BufReader::new(reading).lines();
    let Ok(Some(line)) = lines.next_line().await else {
        return;
    };
    match serde_json::from_str::<Asked>(&line) {
        Ok(Asked::Presence { presence }) => {
            let present = Present {
                shared: &shared,
                holdings: &holdings,
                id: holdings.open(pid),
                pid,
            };
            present.keep(presence, lines, writing).await;
        }
        Ok(Asked::Watch {
            session,
            groups,
            since,
            recent,
        }) => {
            let Some(holding) = holdings.held_by(pid, &session) else {
                let refused: Reply = Err(format!(
                    "{session} isn't present through this process, so it watches nothing"
                ));
                let _ = write(&mut writing, &refused).await;
                return;
            };
            let watch = Watch {
                holding,
                pid,
                groups,
                since,
            };
            let recent = recent.unwrap_or(if watch.since.is_some() {
                SINCE_AT_MOST
            } else {
                0
            });
            watch.keep(&shared, &holdings, recent, lines, writing).await;
        }
        Ok(Asked::EndOwn {}) => {
            let its = own::hold_of(&shared.held, pid, &shared.processes);
            let reply = its.as_ref().map(|_| Said::Ending).map_err(Clone::clone);
            if write(&mut writing, &reply).await.is_ok()
                && let Ok(held) = its
            {
                own::end(&shared.held, held).await;
            }
        }
        Ok(Asked::Sprout(asked)) => {
            let reply = sprout::sprout(&shared, pid, &asked)
                .await
                .map(|started| Said::Sprouted {
                    machine: started.machine,
                    held: started.held,
                });
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Cells(named)) => {
            let reply = cells::here(&shared, pid, &named);
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Lend(asked)) => {
            let reply = lend::lend(&shared, pid, &asked).await.map(Said::Started);
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Send { .. } | Asked::End { .. }) => {
            let refused: Reply = Err("a connection opens with a presence or a watch".to_owned());
            let _ = write(&mut writing, &refused).await;
        }
        Err(error) => {
            let refused: Reply = Err(format!("not an ask of the worker socket: {error}"));
            let _ = write(&mut writing, &refused).await;
        }
    }
}
