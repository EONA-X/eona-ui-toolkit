use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DescriptionLayout {
    Stacked,
    Horizontal,
    Columns,
}

impl DescriptionLayout {
    fn class(self, compact: bool) -> &'static str {
        match (self, compact) {
            (DescriptionLayout::Stacked, false) => "eona-dl eona-dl--stacked",
            (DescriptionLayout::Stacked, true) => "eona-dl eona-dl--stacked eona-dl--compact",
            (DescriptionLayout::Horizontal, false) => "eona-dl eona-dl--horizontal",
            (DescriptionLayout::Horizontal, true) => "eona-dl eona-dl--horizontal eona-dl--compact",
            (DescriptionLayout::Columns, false) => "eona-dl eona-dl--columns",
            (DescriptionLayout::Columns, true) => "eona-dl eona-dl--columns eona-dl--compact",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DescriptionListProps {
    /// [`DescriptionItem`](crate::DescriptionItem)s.
    #[prop_or_default]
    pub children: Children,
    #[prop_or(DescriptionLayout::Stacked)]
    pub layout: DescriptionLayout,
    #[prop_or_default]
    pub compact: bool,
}

#[function_component(DescriptionList)]
pub fn description_list(props: &DescriptionListProps) -> Html {
    html! { <dl class={props.layout.class(props.compact)}>{ for props.children.iter() }</dl> }
}
