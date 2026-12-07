use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum StatusTone {
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

impl StatusTone {
    fn class(self) -> &'static str {
        match self {
            StatusTone::Neutral => "eona-status eona-status--neutral",
            StatusTone::Info => "eona-status eona-status--info",
            StatusTone::Success => "eona-status eona-status--success",
            StatusTone::Warning => "eona-status eona-status--warning",
            StatusTone::Danger => "eona-status eona-status--danger",
        }
    }
    fn compact_class(self) -> &'static str {
        match self {
            StatusTone::Neutral => "eona-status eona-status--neutral eona-status--compact",
            StatusTone::Info => "eona-status eona-status--info eona-status--compact",
            StatusTone::Success => "eona-status eona-status--success eona-status--compact",
            StatusTone::Warning => "eona-status eona-status--warning eona-status--compact",
            StatusTone::Danger => "eona-status eona-status--danger eona-status--compact",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct StatusLabelProps {
    pub label: AttrValue,
    #[prop_or(StatusTone::Neutral)]
    pub tone: StatusTone,
    #[prop_or_default]
    pub compact: bool,
}

/// A coloured state pill (replaces PatternFly `Label`).
///
/// Recommended mapping for EDC negotiation/transfer states. It lives in the
/// host; the component does no string matching:
///
/// - INITIAL, PROVISIONED, DEPROVISIONED -> `Neutral`
/// - REQUESTED, OFFERED, ACCEPTED, AGREED, VERIFIED, REQUESTING, STARTED -> `Info`
/// - FINALIZED, COMPLETED -> `Success`
/// - SUSPENDED -> `Warning`
/// - TERMINATED and error states -> `Danger`
#[function_component(StatusLabel)]
pub fn status_label(props: &StatusLabelProps) -> Html {
    let class = if props.compact {
        props.tone.compact_class()
    } else {
        props.tone.class()
    };
    html! { <span class={class}>{ &props.label }</span> }
}
