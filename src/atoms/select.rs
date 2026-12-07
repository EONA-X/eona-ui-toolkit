use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SelectProps {
    pub id: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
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
    /// [`crate::SelectOption`]s. Options are children, not a list prop: the
    /// React/Svelte generator needs every structural axis of a component to
    /// stay in a small render matrix.
    #[prop_or_default]
    pub children: Children,
}

/// Application native select. The selection is expressed by `SelectOption`'s `selected`.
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
            { for props.children.iter() }
        </select>
    }
}
