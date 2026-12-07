use yew::prelude::*;

/// Alert / toast flavour. Info and Success announce politely (`role="status"`),
/// Warning and Danger assertively (`role="alert"`).
#[derive(Clone, Copy, PartialEq)]
pub enum AlertVariant {
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertVariant {
    fn class(self) -> &'static str {
        match self {
            AlertVariant::Info => "eona-alert eona-alert--info",
            AlertVariant::Success => "eona-alert eona-alert--success",
            AlertVariant::Warning => "eona-alert eona-alert--warning",
            AlertVariant::Danger => "eona-alert eona-alert--danger",
        }
    }
    fn compact_class(self) -> &'static str {
        match self {
            AlertVariant::Info => "eona-alert eona-alert--info eona-alert--compact",
            AlertVariant::Success => "eona-alert eona-alert--success eona-alert--compact",
            AlertVariant::Warning => "eona-alert eona-alert--warning eona-alert--compact",
            AlertVariant::Danger => "eona-alert eona-alert--danger eona-alert--compact",
        }
    }
    fn role(self) -> &'static str {
        match self {
            AlertVariant::Info | AlertVariant::Success => "status",
            AlertVariant::Warning | AlertVariant::Danger => "alert",
        }
    }
    fn glyph(self) -> &'static str {
        match self {
            AlertVariant::Info => "i",
            AlertVariant::Success => "\u{2713}",
            AlertVariant::Warning => "!",
            AlertVariant::Danger => "\u{2715}",
        }
    }
    fn word(self) -> &'static str {
        match self {
            AlertVariant::Info => "Info alert: ",
            AlertVariant::Success => "Success alert: ",
            AlertVariant::Warning => "Warning alert: ",
            AlertVariant::Danger => "Danger alert: ",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct AlertProps {
    pub title: AttrValue,
    #[prop_or(AlertVariant::Info)]
    pub variant: AlertVariant,
    /// The body. The wrapper is always rendered and hidden by CSS when empty.
    #[prop_or_default]
    pub children: Children,
    /// Renders a dismiss button carrying `data-dismiss="alert"`; the host
    /// attaches the behaviour (delegated listener) and removes the alert.
    #[prop_or_default]
    pub dismissible: bool,
    #[prop_or(AttrValue::Static("Dismiss"))]
    pub dismiss_label: AttrValue,
    #[prop_or_default]
    pub compact: bool,
}

/// Inline message with a title and body (replaces PatternFly `Alert`).
#[function_component(Alert)]
pub fn alert(props: &AlertProps) -> Html {
    let v = props.variant;
    let class = if props.compact {
        v.compact_class()
    } else {
        v.class()
    };
    html! {
        <div class={class} role={v.role()}>
            <span class="eona-alert__icon" aria-hidden="true">{ v.glyph() }</span>
            <div class="eona-alert__content">
                <p class="eona-alert__title"><span class="sr-only">{ v.word() }</span>{ &props.title }</p>
                <div class="eona-alert__body">{ for props.children.iter() }</div>
            </div>
            if props.dismissible {
                <button type="button" class="eona-alert__dismiss" data-dismiss="alert" aria-label={props.dismiss_label.clone()}>{ "\u{2715}" }</button>
            }
        </div>
    }
}
