use super::popover::OverlayPlacement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TooltipProps {
    /// Bubble id, target of `aria-describedby`.
    pub id: AttrValue,
    pub text: AttrValue,
    #[prop_or(OverlayPlacement::Top)]
    pub placement: OverlayPlacement,
    /// Renders the anchor as a `<button>` (focusable, no tabindex). Set false when `children` is itself focusable;
    /// then the host puts `aria-describedby` on that control.
    #[prop_or(true)]
    pub focusable: bool,
    #[prop_or_default]
    pub children: Children,
}

/// Text-only tooltip (eona-x/backlog#1463), shown by CSS on `:hover` / `:focus-within`.
/// The host sets `data-dismissed` on `.eona-tooltip` on Escape (WCAG 1.4.13) to hide it.
#[function_component(Tooltip)]
pub fn tooltip(props: &TooltipProps) -> Html {
    let anchor = if props.focusable {
        html! {
            <button type="button" class="eona-tooltip__anchor" aria-describedby={props.id.clone()}>{ for props.children.iter() }</button>
        }
    } else {
        html! {
            <span class="eona-tooltip__anchor" aria-describedby={props.id.clone()}>{ for props.children.iter() }</span>
        }
    };
    html! {
        <span class={props.placement.tooltip_class()}>
            { anchor }
            <span class="eona-tooltip__bubble" id={props.id.clone()} role="tooltip">{ props.text.clone() }</span>
        </span>
    }
}
