use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ToolbarProps {
    /// Accessible name. Sets `role="group"` when present.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// [`crate::ToolbarGroup`]s or loose controls.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(Toolbar)]
pub fn toolbar(props: &ToolbarProps) -> Html {
    html! {
        <div class="eona-toolbar" role={props.label.is_some().then_some("group")}
            aria-label={props.label.clone()}>{ for props.children.iter() }</div>
    }
}
