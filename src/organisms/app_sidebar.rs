use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AppSidebarProps {
    /// Target of the masthead toggle (`aria-controls`).
    pub id: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(AppSidebar)]
pub fn app_sidebar(props: &AppSidebarProps) -> Html {
    html! { <div class="eona-shell__sidebar" id={props.id.clone()}>{ for props.children.iter() }</div> }
}
