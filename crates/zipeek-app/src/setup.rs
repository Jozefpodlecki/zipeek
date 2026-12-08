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
    app.manage(NativeDatabase::new(app.handle())?);
    app.manage(NativeAi::new());
    #[cfg(debug_assertions)]
    {
        use crate::services::{
            lexical_sources::NativeLexicalSources, refinement::NativeRefinement,
        };
        let sources = NativeLexicalSources::new(app.handle());
        sources.start_optional_indexing();
        app.manage(NativeRefinement::new(
            app.state::<NativeDatabase>().inner().clone(),
            sources.clone(),
            app.state::<NativeAi>().refinement_gate(),
        ));
        app.manage(sources);
    }
    app.manage(NativeImage::new());
    app.manage(NativeSpeech::new());
    Ok(())
}
