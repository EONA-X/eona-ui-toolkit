use super::card::HeadingLevel;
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
    /// Title heading rank.
    #[prop_or(HeadingLevel::H2)]
    pub level: HeadingLevel,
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
    let t = props.title.clone();
    let title = match props.level {
        HeadingLevel::H2 => html! { <h2 class="eona-empty__title">{ t }</h2> },
        HeadingLevel::H3 => html! { <h3 class="eona-empty__title">{ t }</h3> },
        HeadingLevel::H4 => html! { <h4 class="eona-empty__title">{ t }</h4> },
        HeadingLevel::H5 => html! { <h5 class="eona-empty__title">{ t }</h5> },
        HeadingLevel::H6 => html! { <h6 class="eona-empty__title">{ t }</h6> },
    };
    html! {
        <div class={class}>
            if let Some(icon) = &props.icon {
                <span class="eona-empty__icon" aria-hidden="true" style={format!("--eona-icon:url('{icon}')")}></span>
            }
            { title }
            if let Some(body) = &props.body {
                <p class="eona-empty__body">{ body.clone() }</p>
            }
            <div class="eona-empty__actions">{ for props.children.iter() }</div>
        </div>
    }
}
