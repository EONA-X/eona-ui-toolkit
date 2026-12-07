use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SidebarNavProps {
    #[prop_or(AttrValue::from("Main navigation"))]
    pub label: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(SidebarNav)]
pub fn sidebar_nav(props: &SidebarNavProps) -> Html {
    html! { <nav class="eona-sidenav" aria-label={props.label.clone()}>{ for props.children.iter() }</nav> }
}
