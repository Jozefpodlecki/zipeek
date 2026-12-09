#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod document;
pub mod http;
pub mod static_assets;
pub mod world_artwork;

pub mod microphone;

pub mod pedagogy_worker;

pub mod speech_wav;

pub mod audio;

pub mod local_speech;

pub mod charts;

pub mod ai_configuration;

pub mod text_socket;

pub mod clipboard;

pub mod recognition_workspace;

pub mod recognition_state;

#[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
pub mod release_deterrent;
