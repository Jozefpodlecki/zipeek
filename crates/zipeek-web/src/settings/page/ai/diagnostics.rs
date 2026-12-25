use super::state::AiSettingsState;
use yew::prelude::*;
use zipeek_ui::feedback::*;
use zipeek_ui::typography::Typography;

pub fn status(state: &AiSettingsState) -> Html {
    if state.message.is_empty() || state.test_busy() {
        return Html::default();
    }
    let failed = state.test_ok == Some(false);
    html! {
        <div
            class="mt-3"
            data-ai-diagnostic-status=""
        >
            <StatusNotice
                kind={if failed { StatusKind::Error } else { StatusKind::Information }}
                message={state.message.clone()}
            />
        </div>
    }
}

pub fn trace(state: &AiSettingsState) -> Html {
    let ai_trace = &state.trace;
    if let Some(trace) = &*ai_trace {
        html! {
            <details
                data-ai-connection-trace=""
                class="rounded-xl border border-line bg-raised p-4 text-sm"
            >
                <summary
                    class="cursor-theme-pointer font-semibold"
                >
                    {"Inspect diagnostic request and response"}
                </summary>
                <p
                    class="mt-3 text-xs text-muted"
                >
                    {"Sent to the selected model. The API key and Authorization header are never included here."}
                </p>
                <p
                    class="mt-2 font-semibold"
                >
                    {format!("Model: {}", trace.model)}
                </p>
                {for trace.messages.iter().map(|message| html! {
                    <div
                        class="mt-2"
                    >
                        <p
                            class="text-xs font-semibold text-muted"
                        >
                        {&message.role}
                        </p><pre
                            class="whitespace-pre-wrap break-words text-xs"
                        >
                            {&message.content}
                        </pre>
                        </div>
                })}
                <p
                    class="mt-3 text-xs font-semibold text-muted"
                >
                    {"Model reply"}
                </p>
                <pre
                    class="whitespace-pre-wrap break-words text-xs"
                >
                    {&trace.reply}
                </pre>
                {if trace.truncated {html! {
                    <p
                        class={Typography::Caption.class()}
                    >
                        {"Reply truncated to 600 characters."}
                    </p>}} else {Html::default()}}
            </details>
        }
    } else {
        Html::default()
    }
}
