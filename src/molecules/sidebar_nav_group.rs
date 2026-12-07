use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SidebarNavGroupProps {
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// [`crate::SidebarNavItem`]s.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(SidebarNavGroup)]
pub fn sidebar_nav_group(props: &SidebarNavGroupProps) -> Html {
    html! {
        <div class="eona-sidenav__group">
            if let Some(title) = &props.title {
                <h2 class="eona-sidenav__title">{ title }</h2>
            }
            <ul class="eona-sidenav__list">{ for props.children.iter() }</ul>
        </div>
    }
}
