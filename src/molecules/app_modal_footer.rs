use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AppModalFooterProps {
    #[prop_or_default]
    pub children: Children,
}

/// Action row of an `AppModal`; put `Button`s inside (eona-x/backlog#1463).
#[function_component(AppModalFooter)]
pub fn app_modal_footer(props: &AppModalFooterProps) -> Html {
    html! { <footer class="eona-modal__footer">{ for props.children.iter() }</footer> }
}
