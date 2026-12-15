use yew::prelude::*;
use zipeek_ui::input::{SelectField, SelectOption, SelectionIndicator};

pub const DEFAULT_PAGE_SIZE: u32 = 5;
const PAGE_SIZES: [u32; 3] = [5, 10, 15];

#[derive(Properties, PartialEq)]
pub struct PageSizeProps {
    pub value: u32,
    pub on_change: Callback<u32>,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(PageSize)]
pub fn page_size(props: &PageSizeProps) -> Html {
    let on_change = {
        let callback = props.on_change.clone();
        Callback::from(move |value: AttrValue| {
            if let Ok(size) = value.parse::<u32>() {
                if PAGE_SIZES.contains(&size) {
                    callback.emit(size);
                }
            }
        })
    };
    let options = PAGE_SIZES.into_iter().map(|size| SelectOption::new(size, size)).collect::<Vec<_>>();
    html! {
        <SelectField
            class="text-sm"
            label="Rows per page"
            title="Rows per page"
            value={props.value.to_string()}
            indicator={SelectionIndicator::Highlight}
            disabled={props.disabled}
            {options}
            {on_change}
        />
    }
}
