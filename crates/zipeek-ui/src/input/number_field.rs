use super::FieldStyle;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::attributes::DataAttributes;

/// A non-negative integer interval whose reachable values are anchored at `min`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntegerRange {
    min: u64,
    max: u64,
    step: u64,
}

impl IntegerRange {
    pub fn new(min: u64, max: u64, step: u64) -> Self {
        let step = step.max(1);
        let max = min + (max.max(min) - min) / step * step;
        Self { min, max, step }
    }

    pub fn min(self) -> u64 { self.min }
    pub fn max(self) -> u64 { self.max }
    pub fn step(self) -> u64 { self.step }

    pub fn accepts(self, value: u64) -> bool {
        (self.min..=self.max).contains(&value) && (value - self.min) % self.step == 0
    }

    pub fn normalize(self, value: u64) -> u64 {
        let offset = value.clamp(self.min, self.max) - self.min;
        let remainder = offset % self.step;
        let steps = offset / self.step + u64::from(remainder >= self.step - remainder);
        self.min + steps.min((self.max - self.min) / self.step) * self.step
    }

    fn parse(self, text: &str) -> Option<u64> {
        text.parse().ok().filter(|value| self.accepts(*value))
    }

    fn parse_normalized(self, text: &str) -> Option<u64> {
        // Negative values are clamped for a slider's exact editor, not for
        // ordinary validation. Parse as i128 to cover the whole u64 domain.
        let value = text.parse::<i128>().ok()?;
        Some(self.normalize(value.clamp(i128::from(self.min), i128::from(self.max)) as u64))
    }
}

impl Default for IntegerRange {
    fn default() -> Self { Self::new(0, u64::from(u32::MAX), 1) }
}

/// A field either commits a valid integer on change, or publishes a validated
/// draft on each edit. Live invalid/empty drafts publish None, never the old value.
#[derive(Clone, PartialEq)]
pub enum NumberUpdate {
    Commit(Callback<u64>),
    Live(Callback<Option<u64>>),
}

#[derive(Clone, PartialEq)]
struct EditDraft {
    text: String,
    expected: Option<u64>,
    range: IntegerRange,
}

#[derive(Properties, PartialEq)]
pub struct NumberFieldProps {
    pub value: Option<u64>,
    pub update: NumberUpdate,
    #[prop_or_default]
    pub range: IntegerRange,
    /// The exact editor paired with a slider snaps/clamps instead of rejecting.
    #[prop_or_default]
    pub normalize: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(NumberField)]
pub fn number_field(props: &NumberFieldProps) -> Html {
    let edit = use_state_eq(|| None::<EditDraft>);
    let input = use_node_ref();
    let range = props.range;
    let value = props.value;
    let live = matches!(&props.update, NumberUpdate::Live(_));
    let normalize = props.normalize && !live;
    let committed = value.map(|value| value.to_string()).unwrap_or_default();
    let text = edit.as_ref().filter(|draft| draft.expected == value && draft.range == range && !props.disabled)
        .map(|draft| draft.text.clone()).unwrap_or_else(|| committed.clone());
    let invalid = range.parse(&text).is_none() && (edit.is_some() || value.is_some());
    {
        let edit = edit.clone();
        use_effect_with((value, range, props.disabled), move |(value, range, disabled)| {
            if edit.as_ref().is_some_and(|draft| draft.expected != *value || draft.range != *range || *disabled) {
                edit.set(None);
            }
        });
    }
    let oninput = {
        let edit = edit.clone();
        let update = props.update.clone();
        let disabled = props.disabled;
        Callback::from(move |event: InputEvent| {
            if disabled { return; }
            let Some(input) = event.target_dyn_into::<HtmlInputElement>() else { return; };
            let text = input.value();
            let parsed = range.parse(&text);
            let expected = if matches!(&update, NumberUpdate::Live(_)) { parsed } else { value };
            edit.set(Some(EditDraft { text, expected, range }));
            if let NumberUpdate::Live(on_edit) = &update {
                if parsed != value { on_edit.emit(parsed); }
            }
        })
    };
    let onchange = {
        let edit = edit.clone();
        let update = props.update.clone();
        let committed = committed.clone();
        let disabled = props.disabled;
        Callback::from(move |event: Event| {
            if disabled { return; }
            let NumberUpdate::Commit(on_change) = &update else { return; };
            let Some(input) = event.target_dyn_into::<HtmlInputElement>() else { return; };
            let next = if normalize { range.parse_normalized(&input.value()) } else { range.parse(&input.value()) };
            input.set_value(&committed);
            edit.set(None);
            if let Some(next) = next.filter(|next| Some(*next) != value) {
                on_change.emit(next);
            }
        })
    };
    let onblur = {
        let edit = edit.clone();
        Callback::from(move |_: FocusEvent| {
            if !live { edit.set(None); }
        })
    };
    let onkeydown = {
        let edit = edit.clone();
        let input = input.clone();
        Callback::from(move |event: KeyboardEvent| {
            if live || event.is_composing() || event.key_code() == 229 { return; }
            match event.key().as_str() {
                "Escape" => {
                    event.prevent_default();
                    if let Some(input) = input.cast::<HtmlInputElement>() { input.set_value(&committed); }
                    edit.set(None);
                }
                "Enter" => {
                    // Blur invokes the native change event once; no second commit callback.
                    event.prevent_default();
                    if let Some(input) = input.cast::<HtmlInputElement>() { let _ = input.blur(); }
                }
                _ => {}
            }
        })
    };
    props.data.apply(html! {
        <input ref={input} type="number" data-ui="number-field" data-part="input"
            data-state={if live { "live" } else if edit.is_some() { "editing" } else { "committed" }}
            data-invalid={invalid.to_string()} aria-invalid={invalid.to_string()}
            data-disabled={props.disabled.to_string()} class={classes!(props.style.class(), props.class.clone())}
            value={text} min={range.min().to_string()} max={range.max().to_string()} step={range.step().to_string()}
            aria-label={props.label.clone()} id={props.id.clone()} inputmode="numeric"
            placeholder={props.placeholder.clone()} disabled={props.disabled}
            {oninput} {onchange} {onblur} {onkeydown} />
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_is_anchored_and_nearest_step_is_bounded() {
        let range = IntegerRange::new(3, 28, 10);
        assert_eq!(range.max(), 23);
        assert_eq!(range.normalize(27), 23);
        assert_eq!(range.normalize(7), 3);
        assert_eq!(range.normalize(8), 13);
        assert_eq!(range.normalize(0), 3);
        assert_eq!(range.parse("13"), Some(13));
        assert_eq!(range.parse("14"), None);
        assert_eq!(range.parse_normalized("-8"), Some(3));
        assert_eq!(range.parse_normalized("28"), Some(23));
        assert_eq!(range.parse(""), None);
        assert_eq!(range.parse_normalized("abc"), None);
    }

    #[test]
    fn singleton_and_large_ranges_do_not_overflow() {
        let singleton = IntegerRange::new(10, 5, 0);
        assert_eq!(singleton.normalize(30), 10);
        assert!(singleton.accepts(10));
        assert_eq!(IntegerRange::new(0, u64::MAX, 2).normalize(u64::MAX), u64::MAX - 1);
        assert_eq!(IntegerRange::new(0, u64::MAX, 1).normalize(u64::MAX), u64::MAX);
    }
}
