use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum SpinnerSize {
    Small,
    Medium,
    Large,
}

impl SpinnerSize {
    fn class(self) -> &'static str {
        match self {
            SpinnerSize::Small => "eona-spinner eona-spinner--sm",
            SpinnerSize::Medium => "eona-spinner eona-spinner--md",
            SpinnerSize::Large => "eona-spinner eona-spinner--lg",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SpinnerProps {
    #[prop_or(SpinnerSize::Medium)]
    pub size: SpinnerSize,
    /// Announced to assistive technology; the ring itself is decorative.
    #[prop_or(AttrValue::Static("Loading…"))]
    pub label: AttrValue,
}

#[function_component(Spinner)]
pub fn spinner(props: &SpinnerProps) -> Html {
    html! {
        <span class={props.size.class()} role="status">
            <span class="eona-spinner__ring" aria-hidden="true"></span>
            <span class="sr-only">{ &props.label }</span>
        </span>
    }
}
