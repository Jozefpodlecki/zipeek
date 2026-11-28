use tauri::{App, Manager};

use crate::database::NativeDatabase;
use crate::services::{NativeServices, ai::NativeAi, image::NativeImage, speech::NativeSpeech};

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(NativeServices::new());
    app.manage(NativeDatabase::new(&app.handle()));
    app.manage(NativeAi::new());
    app.manage(NativeImage::new());
    app.manage(NativeSpeech::new());
    Ok(())
}
