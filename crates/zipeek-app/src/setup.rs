use std::error::Error as StdError;
use tauri::{App, Manager};

use crate::database::NativeDatabase;
use crate::multiplayer::NativeMultiplayer;
use crate::services::{NativeServices, ai::NativeAi, image::NativeImage, speech::NativeSpeech};

pub fn setup(app: &mut App) -> Result<(), Box<dyn StdError>> {
    app.manage(crate::downloads::NativeDownloads::new(app.handle())?);
    app.manage(crate::updates::NativeUpdates::new(app.handle()));
    app.manage(NativeServices::new());
    app.manage(NativeMultiplayer::default());
    app.manage(NativeDatabase::new(app.handle()));
    app.manage(NativeAi::new());
    app.manage(NativeImage::new());
    app.manage(NativeSpeech::new());
    Ok(())
}
