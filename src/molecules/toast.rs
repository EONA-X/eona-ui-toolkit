use super::alert::{Alert, AlertVariant};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ToastProps {
    pub title: AttrValue,
    #[prop_or(AlertVariant::Info)]
    pub variant: AlertVariant,
    #[prop_or_default]
    pub children: Children,
    #[prop_or(true)]
    pub dismissible: bool,
    #[prop_or(AttrValue::Static("Dismiss"))]
    pub dismiss_label: AttrValue,
    /// Emitted as `data-toast`, the hook a host resolves with `closest("[data-toast]")`.
    #[prop_or_default]
    pub id: Option<AttrValue>,
}

/// A dismissible [`Alert`] meant to live in a `ToastStack`.
#[function_component(Toast)]
pub fn toast(props: &ToastProps) -> Html {
    html! {
        <div class="eona-toast" data-toast={props.id.clone()}>
            <Alert title={props.title.clone()} variant={props.variant} dismissible={props.dismissible} dismiss_label={props.dismiss_label.clone()}>
                { for props.children.iter() }
            </Alert>
        </div>
    }
}
