use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DescriptionItemProps {
    pub term: AttrValue,
    pub children: Children,
}

/// One term/description pair of a [`DescriptionList`](crate::DescriptionList).
#[function_component(DescriptionItem)]
pub fn description_item(props: &DescriptionItemProps) -> Html {
    html! {
        <div class="eona-dl__item">
            <dt class="eona-dl__term">{ props.term.clone() }</dt>
            <dd class="eona-dl__description">{ for props.children.iter() }</dd>
        </div>
    }
}
