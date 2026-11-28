#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod llama_cpp;

mod completion;
mod contract_schema;
mod cors;
mod realtime;
mod request;
mod server;

pub use server::{AiServer, RunningAiServer};

#[cfg(test)]
mod http_tests;
