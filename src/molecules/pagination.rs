use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PaginationProps {
    #[prop_or(AttrValue::Static("Pagination"))]
    pub label: AttrValue,
    /// Range text such as "1 – 10". The total may be unknown.
    pub summary: AttrValue,
    /// [`crate::PaginationItem`]s: previous, numbered pages (none when the total
    /// is unknown), next. Items are children, not list props, so the React/Svelte
    /// generator keeps every structural axis in a small matrix. Put host controls
    /// such as a per-page select beside the component, not inside it.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(Pagination)]
pub fn pagination(props: &PaginationProps) -> Html {
    html! {
        <nav class="eona-pagination" aria-label={props.label.clone()}>
            <p class="eona-pagination__summary">{ props.summary.clone() }</p>
            <ul class="eona-pagination__list">{ for props.children.iter() }</ul>
        </nav>
    }
}
