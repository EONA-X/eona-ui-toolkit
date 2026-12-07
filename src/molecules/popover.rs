use yew::prelude::*;

/// Side of the trigger/anchor the bubble opens on. Shared by `Popover` and `Tooltip`.
#[derive(Clone, Copy, PartialEq)]
pub enum OverlayPlacement {
    Top,
    Bottom,
    Left,
    Right,
}

impl OverlayPlacement {
    pub(crate) fn popover_class(self) -> &'static str {
        match self {
            OverlayPlacement::Top => "eona-popover eona-popover--top",
            OverlayPlacement::Bottom => "eona-popover eona-popover--bottom",
            OverlayPlacement::Left => "eona-popover eona-popover--left",
            OverlayPlacement::Right => "eona-popover eona-popover--right",
        }
    }
    pub(crate) fn tooltip_class(self) -> &'static str {
        match self {
            OverlayPlacement::Top => "eona-tooltip eona-tooltip--top",
            OverlayPlacement::Bottom => "eona-tooltip eona-tooltip--bottom",
            OverlayPlacement::Left => "eona-tooltip eona-tooltip--left",
            OverlayPlacement::Right => "eona-tooltip eona-tooltip--right",
        }
    }
}

/// Trigger look: a text button, or a round "?" help button.
#[derive(Clone, Copy, PartialEq)]
pub enum PopoverTrigger {
    Text,
    Help,
}

#[derive(Properties, PartialEq)]
pub struct PopoverProps {
    /// Id of the bubble.
    pub id: AttrValue,
    /// Text trigger: the visible text. Help trigger: its aria-label. Also the bubble's aria-label.
    pub trigger_label: AttrValue,
    #[prop_or(PopoverTrigger::Text)]
    pub trigger: PopoverTrigger,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or(OverlayPlacement::Bottom)]
    pub placement: OverlayPlacement,
    #[prop_or(false)]
    pub open: bool,
    #[prop_or(AttrValue::Static("Close"))]
    pub close_label: AttrValue,
    /// Bubble body.
    #[prop_or_default]
    pub children: Children,
}

/// Non-modal click popover (eona-x/backlog#1463).
///
/// Host contract: on a `[data-popover-toggle]` click the host toggles `hidden` on the element
/// with that id and `aria-expanded` on the trigger. It closes the popover on
/// `[data-dismiss="popover"]`, Escape and outside click. Hosts needing a custom trigger render
/// the same markup themselves.
#[function_component(Popover)]
pub fn popover(props: &PopoverProps) -> Html {
    let trigger = match props.trigger {
        PopoverTrigger::Text => html! {
            <button type="button" class="eona-popover__trigger" data-popover-toggle={props.id.clone()} aria-controls={props.id.clone()} aria-expanded={if props.open { "true" } else { "false" }}>{ props.trigger_label.clone() }</button>
        },
        PopoverTrigger::Help => html! {
            <button type="button" class="eona-popover__trigger eona-popover__trigger--help" data-popover-toggle={props.id.clone()} aria-controls={props.id.clone()} aria-expanded={if props.open { "true" } else { "false" }} aria-label={props.trigger_label.clone()}><span aria-hidden="true">{ "?" }</span></button>
        },
    };
    html! {
        <div class={props.placement.popover_class()}>
            { trigger }
            <div class="eona-popover__bubble" id={props.id.clone()} role="dialog" aria-label={props.trigger_label.clone()} hidden={!props.open}>
                <div class="eona-popover__header">
                    if let Some(t) = &props.title {
                        <p class="eona-popover__title">{ t.clone() }</p>
                    }
                    <button type="button" class="eona-popover__close" data-dismiss="popover" aria-label={props.close_label.clone()}>{ "\u{2715}" }</button>
                </div>
                <div class="eona-popover__body">{ for props.children.iter() }</div>
            </div>
        </div>
    }
}
