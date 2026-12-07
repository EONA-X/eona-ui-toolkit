use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SwitchProps {
    pub id: AttrValue,
    pub label: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    /// Initial state (`defaultChecked` in React). Disabled plus checked renders a read-only value.
    #[prop_or_default]
    pub checked: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// Keeps the label for assistive technology only.
    #[prop_or_default]
    pub label_hidden: bool,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
}

/// Toggle switch: a native checkbox with `role="switch"`, styled through its label.
#[function_component(Switch)]
pub fn switch(props: &SwitchProps) -> Html {
    html! {
        <div class="eona-switch">
            <input
                class="eona-switch__input"
                type="checkbox"
                role="switch"
                id={props.id.clone()}
                name={props.name.clone()}
                checked={props.checked}
                disabled={props.disabled}
                aria-describedby={props.described_by.clone()}
            />
            <label class="eona-switch__label" for={props.id.clone()}>
                <span class="eona-switch__track" aria-hidden="true"><span class="eona-switch__thumb"></span></span>
                <span class={classes!("eona-switch__text", props.label_hidden.then_some("sr-only"))}>{ &props.label }</span>
            </label>
        </div>
    }
}
