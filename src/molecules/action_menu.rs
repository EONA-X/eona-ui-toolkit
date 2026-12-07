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
            MenuAlign::Start => "eona-menu",
            MenuAlign::End => "eona-menu eona-menu--end",
        }
    }
}

/// Check state of an item. `None` renders no check box and no `aria-pressed`.
#[derive(Clone, Copy, PartialEq)]
pub enum MenuItemCheck {
    None,
    Checked,
    Unchecked,
}

impl MenuItemCheck {
    fn pressed(self) -> Option<&'static str> {
        match self {
            MenuItemCheck::None => None,
            MenuItemCheck::Checked => Some("true"),
            MenuItemCheck::Unchecked => Some("false"),
        }
    }
    fn has_box(self) -> bool {
        !matches!(self, MenuItemCheck::None)
    }
}

/// One entry of [`ActionMenu`].
#[derive(Clone, PartialEq)]
pub struct ActionMenuItem {
    pub label: AttrValue,
    /// Value of `data-action`, resolved by the host.
    pub action: AttrValue,
    /// Renders a link when set and the item is not disabled.
    pub href: Option<AttrValue>,
    pub check: MenuItemCheck,
    pub disabled: bool,
    pub danger: bool,
}

/// A disclosure menu on `details`/`summary`. It carries no `role="menu"`: that
/// would require arrow-key handling, and this works without JavaScript. The
/// host removes `open` on outside click, Escape or item activation.
#[derive(Properties, PartialEq)]
pub struct ActionMenuProps {
    pub id: AttrValue,
    /// Toggle text (`Label`) or its accessible name (`Kebab`).
    pub label: AttrValue,
    pub items: Vec<ActionMenuItem>,
    #[prop_or(MenuToggle::Label)]
    pub toggle: MenuToggle,
    #[prop_or(MenuAlign::Start)]
    pub align: MenuAlign,
    #[prop_or(false)]
    pub open: bool,
}

#[function_component(ActionMenu)]
pub fn action_menu(props: &ActionMenuProps) -> Html {
    let summary = match props.toggle {
        MenuToggle::Label => html! {
            <summary class="eona-menu__toggle">
                { props.label.clone() }
                <span class="eona-menu__caret" aria-hidden="true"></span>
            </summary>
        },
        MenuToggle::Kebab => html! {
            <summary class="eona-menu__toggle eona-menu__toggle--kebab" aria-label={props.label.clone()}>
                <span aria-hidden="true">{ "\u{22EE}" }</span>
            </summary>
        },
    };
    html! {
        <details class={props.align.class()} id={props.id.clone()} open={props.open}>
            { summary }
            <ul class="eona-menu__list">
                { for props.items.iter().map(|i| {
                    let class = if i.danger { "eona-menu__item eona-menu__item--danger" } else { "eona-menu__item" };
                    let check = if i.check.has_box() {
                        html! { <span class="eona-menu__check" aria-hidden="true"></span> }
                    } else {
                        html! {}
                    };
                    let inner = match (&i.href, i.disabled) {
                        (Some(href), false) => html! {
                            <a class={class} href={href.clone()} data-action={i.action.clone()}>{ check }{ i.label.clone() }</a>
                        },
                        _ => html! {
                            <button type="button" class={class} data-action={i.action.clone()} disabled={i.disabled} aria-pressed={i.check.pressed()}>{ check }{ i.label.clone() }</button>
                        },
                    };
                    html! { <li class="eona-menu__entry">{ inner }</li> }
                }) }
            </ul>
        </details>
    }
}
