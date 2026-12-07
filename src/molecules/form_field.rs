use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FormFieldProps {
    /// The id of the control in `children`; the label points at it.
    pub id: AttrValue,
    pub label: AttrValue,
    #[prop_or_default]
    pub required: bool,
    /// Help text, emitted with id `{id}-help`.
    #[prop_or_default]
    pub help: Option<AttrValue>,
    /// Error text, emitted with id `{id}-error`; also marks the field invalid.
    #[prop_or_default]
    pub error: Option<AttrValue>,
    /// The control.
    #[prop_or_default]
    pub children: Children,
}

/// Label, control, help and error text. Wire the control with `described_by`:
/// the convention is `{id}-help` and/or `{id}-error`, space-separated (see
/// [`field_described_by`] on the Rust side).
#[function_component(FormField)]
pub fn form_field(props: &FormFieldProps) -> Html {
    let class = classes!(
        "eona-field",
        props.error.is_some().then_some("eona-field--invalid")
    );
    html! {
        <div class={class}>
            <label class="eona-field__label" for={props.id.clone()}>
                { &props.label }
                if props.required {
                    <span class="eona-field__required" aria-hidden="true">{ "*" }</span>
                }
            </label>
            <div class="eona-field__control">{ for props.children.iter() }</div>
            if let Some(h) = &props.help {
                <p class="eona-field__help" id={format!("{}-help", props.id)}>{ h.clone() }</p>
            }
            if let Some(e) = &props.error {
                <p class="eona-field__error" id={format!("{}-error", props.id)}>{ e.clone() }</p>
            }
        </div>
    }
}

/// The `aria-describedby` value for a control inside a [`FormField`] with the given id.
pub fn field_described_by(id: &str, help: bool, error: bool) -> Option<AttrValue> {
    match (help, error) {
        (false, false) => None,
        (true, false) => Some(format!("{id}-help").into()),
        (false, true) => Some(format!("{id}-error").into()),
        (true, true) => Some(format!("{id}-help {id}-error").into()),
    }
}
