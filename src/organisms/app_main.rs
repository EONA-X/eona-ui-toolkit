use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AppMainProps {
    #[prop_or(AttrValue::from("main"))]
    pub id: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

/// Main landmark and skip-link target (`tabindex="-1"`: programmatic focus only).
#[function_component(AppMain)]
pub fn app_main(props: &AppMainProps) -> Html {
    html! { <main class="eona-shell__main" id={props.id.clone()} tabindex="-1">{ for props.children.iter() }</main> }
}
