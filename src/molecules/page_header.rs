use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PageHeaderProps {
    pub title: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    /// Actions, right-aligned. The wrapper is hidden by CSS when empty.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(PageHeader)]
pub fn page_header(props: &PageHeaderProps) -> Html {
    html! {
        <header class="eona-page-header">
            <div class="eona-page-header__text">
                <h1 class="eona-page-header__title">{ &props.title }</h1>
                if let Some(d) = &props.description {
                    <p class="eona-page-header__description">{ d }</p>
                }
            </div>
            <div class="eona-page-header__actions">{ for props.children.iter() }</div>
        </header>
    }
}
