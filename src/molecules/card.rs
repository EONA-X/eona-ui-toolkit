use yew::prelude::*;

/// Heading rank of a component title, so a page keeps a valid outline.
#[derive(Clone, Copy, PartialEq)]
pub enum HeadingLevel {
    H2,
    H3,
    H4,
    H5,
    H6,
}

#[derive(Properties, PartialEq)]
pub struct CardProps {
    /// A `CardHeader`, a `CardBody` and optionally a `CardFooter`, in that order.
    #[prop_or_default]
    pub children: Children,
}

/// Generic application surface on `--eona-surface-raised`. For lists of cards use
/// `.eona-gallery`; for page layout the `.eona-stack`, `.eona-split`,
/// `.eona-cluster` and `.eona-center` classes.
#[function_component(Card)]
pub fn card(props: &CardProps) -> Html {
    html! { <section class="eona-card">{ for props.children.iter() }</section> }
}

#[derive(Properties, PartialEq)]
pub struct CardHeaderProps {
    pub title: AttrValue,
    #[prop_or(HeadingLevel::H3)]
    pub level: HeadingLevel,
    /// Actions (buttons, links), right-aligned. The wrapper is hidden when empty.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(CardHeader)]
pub fn card_header(props: &CardHeaderProps) -> Html {
    let t = props.title.clone();
    let title = match props.level {
        HeadingLevel::H2 => html! { <h2 class="eona-card__title">{ t }</h2> },
        HeadingLevel::H3 => html! { <h3 class="eona-card__title">{ t }</h3> },
        HeadingLevel::H4 => html! { <h4 class="eona-card__title">{ t }</h4> },
        HeadingLevel::H5 => html! { <h5 class="eona-card__title">{ t }</h5> },
        HeadingLevel::H6 => html! { <h6 class="eona-card__title">{ t }</h6> },
    };
    html! {
        <header class="eona-card__header">
            { title }
            <div class="eona-card__actions">{ for props.children.iter() }</div>
        </header>
    }
}

#[derive(Properties, PartialEq)]
pub struct CardBodyProps {
    #[prop_or_default]
    pub children: Children,
}

#[function_component(CardBody)]
pub fn card_body(props: &CardBodyProps) -> Html {
    html! { <div class="eona-card__body">{ for props.children.iter() }</div> }
}

/// Horizontal placement of the content of a [`CardFooter`].
#[derive(Clone, Copy, PartialEq)]
pub enum CardFooterAlign {
    Start,
    Center,
    End,
}

impl CardFooterAlign {
    fn class(self) -> &'static str {
        match self {
            CardFooterAlign::Start => "eona-card__footer eona-card__footer--start",
            CardFooterAlign::Center => "eona-card__footer eona-card__footer--center",
            CardFooterAlign::End => "eona-card__footer eona-card__footer--end",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct CardFooterProps {
    #[prop_or(CardFooterAlign::End)]
    pub align: CardFooterAlign,
    /// Actions (buttons, links), laid out in a row.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(CardFooter)]
pub fn card_footer(props: &CardFooterProps) -> Html {
    html! { <div class={props.align.class()}>{ for props.children.iter() }</div> }
}
