#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod local_model;

mod completion;
mod contract_schema;
mod cors;
mod failure;
mod realtime;
mod request;
mod server;
mod tool_output;

pub use server::{AiServer, RunningAiServer};

#[cfg(test)]
mod http_tests;
