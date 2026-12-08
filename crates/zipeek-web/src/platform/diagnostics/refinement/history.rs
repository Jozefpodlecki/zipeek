use yew::prelude::*;
use zipeek_db::refinement::RefinementHistory;

pub fn render(history: &RefinementHistory) -> Html {
    html! {
        <div class="space-y-4 text-sm">
            <div class="overflow-x-auto"><table class="w-full text-left"><thead><tr class="border-b border-line"><th class="p-2">{"Target"}</th><th class="p-2">{"State"}</th><th class="p-2">{"Attempts"}</th><th class="p-2">{"Priority"}</th><th class="p-2">{"Error"}</th></tr></thead><tbody>{for history.jobs.iter().map(|job| html! { <tr class="border-b border-line align-top"><td class="p-2">{format!("{} {}", job.target, job.simplified.as_deref().unwrap_or(""))}</td><td class="p-2">{&job.state}</td><td class="p-2">{job.attempts}</td><td class="p-2">{job.priority}</td><td class="p-2 break-words">{job.error.as_deref().unwrap_or("—")}</td></tr> })}</tbody></table></div>
            {if history.jobs.is_empty() { html! { <p class="text-muted">{"No matching jobs"}</p> } } else { Html::default() }}
            {for history.attempts.iter().map(|attempt| html! { <div class="rounded-lg border border-line p-2"><p class="font-medium">{format!("{} · attempt {} · {}", attempt.target, attempt.attempt, attempt.state)}</p><p class="text-muted">{attempt.latency_ms.map(|ms| format!("{ms} ms")).unwrap_or_else(|| "In progress".into())}</p><p>{attempt.error.as_deref().unwrap_or("")}</p></div> })}
            {for history.changes.iter().map(|change| html! { <details class="rounded-lg border border-line p-3"><summary class="cursor-theme-pointer">{format!("Change {} · {} · revision {} → {}", change.id, change.target, change.previous_revision, change.new_revision)}</summary><p class="mt-2 text-muted">{format!("{} · {}", change.attribution.model, change.attribution.contract)}</p><p class="mt-2">{&change.changes.rationale}</p><pre class="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words text-xs">{serde_json::to_string_pretty(&change.changes).unwrap_or_default()}</pre>{for change.attribution.supplementary.iter().map(|evidence| html! { <p class="mt-2 break-words text-xs">{format!("{} · {} · {} · {} records", evidence.provider, evidence.query, evidence.origin, evidence.entry_count)}</p> })}</details> })}
            {for history.events.iter().map(|event| html! { <details class="rounded-lg border border-line p-2"><summary class="cursor-theme-pointer">{format!("{} · {} · {}", event.target, event.attempt, event.stage)}</summary><pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-words text-xs">{&event.payload}</pre></details> })}
        </div>
    }
}
