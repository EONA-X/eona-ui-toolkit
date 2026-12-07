//! `@eona-x/ui-toolkit-menu` (packages/menu) owns the `eona-menu` BEM block and
//! its other classes. `assets/components.css` may only style the `.site-header*`
//! and `.pill-btn*` rules the menu README says come from it. A component that
//! reuses a menu class restyles the fixed top menu on every page that loads
//! components.css.
use eona_ui_toolkit::{
    ActionMenu, ActionMenuItem, MenuAlign, MenuItemCheck, MenuToggle, COMPONENTS_CSS,
};
use std::collections::BTreeSet;
use yew::prelude::*;

const MENU_CSS: &str = include_str!("../packages/menu/menu.css");
const MENU_RENDER_JS: &str = include_str!("../packages/menu/src/render.js");

/// Classes the menu package shares with components.css by design.
fn is_shared(c: &str) -> bool {
    c.starts_with("site-header") || c.starts_with("pill-btn")
}

fn is_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        match rest[i..].find("*/") {
            Some(j) => rest = &rest[i + j + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// `.name` tokens in a stylesheet (selectors and values alike).
fn css_classes(css: &str) -> BTreeSet<String> {
    let css = strip_comments(css);
    let mut out = BTreeSet::new();
    let b: Vec<char> = css.chars().collect();
    for i in 0..b.len() {
        if b[i] == '.'
            && i + 1 < b.len()
            && b[i + 1].is_ascii_alphabetic()
            && (i == 0 || !is_name(b[i - 1]))
        {
            out.insert(b[i + 1..].iter().take_while(|c| is_name(**c)).collect());
        }
    }
    out
}

/// Class names in `class: '...'` literals plus every `eona-menu*` token.
fn js_classes(js: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, _) in js.match_indices("class: '") {
        let rest = &js[i + 8..];
        let lit = &rest[..rest.find('\'').unwrap()];
        for c in lit.split_whitespace() {
            // dynamic concatenations like 'site-header__actions--' are prefixes
            out.insert(c.to_owned());
        }
    }
    for (i, _) in js.match_indices("eona-menu") {
        out.insert(js[i..].chars().take_while(|c| is_name(*c)).collect());
    }
    out
}

fn menu_classes() -> BTreeSet<String> {
    let mut s = css_classes(MENU_CSS);
    s.extend(js_classes(MENU_RENDER_JS));
    s.retain(|c| !is_shared(c) && !c.starts_with("is-") && c != "wrap" && !c.ends_with("--"));
    s
}

#[test]
fn menu_class_set_is_collected() {
    let m = menu_classes();
    for c in [
        "eona-menu",
        "eona-menu__toggle",
        "eona-menu__list",
        "eona-menu__item",
    ] {
        assert!(m.contains(c), "menu class set missing {c}: {m:?}");
    }
}

#[test]
fn components_css_does_not_use_menu_classes() {
    let used = css_classes(COMPONENTS_CSS);
    let clash: Vec<_> = menu_classes()
        .into_iter()
        .filter(|c| used.contains(c))
        .collect();
    assert!(
        clash.is_empty(),
        "components.css uses @eona-x/ui-toolkit-menu classes: {clash:?}"
    );
}

fn html_classes(h: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, _) in h.match_indices("class=\"") {
        let rest = &h[i + 7..];
        for c in rest[..rest.find('"').unwrap()].split_whitespace() {
            out.insert(c.to_owned());
        }
    }
    out
}

#[derive(Properties)]
struct Probe {
    f: fn() -> Html,
}
impl PartialEq for Probe {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
#[function_component]
fn Host(p: &Probe) -> Html {
    (p.f)()
}

#[tokio::test]
async fn ssr_markup_does_not_emit_menu_classes() {
    let h = yew::ServerRenderer::<Host>::with_props(|| Probe {
        f: || {
            html! { <>
                <ActionMenu id="a" label="L">
                    <ActionMenuItem label="V" action="v" href="/v" />
                    <ActionMenuItem label="C" action="c" check={MenuItemCheck::Checked} />
                    <ActionMenuItem label="D" action="d" danger=true />
                </ActionMenu>
                <ActionMenu id="b" label="K" toggle={MenuToggle::Kebab} align={MenuAlign::End} open=true>
                    <ActionMenuItem label="O" action="o" />
                </ActionMenu>
            </> }
        },
    })
    .hydratable(false)
    .render()
    .await;
    let used = html_classes(&h);
    let clash: Vec<_> = menu_classes()
        .into_iter()
        .filter(|c| used.contains(c))
        .collect();
    assert!(
        clash.is_empty(),
        "SSR markup emits menu classes {clash:?}: {h}"
    );
}
