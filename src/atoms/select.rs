use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub struct SelectOption {
    pub value: AttrValue,
    pub label: AttrValue,
    pub selected: bool,
    pub disabled: bool,
}

#[derive(Properties, PartialEq)]
pub struct SelectProps {
    pub id: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub options: Vec<SelectOption>,
    /// Renders a leading `<option value="">` with this text.
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
}

/// Application native select. The selection is expressed by `SelectOption::selected`.
#[function_component(Select)]
pub fn select(props: &SelectProps) -> Html {
    html! {
        <select
            class="eona-input eona-select"
            id={props.id.clone()}
            name={props.name.clone()}
            required={props.required}
            disabled={props.disabled}
            aria-invalid={props.invalid.then_some("true")}
            aria-describedby={props.described_by.clone()}
        >
            if let Some(p) = &props.placeholder {
                <option value="">{ p.clone() }</option>
            }
            { for props.options.iter().map(|o| html! {
                <option value={o.value.clone()} selected={o.selected} disabled={o.disabled}>{ o.label.clone() }</option>
            }) }
        </select>
    }
}
