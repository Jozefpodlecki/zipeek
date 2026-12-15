mod animation;
mod board;
mod canvas;
mod canvas_resize;
mod capture;
mod commands;
mod controller;
mod controls;
mod direction_guide;
mod lifecycle;
mod replay;
mod stroke_progress;
mod training_status;
mod view_state;

pub use animation::*;
pub use board::{WritingBoard, WritingBoardProps};
pub use canvas::{normalized_pointer, paint, use_writing_canvas};
pub use canvas_resize::use_canvas_resize;
pub use capture::{CanvasCapture, CanvasGeometry, CanvasPointerHandlers};
pub use commands::{WritingCommands, use_writing_commands};
pub use controller::WritingState;
pub use controls::{WritingControls, WritingControlsProps};
pub use lifecycle::use_writing_assistance;
pub use replay::{StrokeReplay, StrokeReplayProps};
pub use stroke_progress::{StrokeProgress, StrokeProgressProps};
pub use training_status::{HanziTrainingStatus, HanziTrainingStatusProps};
pub use view_state::WritingViewState;

#[cfg(target_arch = "wasm32")]
mod stroke_preview;
#[cfg(target_arch = "wasm32")]
mod workspace;

#[cfg(target_arch = "wasm32")]
pub use stroke_preview::{HanziStrokePreview, HanziStrokePreviewProps};
#[cfg(target_arch = "wasm32")]
pub use workspace::{HanziWriting, HanziWritingProps};
