# Global header and learning progress

**Approved next design:** [Living Panorama and Knowledge Profile](living-panorama.md) supersedes the visual ribbon concept when implemented. Current implementation described below remains in place until verified replacement.

The responsive Xiangyun ribbon uses a continuous individually composed SVG silhouette and separate internal scrollwork, capped at 900px. The theme-accent fill is horizontally clipped to the measured recognition fraction and animated by an Animato tween that stops on completion and respects reduced motion. The header retains its accessible target control and outside-click/Escape dismissal.

The explicit HSK vocabulary target is persisted in preferences. Statistics and the header consume the same target context; the denominator is dictionary entries in the selected HSK band and the numerator is entries with recognized evidence. This is not overall Mandarin proficiency. With no target, loading, failure or an empty denominator, the ribbon is unscored. Recording consent controls new evidence writes, not reading previously stored evidence. A selected target remains measurable and accessible when recording is disabled.

The separate Practice creature artwork is unchanged. Compiler, query and browser verification remain outstanding.

## Desktop window chrome

The standard desktop shell integrates minimize, maximize/restore and close controls into the existing theme-token header, preserving the cloud target and its interactive behavior. Dedicated noninteractive regions support Tauri window movement and double-click maximization. Browser headers have neither native controls nor drag attributes.

Native decorations remain enabled at startup, during onboarding, documentation, immersive sessions and other views without the standard header. A root-owned controller reconciles header presence with native decorations, serializes control commands, observes resize/focus, and retains temporary fallback controls if an undecorated window outlives the standard header. Close uses the existing graceful native shutdown route. Control errors are exposed separately from window-status errors. Native Windows Snap Layout hover, resize borders, and Linux/macOS window-manager behavior still require desktop acceptance.
