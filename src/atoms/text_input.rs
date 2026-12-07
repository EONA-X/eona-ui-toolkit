use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum TextInputKind {
    Text,
    Email,
    Url,
    Password,
    Search,
    Number,
}

impl TextInputKind {
    fn attr(self) -> &'static str {
        match self {
            TextInputKind::Text => "text",
            TextInputKind::Email => "email",
            TextInputKind::Url => "url",
            TextInputKind::Password => "password",
            TextInputKind::Search => "search",
            TextInputKind::Number => "number",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct TextInputProps {
    pub id: AttrValue,
    #[prop_or(TextInputKind::Text)]
    pub kind: TextInputKind,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub value: Option<AttrValue>,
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
    /// Space-separated ids of the help/error text (see `field_described_by`).
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
    /// Monospace face, for identifiers and URLs.
    #[prop_or_default]
    pub mono: bool,
}

/// Application text input. Pair it with `FormField` for label, help and error text.
///
/// `value` is absent by default so the control stays uncontrolled; React and Svelte
/// consumers that pass `value` must also own the change handling (controlled input).
///
/// For the floating-label marketing field of eona-x.eu, see `TextField`.
#[function_component(TextInput)]
pub fn text_input(props: &TextInputProps) -> Html {
    html! {
        <input
            class={classes!("eona-input", props.mono.then_some("eona-input--mono"))}
            id={props.id.clone()}
            type={props.kind.attr()}
            name={props.name.clone()}
            value={props.value.clone()}
            placeholder={props.placeholder.clone()}
            required={props.required}
            disabled={props.disabled}
            readonly={props.readonly}
            aria-invalid={props.invalid.then_some("true")}
            aria-describedby={props.described_by.clone()}
        />
    }
}
