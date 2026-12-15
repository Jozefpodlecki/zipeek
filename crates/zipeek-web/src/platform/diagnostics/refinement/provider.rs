use super::{
    controller::{WorkerCommand, WorkerView, use_worker_controller},
    errors::{ActionIssueUpdate, ActionIssues, DiagnosticIssue},
    report::RefinementExecutionReport,
    snapshots::{RefinementSnapshots, use_refinement_snapshots},
    widget::RefinementProgressWidget,
};
use crate::platform::service_hooks::{use_is_desktop, use_refinement_service};
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use yew::prelude::*;
use zipeek_db::refinement::{QueueStatus, WorkerConfig};
use zipeek_services::refinement::SourceStatus;

#[derive(Clone, PartialEq)]
pub struct RefinementTaskContext {
    view: WorkerView,
    snapshots: RefinementSnapshots,
    issues: ActionIssues,
    report_open: bool,
    request: Callback<WorkerCommand>,
    set_page_visible: Callback<bool>,
    open_report: Callback<()>,
    report_error: Callback<DiagnosticIssue>,
    clear_issue: Callback<&'static str>,
}

impl RefinementTaskContext {
    pub fn view(&self) -> &WorkerView {
        &self.view
    }

    pub fn queue(&self) -> Option<&QueueStatus> {
        self.snapshots.queue.value()
    }

    pub fn queue_error(&self) -> Option<&String> {
        self.snapshots.queue.error()
    }

    pub fn source(&self) -> Option<&SourceStatus> {
        self.snapshots.source.value()
    }

    pub fn source_error(&self) -> Option<&String> {
        self.snapshots.source.error()
    }

    pub fn issues(&self) -> &[DiagnosticIssue] {
        self.issues.items()
    }

    pub fn report_open(&self) -> bool {
        self.report_open
    }

    pub fn start(&self, config: WorkerConfig) {
        self.request.emit(WorkerCommand::Start(config));
    }

    pub fn stop(&self) {
        self.request.emit(WorkerCommand::Stop);
    }

    pub fn set_page_visible(&self, visible: bool) {
        self.set_page_visible.emit(visible);
    }

    pub fn open_report(&self) {
        self.open_report.emit(());
    }

    pub fn error_callback(&self) -> Callback<DiagnosticIssue> {
        self.report_error.clone()
    }

    pub fn clear_issue_callback(&self) -> Callback<&'static str> {
        self.clear_issue.clone()
    }
}

#[hook]
pub fn use_refinement_task() -> RefinementTaskContext {
    use_context::<RefinementTaskContext>().expect("Desktop refinement task provider is required")
}

#[derive(Properties, PartialEq)]
pub struct RefinementTaskProviderProps {
    pub children: Children,
}

#[function_component(RefinementTaskProvider)]
pub fn refinement_task_provider(props: &RefinementTaskProviderProps) -> Html {
    let desktop = use_is_desktop();
    if desktop {
        html! {
            <DesktopRefinementTaskProvider>
                {for props.children.iter()}
            </DesktopRefinementTaskProvider>
        }
    } else {
        html! { <>{for props.children.iter()}</> }
    }
}

#[function_component(DesktopRefinementTaskProvider)]
fn desktop_refinement_task_provider(props: &RefinementTaskProviderProps) -> Html {
    let service = use_refinement_service();
    let controller = use_worker_controller(service.clone());
    let page_visible = use_state_eq(|| false);
    let report_open = use_state_eq(|| false);
    let terminal_visible = use_state_eq(|| false);
    let minimized = use_state_eq(|| false);
    let issues = use_reducer_eq(ActionIssues::default);
    let notifications = use_notification_service();
    let live = controller.view.active() || controller.view.pending.is_some();
    let snapshots = use_refinement_snapshots(
        service,
        *page_visible || *report_open || live,
        *page_visible || *report_open,
    );
    {
        let terminal_visible = terminal_visible.clone();
        let minimized = minimized.clone();
        use_effect_with(live, move |live| {
            if *live {
                terminal_visible.set(true);
                minimized.set(false);
            }
        });
    }
    let set_page_visible = {
        let page_visible = page_visible.clone();
        use_callback((), move |visible, _| page_visible.set(visible))
    };
    let open_report = {
        let report_open = report_open.clone();
        use_callback((), move |(), _| report_open.set(true))
    };
    let close_report = {
        let report_open = report_open.clone();
        use_callback((), move |(), _| report_open.set(false))
    };
    let report_error = {
        let issues = issues.clone();
        Callback::from(move |issue: DiagnosticIssue| {
            if issue.notify {
                notifications.error(issue.title);
            }
            issues.dispatch(ActionIssueUpdate::Record(issue));
        })
    };
    let clear_issue = {
        let issues = issues.clone();
        Callback::from(move |code: &'static str| {
            issues.dispatch(ActionIssueUpdate::Clear(code));
        })
    };
    let on_stop = {
        let request = controller.request.clone();
        Callback::from(move |_: MouseEvent| request.emit(WorkerCommand::Stop))
    };
    let on_minimize = {
        let minimized = minimized.clone();
        Callback::from(move |_: MouseEvent| minimized.set(!*minimized))
    };
    let visible = !*page_visible && (live || *terminal_visible);
    let on_dismiss = Callback::from(move |_: MouseEvent| terminal_visible.set(false));
    let context = RefinementTaskContext {
        view: (*controller.view).clone(),
        snapshots: snapshots.clone(),
        issues: (*issues).clone(),
        report_open: *report_open,
        request: controller.request,
        set_page_visible,
        open_report: open_report.clone(),
        report_error: report_error.clone(),
        clear_issue,
    };
    let queue = snapshots.queue.value().cloned();
    let queue_stale = snapshots.queue.error().is_some();
    let source = snapshots.source.value().filter(|_| snapshots.source.error().is_none()).cloned();
    html! {
        <ContextProvider<RefinementTaskContext> {context}>
            {for props.children.iter()}
            if visible {
                <RefinementProgressWidget
                    view={(*controller.view).clone()}
                    queue={queue.clone()}
                    {queue_stale}
                    minimized={*minimized}
                    {live}
                    on_open={open_report.reform(|_: MouseEvent| ())}
                    on_stop={on_stop.clone()}
                    {on_minimize}
                    {on_dismiss}
                />
            }
            if *report_open {
                <RefinementExecutionReport
                    view={(*controller.view).clone()}
                    {queue}
                    {queue_stale}
                    {source}
                    {on_stop}
                    on_close={close_report}
                    on_error={report_error}
                />
            }
        </ContextProvider<RefinementTaskContext>>
    }
}
