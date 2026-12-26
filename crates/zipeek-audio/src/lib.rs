#![cfg(any(target_os = "windows", target_os = "linux", target_os = "macos", target_os = "android"))]

use std::io::Cursor;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use rodio::{Decoder, DeviceSinkBuilder, Player};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("audio output unavailable: {0}")]
    Output(String),
    #[error("audio decoding failed: {0}")]
    Decode(String),
    #[error("audio worker unavailable")]
    WorkerUnavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackStatus {
    Idle,
    Playing,
    Paused,
}

type Reply<T> = Sender<Result<T, AudioError>>;

enum Command {
    Play(Vec<u8>, Reply<()>),
    Stop(Reply<()>),
    Pause(Reply<()>),
    Resume(Reply<()>),
    Status(Reply<PlaybackStatus>),
    Shutdown,
}

pub struct AudioService {
    commands: Sender<Command>,
    worker: Option<JoinHandle<()>>,
}

impl AudioService {
    pub fn new() -> Result<Self, AudioError> {
        let (commands, receiver) = mpsc::channel();
        let (ready, startup) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("zipeek-audio".into())
            .spawn(move || run(receiver, ready))
            .map_err(|error| AudioError::Output(error.to_string()))?;
        match startup.recv() {
            Ok(Ok(())) => Ok(Self { commands, worker: Some(worker) }),
            result => {
                let _ = worker.join();
                Err(match result {
                    Ok(Err(error)) => error,
                    _ => AudioError::WorkerUnavailable,
                })
            }
        }
    }

    pub fn play(&self, bytes: Vec<u8>) -> Result<(), AudioError> {
        self.request(|reply| Command::Play(bytes, reply))
    }

    pub fn stop(&self) -> Result<(), AudioError> {
        self.request(Command::Stop)
    }

    pub fn pause(&self) -> Result<(), AudioError> {
        self.request(Command::Pause)
    }

    pub fn resume(&self) -> Result<(), AudioError> {
        self.request(Command::Resume)
    }

    pub fn status(&self) -> Result<PlaybackStatus, AudioError> {
        self.request(Command::Status)
    }

    fn request<T>(&self, command: impl FnOnce(Reply<T>) -> Command) -> Result<T, AudioError> {
        let (reply, response) = mpsc::channel();
        self.commands.send(command(reply)).map_err(|_| AudioError::WorkerUnavailable)?;
        response.recv().map_err(|_| AudioError::WorkerUnavailable)?
    }
}

impl Drop for AudioService {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(commands: Receiver<Command>, ready: Reply<()>) {
    let stream = match DeviceSinkBuilder::open_default_sink() {
        Ok(stream) => stream,
        Err(error) => {
            let _ = ready.send(Err(AudioError::Output(error.to_string())));
            return;
        }
    };
    if ready.send(Ok(())).is_err() {
        return;
    }
    let mut sink: Option<Player> = None;
    while let Ok(command) = commands.recv() {
        match command {
            Command::Play(bytes, reply) => {
                let result = Decoder::try_from(Cursor::new(bytes))
                    .map_err(|error| AudioError::Decode(error.to_string()))
                    .map(|source| {
                        if let Some(previous) = sink.take() {
                            previous.stop();
                        }
                        let next = Player::connect_new(stream.mixer());
                        next.append(source);
                        sink = Some(next);
                    });
                let _ = reply.send(result);
            }
            Command::Stop(reply) => {
                if let Some(previous) = sink.take() {
                    previous.stop();
                }
                let _ = reply.send(Ok(()));
            }
            Command::Pause(reply) => {
                if let Some(current) = &sink {
                    current.pause();
                }
                let _ = reply.send(Ok(()));
            }
            Command::Resume(reply) => {
                if let Some(current) = &sink {
                    current.play();
                }
                let _ = reply.send(Ok(()));
            }
            Command::Status(reply) => {
                let status = match &sink {
                    Some(current) if !current.empty() && current.is_paused() => PlaybackStatus::Paused,
                    Some(current) if !current.empty() => PlaybackStatus::Playing,
                    _ => PlaybackStatus::Idle,
                };
                let _ = reply.send(Ok(status));
            }
            Command::Shutdown => break,
        }
    }
}
