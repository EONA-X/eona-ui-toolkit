use yew::prelude::*;

/// Look of the menu toggle.
#[derive(Clone, Copy, PartialEq)]
pub enum MenuToggle {
    /// Pill with the label and a caret.
    Label,
    /// Icon-only kebab; `label` becomes its `aria-label`.
    Kebab,
}

/// Which edge of the toggle the list aligns to.
#[derive(Clone, Copy, PartialEq)]
pub enum MenuAlign {
    Start,
    End,
}

impl MenuAlign {
    fn class(self) -> &'static str {
        match self {
            MenuAlign::Start => "eona-action-menu",
            MenuAlign::End => "eona-action-menu eona-action-menu--end",
        }
    }
}

/// A disclosure menu on `details`/`summary`. It carries no `role="menu"`: that
/// would require arrow-key handling, and this works without JavaScript. The
/// host removes `open` on outside click, Escape or item activation.
#[derive(Properties, PartialEq)]
pub struct ActionMenuProps {
    pub id: AttrValue,
    /// Toggle text (`Label`) or its accessible name (`Kebab`).
    pub label: AttrValue,
    #[prop_or(MenuToggle::Label)]
    pub toggle: MenuToggle,
    #[prop_or(MenuAlign::Start)]
    pub align: MenuAlign,
    #[prop_or(false)]
    pub open: bool,
    /// [`crate::ActionMenuItem`]s. Items are children, not a list prop, so the
    /// React/Svelte generator keeps every structural axis in a small matrix.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ActionMenu)]
pub fn action_menu(props: &ActionMenuProps) -> Html {
    let summary = match props.toggle {
        MenuToggle::Label => html! {
            <summary class="eona-action-menu__toggle">
                { props.label.clone() }
                <span class="eona-action-menu__caret" aria-hidden="true"></span>
            </summary>
        },
        MenuToggle::Kebab => html! {
            <summary class="eona-action-menu__toggle eona-action-menu__toggle--kebab" aria-label={props.label.clone()}>
                <span aria-hidden="true">{ "\u{22EE}" }</span>
            </summary>
        },
    };
    html! {
        <details class={props.align.class()} id={props.id.clone()} open={props.open}>
            { summary }
            <ul class="eona-action-menu__list">{ for props.children.iter() }</ul>
        </details>
    }
}
