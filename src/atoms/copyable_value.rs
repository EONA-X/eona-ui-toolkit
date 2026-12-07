use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CopyableValueProps {
    pub value: AttrValue,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or(true)]
    pub copyable: bool,
    #[prop_or(AttrValue::Static("Copy"))]
    pub copy_label: AttrValue,
    #[prop_or(true)]
    pub truncate: bool,
}

/// A monospace identifier with an optional copy button. The host copies
/// `data-copy` on click and sets `data-copied` on the button for a moment.
#[function_component(CopyableValue)]
pub fn copyable_value(props: &CopyableValueProps) -> Html {
    let class = if props.truncate {
        "eona-copyable eona-copyable--truncate"
    } else {
        "eona-copyable"
    };
    html! {
        <span class={class}>
            if let Some(label) = &props.label {
                <span class="eona-copyable__label">{ label.clone() }</span>
            }
            <code class="eona-copyable__value" title={props.value.clone()}>{ props.value.clone() }</code>
            if props.copyable {
                <button type="button" class="eona-copyable__copy" data-copy={props.value.clone()}>
                    { props.copy_label.clone() }
                    if let Some(label) = &props.label {
                        <span class="sr-only">{" "}{ label.clone() }</span>
                    }
                </button>
            }
        </span>
    }
}
