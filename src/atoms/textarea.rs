use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TextareaProps {
    pub id: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    /// Initial text. Uncontrolled by default; see `TextInput` for the controlled-input caveat.
    /// Initial text. Empty by default; an empty value renders the same markup
    /// as an absent one. Not an `Option`: Svelte forbids a conditional block
    /// inside `<textarea>`, which is what the generator would write for one.
    #[prop_or_default]
    pub value: AttrValue,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub readonly: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
    #[prop_or_default]
    pub mono: bool,
}

/// Application multi-line input. Height comes from CSS (`min-height`, vertical resize).
#[function_component(Textarea)]
pub fn textarea(props: &TextareaProps) -> Html {
    html! {
        <textarea
            class={classes!("eona-input", "eona-textarea", props.mono.then_some("eona-input--mono"))}
            id={props.id.clone()}
            value={props.value.clone()}
            name={props.name.clone()}
            placeholder={props.placeholder.clone()}
            required={props.required}
            disabled={props.disabled}
            readonly={props.readonly}
            aria-invalid={props.invalid.then_some("true")}
            aria-describedby={props.described_by.clone()}
        />
    }
}
