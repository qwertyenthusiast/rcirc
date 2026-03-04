use std::sync::{Mutex, atomic::{AtomicU64, Ordering as AtomicOrdering}};
use std::env::args;
use std::io::{self, ErrorKind, Read, Write};
use std::any::Any;
use std::default::Default;
use std::net::{SocketAddr, ToSocketAddrs};

use tokio::net::{TcpStream, tcp::{ReadHalf, WriteHalf}};
use tokio::io::{AsyncWriteExt, Interest};
use tokio::time::interval;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::task::{self, JoinHandle};

use liso::{InputOutput, OutputOnly, Line, Response, Color};

use crate::utils::assemble_message;
use crate::numerics::Numeric;
use crate::irc::MessageSource;
use crate::actions;

use log::{info, warn, error, debug};

use either::Either;

#[derive(Debug)]
pub enum ClientEvent  {
    Connect(String),
    Message(MessageSource, String),
    Disconnect(Either<String, io::Error>), // uhhhhh kick/ban message 
}

#[derive(Debug)]
pub enum ClientActionResponse {
    Numeric(Numeric),
    NetError(io::Error),
    NoConnection,
    Done,
}

pub enum ClientAction {
    Connect(String),
    Message(String),
    Disconnect,
    HangUp, // immediately shutdown TCP connection
}

pub struct ActionRequest {
    pub action: ClientAction,
    pub resp_tx: oneshot::Sender<ClientActionResponse>,
}

pub struct ClientState {
    pub nick: String,
    pub cmd_rx: mpsc::Receiver<ActionRequest>,
    pub event_tx: broadcast::Sender<ClientEvent>,
    pub conn: Option<TcpStream>,
}

pub struct Client {
    task_handle: JoinHandle<!>,
    cmd_tx: mpsc::Sender<ActionRequest>,
}

impl Client {
    pub fn new(event_tx: broadcast::Sender<ClientEvent>) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel(64);
        Self {
            task_handle: task::spawn(Client::task_loop(event_tx, cmd_rx, None)),
            cmd_tx
        }
    }

    pub async fn send_command(&self, action: ClientAction) -> ClientActionResponse {
        let (resp_tx, resp_rx) = oneshot::channel();
        self.cmd_tx.send(ActionRequest { resp_tx, action }).await.unwrap();
        resp_rx.await.unwrap()
    }

    async fn task_loop(event_tx: broadcast::Sender<ClientEvent>, cmd_rx: mpsc::Receiver<ActionRequest>, conn: Option<TcpStream>) -> ! {
        let mut state = ClientState {
            nick: String::with_capacity(64),
            cmd_rx,
            event_tx,
            conn: None,
        };
        let mut buf = [0u8; 8192];

        loop {
            if let Some(conn) = state.conn {
                tokio::select! {
                    cmd = cmd_rx.recv() => {
                        let cmd = cmd.unwrap();
                        match cmd.action {
                            ClientAction::Connect(hostname) => { state.conn = actions::client::connect(&mut state, cmd.resp_tx, &hostname).await },
                            ClientAction::Message(msg) => { }
                        }
                    }
                    ////_ = state.conn.

                }
            } else { // not connected yet
                let Some(cmd) = cmd_rx.recv() {
                    match cmd.action {
                        ClientAction::Connect(hostname) => actions::connect(),
                        _ => cmd.resp_tx.send(ClientActionResponse::NoConnection),
                        
                    }

                    cmd.resp_tx.send(ClientActionResponse::None);
                } else {
                    break
                }
            }
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.task_handle.abort()
    }
}
