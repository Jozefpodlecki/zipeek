use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, PartialEq)]
pub enum Feedback {
    Healthy(String),
    Saved,
    Reset,
    Failure(String),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ImageTask {
    #[default]
    Idle,
    Checking,
    Generating,
}

#[derive(Clone, PartialEq)]
pub struct ImageServerState {
    pub(super) url: String,
    pub(super) saved_url: String,
    pub(super) task: ImageTask,
    pub(super) feedback: Option<Feedback>,
    pub(super) preview: Option<String>,
}

impl ImageServerState {
    pub(super) fn new(url: String) -> Self {
        Self {
            saved_url: url.clone(),
            url,
            task: ImageTask::Idle,
            feedback: None,
            preview: None,
        }
    }
}

pub enum ImageServerAction {
    UrlChanged(String),
    CancelPending,
    Started(ImageTask),
    Healthy(Result<String, String>),
    Generated(Result<String, String>),
    Saved(String),
    Reset(String),
    Failed(String),
}

impl Reducible for ImageServerState {
    type Action = ImageServerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ImageServerAction::UrlChanged(url) => {
                next.url = url;
                next.task = ImageTask::Idle;
                next.feedback = None;
                next.preview = None;
            }
            ImageServerAction::CancelPending => {
                next.task = ImageTask::Idle;
                next.feedback = None;
                next.preview = None;
            }
            ImageServerAction::Started(task) => {
                next.task = task;
                next.feedback = None;
                if task == ImageTask::Generating {
                    next.preview = None;
                }
            }
            ImageServerAction::Healthy(result) => {
                next.task = ImageTask::Idle;
                next.feedback = Some(match result {
                    Ok(message) => Feedback::Healthy(message),
                    Err(error) => Feedback::Failure(error),
                });
            }
            ImageServerAction::Generated(result) => {
                next.task = ImageTask::Idle;
                match result {
                    Ok(url) => next.preview = Some(url),
                    Err(error) => next.feedback = Some(Feedback::Failure(error)),
                }
            }
            ImageServerAction::Saved(url) => {
                next.saved_url = url.clone();
                next.url = url;
                next.task = ImageTask::Idle;
                next.feedback = Some(Feedback::Saved);
            }
            ImageServerAction::Reset(url) => {
                next.saved_url = url.clone();
                next.url = url;
                next.feedback = Some(Feedback::Reset);
            }
            ImageServerAction::Failed(error) => {
                next.feedback = Some(Feedback::Failure(error));
            }
        }
        Rc::new(next)
    }
}
