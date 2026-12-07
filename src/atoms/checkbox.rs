use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CheckboxProps {
    pub id: AttrValue,
    pub label: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// Initial state. React renders it as `defaultChecked`, so the box stays toggleable.
    #[prop_or_default]
    pub checked: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
}

/// Native checkbox with its associated label.
#[function_component(Checkbox)]
pub fn checkbox(props: &CheckboxProps) -> Html {
    html! {
        <div class="eona-check">
            <input
                class="eona-check__input"
                type="checkbox"
                id={props.id.clone()}
                name={props.name.clone()}
                value={props.value.clone()}
                checked={props.checked}
                disabled={props.disabled}
                aria-describedby={props.described_by.clone()}
            />
            <label class="eona-check__label" for={props.id.clone()}>{ &props.label }</label>
        </div>
    }
}
