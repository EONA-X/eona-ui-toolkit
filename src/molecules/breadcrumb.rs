use yew::prelude::*;

/// One crumb of [`Breadcrumb`].
#[derive(Clone, PartialEq)]
pub struct BreadcrumbItem {
    pub label: AttrValue,
    /// Link target. Ignored when `current`.
    pub href: Option<AttrValue>,
    /// The page being shown (`aria-current="page"`).
    pub current: bool,
}

/// Breadcrumb trail: `nav > ol > li`.
#[derive(Properties, PartialEq)]
pub struct BreadcrumbProps {
    /// Accessible name of the landmark.
    #[prop_or(AttrValue::Static("Breadcrumb"))]
    pub label: AttrValue,
    pub items: Vec<BreadcrumbItem>,
}

#[function_component(Breadcrumb)]
pub fn breadcrumb(props: &BreadcrumbProps) -> Html {
    html! {
        <nav class="eona-breadcrumb" aria-label={props.label.clone()}>
            <ol class="eona-breadcrumb__list">
                { for props.items.iter().map(|i| html! {
                    <li class="eona-breadcrumb__item">
                        { if i.current {
                            html! { <span class="eona-breadcrumb__current" aria-current="page">{ i.label.clone() }</span> }
                        } else if let Some(href) = &i.href {
                            html! { <a class="eona-breadcrumb__link" href={href.clone()}>{ i.label.clone() }</a> }
                        } else {
                            html! { <span class="eona-breadcrumb__text">{ i.label.clone() }</span> }
                        } }
                    </li>
                }) }
            </ol>
        </nav>
    }
}
