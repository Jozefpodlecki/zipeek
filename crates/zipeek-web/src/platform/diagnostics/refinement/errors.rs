use std::rc::Rc;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::HistoryView;
use zipeek_ui::button::Button;
use zipeek_ui::layout::PanelStyle;

use super::{BUTTON, history::JobList};
use crate::shared::ui::{Drawer, InlineError};

#[derive(Clone, PartialEq, Eq)]
pub struct DiagnosticIssue {
    pub code: &'static str,
    pub title: &'static str,
    pub details: String,
}

impl DiagnosticIssue {
    pub fn new(code: &'static str, title: &'static str, details: String) -> Self {
        Self {
            code,
            title,
            details,
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ActionIssues(Vec<DiagnosticIssue>);

impl ActionIssues {
    pub fn items(&self) -> &[DiagnosticIssue] {
        &self.0
    }
}

impl Reducible for ActionIssues {
    type Action = DiagnosticIssue;

    fn reduce(self: Rc<Self>, issue: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        next.0.retain(|previous| previous.code != issue.code);
        next.0.insert(0, issue);
        next.0.truncate(12);
        Rc::new(next)
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub issues: Vec<DiagnosticIssue>,
    pub active: bool,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(ErrorsPanel)]
pub fn errors_panel(props: &Props) -> Html {
    let selected = use_state_eq(|| None::<DiagnosticIssue>);
    let close = {
        let selected = selected.clone();
        Callback::from(move |_: ()| selected.set(None))
    };
    html! {
        <div class="space-y-3">
            if !props.issues.is_empty() {
                <section class={PanelStyle::Standard.class()}>
                    <h4 class="font-medium">{"Diagnostics"}</h4>
                    <div class="divide-y divide-line">
                        {for props.issues.iter().map(|issue| {
                            let selected = selected.clone();
                            let value = issue.clone();
                            let open = Callback::from(move |_: MouseEvent| selected.set(Some(value.clone())));
                            html! {
                                <div class="flex items-center gap-3 py-2">
                                    <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="16" height="16" class="shrink-0 text-danger" />
                                    <div class="min-w-0 flex-1 text-sm">
                                        <p class="font-medium">{issue.title}</p>
                                        <p class="line-clamp-1 break-all text-xs text-muted">{&issue.details}</p>
                                    </div>
                                    <Button class={BUTTON} title="View error details" on_click={open}>{"Details"}</Button>
                                </div>
                            }
                        })}
                    </div>
                </section>
            }
            <JobList view={HistoryView::Errors} active={props.active} on_error={props.on_error.clone()} />
            if props.active {
                if let Some(issue) = &*selected {
                    <Drawer title={issue.title} on_close={close}>
                        <InlineError message={issue.title} code={issue.code} details={issue.details.clone()} />
                    </Drawer>
                }
            }
        </div>
    }
}
