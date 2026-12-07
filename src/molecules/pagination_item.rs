use yew::prelude::*;

/// Which slot of the pagination list an item fills.
#[derive(Clone, Copy, PartialEq)]
pub enum PaginationItemKind {
    /// A numbered page.
    Page,
    Previous,
    Next,
}

#[derive(Properties, PartialEq)]
pub struct PaginationItemProps {
    pub label: AttrValue,
    /// Exposed as `data-page` on buttons.
    pub page: AttrValue,
    #[prop_or(PaginationItemKind::Page)]
    pub kind: PaginationItemKind,
    /// Renders an `<a>` when set (and not disabled).
    #[prop_or_default]
    pub href: Option<AttrValue>,
    #[prop_or_default]
    pub current: bool,
    /// Wins over `href`: a disabled item is always a disabled `<button>`.
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(PaginationItem)]
pub fn pagination_item(props: &PaginationItemProps) -> Html {
    let class = match props.kind {
        PaginationItemKind::Page => "eona-pagination__link",
        PaginationItemKind::Previous => "eona-pagination__link eona-pagination__link--prev",
        PaginationItemKind::Next => "eona-pagination__link eona-pagination__link--next",
    };
    let item = match (&props.href, props.disabled) {
        (_, true) => html! {
            <button type="button" class={class} disabled=true data-page={props.page.clone()}>{ props.label.clone() }</button>
        },
        (Some(href), false) => html! {
            <a class={class} href={href.clone()} aria-current={props.current.then_some("page")}>{ props.label.clone() }</a>
        },
        (None, false) => html! {
            <button type="button" class={class} data-page={props.page.clone()} aria-current={props.current.then_some("page")}>{ props.label.clone() }</button>
        },
    };
    match props.kind {
        PaginationItemKind::Page => html! { <li>{ item }</li> },
        _ => html! { <li class="eona-pagination__edge">{ item }</li> },
    }
}
