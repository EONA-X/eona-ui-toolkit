use yew::prelude::*;

/// `Primary` and `Ghost` mirror `.btn-primary` / `.btn-ghost` from `brand/index.html`'s
/// hero CTAs. `Secondary`, `Plain` and `Danger` are the application variants
/// (eona-x/backlog#1462).
#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Ghost,
    Secondary,
    Plain,
    Danger,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "btn btn-primary",
            ButtonVariant::Ghost => "btn btn-ghost",
            ButtonVariant::Secondary => "btn btn-secondary",
            ButtonVariant::Plain => "btn btn-plain",
            ButtonVariant::Danger => "btn btn-danger",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    pub label: AttrValue,
    #[prop_or(ButtonVariant::Primary)]
    pub variant: ButtonVariant,
    /// Renders as an `<a>` when set, a `<button>` otherwise.
    #[prop_or_default]
    pub href: Option<AttrValue>,
    /// Disables the `<button>`. Ignored when `href` is set (links cannot be disabled).
    #[prop_or_default]
    pub disabled: bool,
    /// `type="submit"` instead of `type="button"`. Ignored for links.
    #[prop_or_default]
    pub submit: bool,
    /// Smaller padding and font size.
    #[prop_or_default]
    pub compact: bool,
    /// Emitted as `data-action`; the host resolves it from a delegated listener.
    #[prop_or_default]
    pub action: Option<AttrValue>,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    // Variant and size are separate attributes: the React/Svelte generator
    // renders one cell per axis value and cannot compose two axes written into
    // the same `class` string (it would silently drop one of them).
    let class = props.variant.class();
    let size = props.compact.then_some("compact");
    match &props.href {
        Some(href) => html! {
            <a class={class} href={href.clone()} data-size={size} data-action={props.action.clone()}>{ &props.label }</a>
        },
        None => html! {
            <button class={class} data-size={size} type={if props.submit { "submit" } else { "button" }} disabled={props.disabled} data-action={props.action.clone()}>{ &props.label }</button>
        },
    }
}
