use yew::prelude::*;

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

/// One entry of an [`crate::ActionMenu`].
#[derive(Properties, PartialEq)]
pub struct ActionMenuItemProps {
    pub label: AttrValue,
    /// Value of `data-action`, resolved by the host.
    pub action: AttrValue,
    /// Renders a link when set and the item is not disabled.
    #[prop_or_default]
    pub href: Option<AttrValue>,
    #[prop_or(MenuItemCheck::None)]
    pub check: MenuItemCheck,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub danger: bool,
}

#[function_component(ActionMenuItem)]
pub fn action_menu_item(props: &ActionMenuItemProps) -> Html {
    let class = if props.danger {
        "eona-action-menu__item eona-action-menu__item--danger"
    } else {
        "eona-action-menu__item"
    };
    let check = if props.check.has_box() {
        html! { <span class="eona-action-menu__check" aria-hidden="true"></span> }
    } else {
        html! {}
    };
    let inner = match (&props.href, props.disabled) {
        (Some(href), false) => html! {
            <a class={class} href={href.clone()} data-action={props.action.clone()}>{ check }{ props.label.clone() }</a>
        },
        _ => html! {
            <button type="button" class={class} data-action={props.action.clone()} disabled={props.disabled} aria-pressed={props.check.pressed()}>{ check }{ props.label.clone() }</button>
        },
    };
    html! { <li class="eona-action-menu__entry">{ inner }</li> }
}
