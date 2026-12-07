use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct EmptyStateProps {
    pub title: AttrValue,
    #[prop_or_default]
    pub body: Option<AttrValue>,
    /// Pictogram URL, drawn as a CSS mask in the accent colour.
    #[prop_or_default]
    pub icon: Option<AttrValue>,
    #[prop_or_default]
    pub compact: bool,
    /// Actions (buttons, links). The wrapper is hidden when empty.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(EmptyState)]
pub fn empty_state(props: &EmptyStateProps) -> Html {
    let class = if props.compact {
        "eona-empty eona-empty--compact"
    } else {
        "eona-empty"
    };
    html! {
        <div class={class}>
            if let Some(icon) = &props.icon {
                <span class="eona-empty__icon" aria-hidden="true" style={format!("--eona-icon:url('{icon}')")}></span>
            }
            <h2 class="eona-empty__title">{ props.title.clone() }</h2>
            if let Some(body) = &props.body {
                <p class="eona-empty__body">{ body.clone() }</p>
            }
            <div class="eona-empty__actions">{ for props.children.iter() }</div>
        </div>
    }
}
