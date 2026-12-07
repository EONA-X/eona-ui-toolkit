use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SelectOptionProps {
    pub value: AttrValue,
    pub label: AttrValue,
    #[prop_or_default]
    pub selected: bool,
    #[prop_or_default]
    pub disabled: bool,
}

/// One `<option>` of a [`crate::Select`].
#[function_component(SelectOption)]
pub fn select_option(props: &SelectOptionProps) -> Html {
    html! {
        <option value={props.value.clone()} selected={props.selected} disabled={props.disabled}>{ props.label.clone() }</option>
    }
}
