use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DrawerProps {
    pub id: AttrValue,
    pub title: AttrValue,
    #[prop_or(false)]
    pub open: bool,
    /// Beside the content (takes layout space) instead of over it.
    #[prop_or(false)]
    pub inline: bool,
    #[prop_or(AttrValue::Static("Close"))]
    pub close_label: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

/// Right-hand side panel (eona-x/backlog#1463).
///
/// Layout: the host wraps the main content and the `Drawer` in
/// `<div class="eona-drawer-frame">` (documented class, no component). The opener is host
/// markup: `<button type="button" class="btn btn-secondary" data-drawer-toggle="{id}"
/// aria-controls="{id}" aria-expanded="false">`. The host toggles `hidden` on the drawer and
/// `aria-expanded` on the opener, and closes on `[data-dismiss="drawer"]`.
#[function_component(Drawer)]
pub fn drawer(props: &DrawerProps) -> Html {
    let class = if props.inline {
        "eona-drawer eona-drawer--inline"
    } else {
        "eona-drawer"
    };
    html! {
        <aside class={class} id={props.id.clone()} aria-labelledby={format!("{}-title", props.id)} hidden={!props.open}>
            <header class="eona-drawer__header">
                <h2 class="eona-drawer__title" id={format!("{}-title", props.id)}>{ props.title.clone() }</h2>
                <button type="button" class="eona-drawer__close" data-dismiss="drawer" aria-label={props.close_label.clone()}>{ "\u{2715}" }</button>
            </header>
            <div class="eona-drawer__body">{ for props.children.iter() }</div>
        </aside>
    }
}
