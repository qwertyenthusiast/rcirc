use std::io;
use std::fmt::Display;

use tokio::net::{TcpStream, ToSocketAddrs};
use tokio::sync::{broadcast, oneshot};

use crate::client::{ClientEvent, ClientActionResponse, ClientState};
use crate::irc::MessageSource;

type ResponseCh = oneshot::Sender<ClientActionResponse>;

// TODO: maybe make a trait for this?

#[inline]
pub async fn connect<T: ToSocketAddrs + Display>(state: &mut ClientState, resp_tx: ResponseCh, hostname: &T) -> Option<TcpStream> {
    let attempt = TcpStream::connect(hostname).await;
    
    if attempt.is_err() {
        resp_tx.send(ClientActionResponse::NetError(attempt.unwrap_err())).unwrap();
        return None
    }

    state.event_tx.send(ClientEvent::Connect(format!("{}", hostname))).unwrap();
    resp_tx.send(ClientActionResponse::Done);
    attempt.ok()
}

// TODO: add message source later
pub async fn message(state: &mut ClientState, resp_tx: ResponseCh, message: &str)  {

}
