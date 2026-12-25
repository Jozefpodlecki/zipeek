use std::rc::Rc;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::HistoryView;
use zipeek_ui::layout::PanelStyle;

use super::history::JobList;
use super::diagnostic_info::DiagnosticInfo;

#[derive(Clone, PartialEq, Eq)]
pub struct DiagnosticIssue {
    pub code: &'static str,
    pub title: &'static str,
    pub details: String,
    pub notify: bool,
}

impl DiagnosticIssue {
    pub fn new(code: &'static str, title: &'static str, details: String) -> Self {
        Self {
            code,
            title,
            details,
            notify: true,
        }
    }

    pub fn inline(mut self) -> Self {
        self.notify = false;
        self
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ActionIssues(Vec<DiagnosticIssue>);

impl ActionIssues {
    pub fn items(&self) -> &[DiagnosticIssue] {
        &self.0
    }
}

pub enum ActionIssueUpdate {
    Record(DiagnosticIssue),
    Clear(&'static str),
}

impl Reducible for ActionIssues {
    type Action = ActionIssueUpdate;

    fn reduce(self: Rc<Self>, update: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match update {
            ActionIssueUpdate::Record(issue) => {
                next.0.retain(|previous| previous.code != issue.code);
                next.0.insert(0, issue);
                next.0.truncate(12);
            }
            ActionIssueUpdate::Clear(code) => next.0.retain(|issue| issue.code != code),
        }
        Rc::new(next)
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub issues: Vec<DiagnosticIssue>,
    pub active: bool,
    pub live: bool,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(ErrorsPanel)]
pub fn errors_panel(props: &Props) -> Html {
    html! {
        <div class="space-y-3">
            if !props.issues.is_empty() {
                <section class={PanelStyle::Standard.class()}>
                    <h4 class="font-medium">{"Diagnostics"}</h4>
                    <div class="divide-y divide-line">
                        {for props.issues.iter().map(|issue| {
                            html! {
                                <div class="flex items-center gap-3 py-2">
                                    <Icon
                                        data={IconData::LUCIDE_ALERT_TRIANGLE}
                                        width="16"
                                        height="16"
                                        class="shrink-0 text-danger"
                                    />
                                    <div class="min-w-0 flex-1 text-sm">
                                        <p class="font-medium">{issue.title}</p>
                                        <p class="break-words text-sm text-muted">{&issue.details}</p>
                                    </div>
                                    <DiagnosticInfo
                                        code={issue.code}
                                        details={issue.details.clone()}
                                    />
                                </div>
                            }
                        })}
                    </div>
                </section>
            }
            <JobList
                view={HistoryView::Errors}
                active={props.active}
                live={props.live}
                on_error={props.on_error.clone()}
            />
        </div>
    }
}
