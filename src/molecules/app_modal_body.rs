use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AppModalBodyProps {
    #[prop_or_default]
    pub children: Children,
}

/// Scrollable content region of an `AppModal` (eona-x/backlog#1463).
#[function_component(AppModalBody)]
pub fn app_modal_body(props: &AppModalBodyProps) -> Html {
    html! { <div class="eona-modal__body">{ for props.children.iter() }</div> }
}
