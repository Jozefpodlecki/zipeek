use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::contracts::AudioCommand;
use super::super::round::Candidate;

#[derive(Properties, PartialEq)]
pub struct InspectorProps {
    pub candidate: Option<Candidate>,
    pub on_audio: Callback<AudioCommand>,
    pub disabled: bool,
}

fn meanings(text: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let mut start = 0;
    let mut result = Vec::new();
    for (index, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '（' => depth += 1,
            ')' | ']' | '）' => depth = depth.saturating_sub(1),
            ';' | '；' | '|' if depth == 0 => {
                result.push(text[start..index].trim());
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    result.push(text[start..].trim());
    result.retain(|value| !value.is_empty());
    result
}

#[function_component(Inspector)]
pub fn inspector(props: &InspectorProps) -> Html {
    let content = if let Some(candidate) = &props.candidate {
        let word = candidate.association;
        let reading = candidate.reading.clone();
        let audio = props.on_audio.clone();
        let onclick = Callback::from(move |_: MouseEvent| {
            audio.emit(AudioCommand::Play {
                hanzi: word.hanzi.to_owned(),
                reading: reading.clone(),
            });
        });
        let meaning = candidate
            .dictionary
            .as_ref()
            .and_then(|word| word.english.as_deref())
            .filter(|meaning| !meaning.trim().is_empty())
            .unwrap_or(word.gloss);
        html! {
            <div class="space-y-3" data-icon-pairs-inspected={word.hanzi}>
                <div class="flex items-center gap-2">
                    <span class="min-w-0 flex-1 break-words text-2xl font-semibold" lang="zh-Hans">{word.hanzi}</span>
                    <button type="button" aria-label="Play pronunciation" title="Play pronunciation"
                        class="grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        disabled={props.disabled} {onclick}>
                        <Icon data={IconData::LUCIDE_VOLUME_2} width="20px" height="20px" />
                    </button>
                </div>
                <div class="text-sm text-muted" lang="zh-Latn-pinyin">{&candidate.reading}</div>
                if let Some(entry) = &candidate.dictionary {
                    <div class="flex flex-wrap gap-1">
                        {for entry.part_of_speech.iter().map(|part| html! {
                            <span class="rounded border border-line px-1.5 py-0.5 text-xs capitalize text-muted">{part.as_str().replace('_', " ")}</span>
                        })}
                    </div>
                }
                <ul class="list-disc space-y-1 break-words pl-4 text-sm" lang="en">
                    {for meanings(meaning).into_iter().map(|meaning| html! { <li>{meaning}</li> })}
                </ul>
            </div>
        }
    } else {
        html! {
            <div class="grid h-full place-items-center text-muted" aria-label="Match a pair to review its vocabulary">
                <Icon data={IconData::LUCIDE_BOOK_OPEN} width="32px" height="32px" />
            </div>
        }
    };
    html! {
        <aside data-icon-pairs-inspector="" aria-label="Matched vocabulary" class="h-48 min-w-0 overflow-y-auto rounded-xl border border-line bg-surface p-3 lg:h-80">
            {content}
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::meanings;

    #[test]
    fn glosses_preserve_parenthetical_content() {
        assert_eq!(
            meanings("one (a; b); two； three"),
            vec!["one (a; b)", "two", "three"]
        );
    }
}
