use yew::Callback;

#[derive(Clone, PartialEq, Eq)]
pub enum AudioCommand {
    Play { hanzi: String, reading: String },
    Stop,
}

#[derive(Clone, PartialEq)]
pub struct LeavePrompt {
    pub on_cancel: Callback<()>,
    pub on_confirm: Callback<()>,
}
