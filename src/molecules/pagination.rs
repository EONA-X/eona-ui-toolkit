use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub struct PaginationLink {
    pub label: AttrValue,
    /// Exposed as `data-page` on buttons.
    pub page: AttrValue,
    /// Renders an `<a>` when set (and not disabled).
    pub href: Option<AttrValue>,
    pub current: bool,
    pub disabled: bool,
}

#[derive(Properties, PartialEq)]
pub struct PaginationProps {
    #[prop_or(AttrValue::Static("Pagination"))]
    pub label: AttrValue,
    /// Range text such as "1 – 10". The total may be unknown.
    pub summary: AttrValue,
    pub previous: PaginationLink,
    pub next: PaginationLink,
    /// Numbered pages; leave empty when the total is unknown.
    pub pages: Vec<PaginationLink>,
    /// Extras from the host, such as a per-page select.
    #[prop_or_default]
    pub children: Children,
}

fn link(l: &PaginationLink, class: &'static str) -> Html {
    if l.disabled {
        html! { <button type="button" class={class} disabled=true data-page={l.page.clone()}>{ l.label.clone() }</button> }
    } else if let Some(href) = &l.href {
        html! { <a class={class} href={href.clone()} aria-current={l.current.then_some("page")}>{ l.label.clone() }</a> }
    } else {
        html! { <button type="button" class={class} data-page={l.page.clone()} aria-current={l.current.then_some("page")}>{ l.label.clone() }</button> }
    }
}

#[function_component(Pagination)]
pub fn pagination(props: &PaginationProps) -> Html {
    html! {
        <nav class="eona-pagination" aria-label={props.label.clone()}>
            <p class="eona-pagination__summary">{ props.summary.clone() }</p>
            <div class="eona-pagination__extra">{ for props.children.iter() }</div>
            <ul class="eona-pagination__list">
                <li>{ link(&props.previous, "eona-pagination__link eona-pagination__link--prev") }</li>
                { for props.pages.iter().map(|p| html! { <li>{ link(p, "eona-pagination__link") }</li> }) }
                <li>{ link(&props.next, "eona-pagination__link eona-pagination__link--next") }</li>
            </ul>
        </nav>
    }
}
