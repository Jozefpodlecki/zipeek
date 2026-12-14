use super::super::{OptionDirection, wrapped_option};
use yew::AttrValue;
use yew_icons::IconData;

#[derive(Clone, PartialEq)]
pub struct SelectOption {
    pub value: AttrValue,
    pub label: AttrValue,
    pub description: Option<AttrValue>,
    pub group: Option<AttrValue>,
    pub icon: Option<IconData>,
    pub trailing_icon: Option<IconData>,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl ToString, label: impl ToString) -> Self {
        Self {
            value: value.to_string().into(),
            label: label.to_string().into(),
            description: None,
            group: None,
            icon: None,
            trailing_icon: None,
            disabled: false,
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        self.label.to_lowercase().contains(query)
            || self.value.to_lowercase().contains(query)
            || self.description.as_ref().is_some_and(|text| text.to_lowercase().contains(query))
    }
}

pub fn first_enabled(options: &[SelectOption]) -> Option<AttrValue> {
    options.iter().find(|option| !option.disabled).map(|option| option.value.clone())
}

pub fn last_enabled(options: &[SelectOption]) -> Option<AttrValue> {
    options.iter().rev().find(|option| !option.disabled).map(|option| option.value.clone())
}

pub fn next_enabled(
    options: &[SelectOption],
    current: Option<&AttrValue>,
    direction: OptionDirection,
) -> Option<AttrValue> {
    let index = current.and_then(|value| options.iter().position(|option| &option.value == value));
    let Some(mut index) = index else {
        return match direction {
            OptionDirection::Next => first_enabled(options),
            OptionDirection::Previous => last_enabled(options),
        };
    };
    for _ in 0..options.len() {
        index = wrapped_option(index, options.len(), direction)?;
        if !options[index].disabled {
            return Some(options[index].value.clone());
        }
    }
    None
}

pub fn prefix_match(
    options: &[SelectOption],
    current: Option<&AttrValue>,
    prefix: &str,
    cycle: bool,
) -> Option<AttrValue> {
    let index = current.and_then(|value| options.iter().position(|option| &option.value == value));
    let start = index.map_or(0, |index| index + usize::from(cycle));
    (0..options.len())
        .map(|offset| &options[(start + offset) % options.len()])
        .find(|option| !option.disabled && option.label.to_lowercase().starts_with(prefix))
        .map(|option| option.value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Vec<SelectOption> {
        vec![
            SelectOption::new("a", "Alpha"),
            SelectOption { disabled: true, ..SelectOption::new("b", "Beta") },
            SelectOption::new("c", "Amber"),
        ]
    }

    #[test]
    fn navigation_skips_disabled_and_wraps() {
        let options = options();
        let a = AttrValue::from("a");
        let c = AttrValue::from("c");
        assert_eq!(next_enabled(&options, Some(&a), OptionDirection::Next), Some(c.clone()));
        assert_eq!(next_enabled(&options, Some(&c), OptionDirection::Next), Some(a));
        assert_eq!(next_enabled(&options, None, OptionDirection::Previous), Some(c));
        assert_eq!(next_enabled(&[], None, OptionDirection::Next), None);
        assert_eq!(first_enabled(&options[1..2]), None);
    }

    #[test]
    fn typeahead_cycles_and_ignores_disabled() {
        let options = options();
        let a = AttrValue::from("a");
        assert_eq!(prefix_match(&options, Some(&a), "a", true), Some("c".into()));
        assert_eq!(prefix_match(&options, Some(&a), "al", false), Some(a));
        assert_eq!(prefix_match(&options, None, "b", true), None);
        assert_eq!(prefix_match(&[], None, "a", true), None);
    }

    #[test]
    fn autocomplete_matches_labels_values_and_descriptions() {
        let option = SelectOption {
            description: Some("Mandarin Chinese".into()),
            ..SelectOption::new("zh-CN", "中文")
        };
        assert!(option.matches("中文"));
        assert!(option.matches("zh-cn"));
        assert!(option.matches("mandarin"));
        assert!(!option.matches("japanese"));
    }
}
