use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ToastPosition {
    TopEnd,
    BottomEnd,
    TopCenter,
    BottomCenter,
}

impl ToastPosition {
    fn class(self) -> &'static str {
        match self {
            ToastPosition::TopEnd => "eona-toast-stack eona-toast-stack--top-end",
            ToastPosition::BottomEnd => "eona-toast-stack eona-toast-stack--bottom-end",
            ToastPosition::TopCenter => "eona-toast-stack eona-toast-stack--top-center",
            ToastPosition::BottomCenter => "eona-toast-stack eona-toast-stack--bottom-center",
        }
    }
    fn inline_class(self) -> &'static str {
        match self {
            ToastPosition::TopEnd => {
                "eona-toast-stack eona-toast-stack--top-end eona-toast-stack--inline"
            }
            ToastPosition::BottomEnd => {
                "eona-toast-stack eona-toast-stack--bottom-end eona-toast-stack--inline"
            }
            ToastPosition::TopCenter => {
                "eona-toast-stack eona-toast-stack--top-center eona-toast-stack--inline"
            }
            ToastPosition::BottomCenter => {
                "eona-toast-stack eona-toast-stack--bottom-center eona-toast-stack--inline"
            }
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ToastStackProps {
    #[prop_or(ToastPosition::TopEnd)]
    pub position: ToastPosition,
    #[prop_or(AttrValue::Static("Notifications"))]
    pub label: AttrValue,
    /// Static positioning for galleries and contained layouts.
    #[prop_or_default]
    pub inline: bool,
    #[prop_or_default]
    pub children: Children,
}

/// Fixed-position container for `Toast`s. The stack is a polite live region that
/// stays in the DOM, so a toast added later is announced; a `role="status"` node
/// inserted already filled is silent in several screen reader pairs. Warning and
/// danger toasts keep their own `role="alert"`.
#[function_component(ToastStack)]
pub fn toast_stack(props: &ToastStackProps) -> Html {
    let class = if props.inline {
        props.position.inline_class()
    } else {
        props.position.class()
    };
    html! {
        <section class={class} aria-label={props.label.clone()} aria-live="polite" aria-relevant="additions">{ for props.children.iter() }</section>
    }
}
