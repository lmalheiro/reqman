//! Carries requests to the server, and its answers back.
//!
//! Whoever reaches the port can send anything, or nothing for as long as the
//! connection lasts. So a connection brings one request, each part of that has
//! its time and its size, and only so many are open at once: somebody who
//! sends half a request keeps nobody else waiting. One request for each
//! connection also means that a proxy never sends those of two people down
//! the same one, where the end of the first could pass for the second.

// IMP-EDITOR.HTTP-01: satisfy FDS-TENANT.ENTRY-02 step 6: the limits to what a request may take

use http_body_util::{BodyExt, Full, LengthLimitError, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use std::convert::Infallible;
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore};
use tokio::time::{sleep, timeout};

pub type Request = hyper::Request<Incoming>;
pub type Response = hyper::Response<Full<Bytes>>;

/// How many connections are open at a time, well under the files that a
/// system lets a program open. More wait until one of them ends.
const CONNECTIONS: u32 = 512;

/// How many requests are worked on at a time.
const WORKERS: usize = 32;

/// How long the head of a request may take to come, and how large it may be.
const HEAD: Duration = Duration::from_secs(10);
const HEAD_SIZE: usize = 64 * 1024;

/// How long a connection may last, its answer included.
const WHOLE: Duration = Duration::from_secs(5 * 60);

/// How long those at work have to end once the server stops.
const GRACE: Duration = Duration::from_secs(1);

/// Answers the requests that come to a port, until it is told to stop. The
/// port is free again then.
pub fn serve<A>(
    port: TcpListener,
    stop: &Notify,
    answer: impl Fn(Request) -> A + Clone + Send + Sync + 'static,
) -> Result<(), String>
where
    A: Future<Output = Response> + Send + 'static,
{
    let wrong = |e: std::io::Error| format!("cannot listen on this machine: {e}");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(WORKERS)
        .build()
        .map_err(wrong)?;
    let served = runtime.block_on(async {
        // One thread does all the waiting here, so nothing may hold it. That
        // takes the listener itself: on Windows, a copy (`try_clone`) of one
        // that does not block held it, and nobody was ever answered.
        port.set_nonblocking(true).map_err(wrong)?;
        let port = tokio::net::TcpListener::from_std(port).map_err(wrong)?;
        let room = Arc::new(Semaphore::new(CONNECTIONS as usize));
        loop {
            let next = async {
                let place = room.clone().acquire_owned().await.ok();
                (port.accept().await, place)
            };
            tokio::select! {
                () = stop.notified() => break,
                (accepted, place) = next => match accepted {
                    Ok((stream, _)) => drop(tokio::spawn(connection(stream, answer.clone(), place))),
                    // It passes, as when too many files are open.
                    Err(_) => sleep(Duration::from_millis(50)).await,
                },
            }
        }
        // Whoever waits for an answer still has it.
        let _ = timeout(GRACE, room.acquire_many(CONNECTIONS)).await;
        Ok(())
    });
    runtime.shutdown_timeout(GRACE);
    served
}

async fn connection<A>(
    stream: tokio::net::TcpStream,
    answer: impl Fn(Request) -> A,
    _place: Option<OwnedSemaphorePermit>,
) where
    A: Future<Output = Response>,
{
    let service = service_fn(|request| {
        let answer = answer(request);
        async { Ok::<_, Infallible>(answer.await) }
    });
    let served = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEAD)
        .max_buf_size(HEAD_SIZE)
        .keep_alive(false)
        .title_case_headers(true)
        .serve_connection(TokioIo::new(stream), service);
    // A browser that went away needs no answer.
    let _ = timeout(WHOLE, served).await;
}

/// The body of a request, if it is not too large and comes in time. Nothing
/// is set aside for what it only says that it will send.
pub async fn read(body: Incoming, most: usize, within: Duration) -> Result<Bytes, (u16, &'static str)> {
    match timeout(within, Limited::new(body, most).collect()).await {
        Ok(Ok(all)) => Ok(all.to_bytes()),
        Ok(Err(e)) if e.is::<LengthLimitError>() => Err((413, "That is more than the editor takes.")),
        Ok(Err(_)) => Err((400, "The request broke off.")),
        Err(_) => Err((408, "The rest of the request did not come in time.")),
    }
}

/// Lets the body of a request go by that is refused already. The connection
/// would break over it otherwise, and take the answer with it.
pub async fn pass_over(body: Incoming, within: Duration) {
    const MOST: usize = 1024 * 1024;
    let mut body = Limited::new(body, MOST);
    let _ = timeout(within, async { while let Some(Ok(_)) = body.frame().await {} }).await;
}
