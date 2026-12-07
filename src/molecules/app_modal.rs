use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ModalSize {
    Small,
    Medium,
    Large,
}

impl ModalSize {
    fn class(self) -> &'static str {
        match self {
            ModalSize::Small => "eona-modal__dialog eona-modal__dialog--sm",
            ModalSize::Medium => "eona-modal__dialog eona-modal__dialog--md",
            ModalSize::Large => "eona-modal__dialog eona-modal__dialog--lg",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct AppModalProps {
    pub id: AttrValue,
    pub title: AttrValue,
    #[prop_or(false)]
    pub open: bool,
    #[prop_or(ModalSize::Medium)]
    pub size: ModalSize,
    /// Renders the header close button.
    #[prop_or(true)]
    pub dismissible: bool,
    #[prop_or(AttrValue::Static("Close"))]
    pub close_label: AttrValue,
    /// `AppModalBody` then `AppModalFooter`, optionally inside a host `<form>`.
    #[prop_or_default]
    pub children: Children,
}

/// Application modal dialog (eona-x/backlog#1463). The marketing `Modal` is unrelated.
///
/// The opener is host markup: `<button type="button" class="btn btn-secondary"
/// data-modal-open="{id}" aria-controls="{id}" aria-haspopup="dialog">`. The host shows the
/// modal by removing `hidden`, focuses the first focusable element of the dialog, traps Tab,
/// closes on Escape, backdrop click or `[data-dismiss="modal"]`, and returns focus to the opener.
#[function_component(AppModal)]
pub fn app_modal(props: &AppModalProps) -> Html {
    html! {
        <div class="eona-modal" id={props.id.clone()} hidden={!props.open}>
            <div class={props.size.class()} role="dialog" aria-modal="true" aria-labelledby={format!("{}-title", props.id)} tabindex="-1">
                <header class="eona-modal__header">
                    <h2 class="eona-modal__title" id={format!("{}-title", props.id)}>{ props.title.clone() }</h2>
                    if props.dismissible {
                        <button type="button" class="eona-modal__close" data-dismiss="modal" aria-label={props.close_label.clone()}>{ "\u{2715}" }</button>
                    }
                </header>
                { for props.children.iter() }
            </div>
        </div>
    }
}
