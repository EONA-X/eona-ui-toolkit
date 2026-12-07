use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SidebarNavItemProps {
    pub href: AttrValue,
    pub label: AttrValue,
    /// Current page: sets `aria-current="page"`.
    #[prop_or(false)]
    pub active: bool,
    /// URL of a monochrome SVG pictogram, drawn as a CSS mask in the text colour.
    #[prop_or_default]
    pub icon: Option<AttrValue>,
}

#[function_component(SidebarNavItem)]
pub fn sidebar_nav_item(props: &SidebarNavItemProps) -> Html {
    html! {
        <li class="eona-sidenav__item">
            <a class="eona-sidenav__link" href={props.href.clone()}
                aria-current={props.active.then_some("page")}>
                if let Some(icon) = &props.icon {
                    <span class="eona-sidenav__icon" aria-hidden="true"
                        style={format!("--eona-icon:url('{icon}')")}></span>
                }
                <span class="eona-sidenav__label">{ &props.label }</span>
            </a>
        </li>
    }
}
