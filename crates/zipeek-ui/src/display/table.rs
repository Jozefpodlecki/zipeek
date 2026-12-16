use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableStyle {
    #[default]
    Existing,
    Standard,
    Compact,
    SqlGrid,
}

impl TableStyle {
    const fn class(self) -> &'static str {
        match self {
            Self::Existing => "",
            Self::Standard => "w-full text-left text-sm",
            Self::Compact => "w-full text-left text-xs",
            Self::SqlGrid => "w-full border-collapse text-left text-xs",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DataTableProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: TableStyle,
    pub children: Children,
}

#[function_component(DataTable)]
pub fn data_table(props: &DataTableProps) -> Html {
    let class = classes!(props.style.class(), props.class.clone());
    html! {
        <table {class}>
            {for props.children.iter()}
        </table>
    }
}
