//! Nav bundle (eona-x/backlog#1462): Tabs, TabPanel, ActionMenu, Breadcrumb.
use eona_ui_toolkit::{
    ActionMenu, ActionMenuItem, Breadcrumb, BreadcrumbItem, COMPONENTS_CSS, MenuAlign,
    MenuItemCheck, MenuToggle, TabItem, TabPanel, Tabs,
};
use yew::prelude::*;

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

async fn render(f: fn() -> Html) -> String {
    yew::ServerRenderer::<Host>::with_props(move || Probe { f })
        .hydratable(false)
        .render()
        .await
}

fn tab(name: &str, selected: bool, disabled: bool) -> TabItem {
    TabItem {
        name: name.to_owned().into(),
        label: name.to_uppercase().into(),
        selected,
        disabled,
    }
}

fn item(label: &str, action: &str) -> ActionMenuItem {
    ActionMenuItem {
        label: label.to_owned().into(),
        action: action.to_owned().into(),
        href: None,
        check: MenuItemCheck::None,
        disabled: false,
        danger: false,
    }
}

// ---- Tabs

#[tokio::test]
async fn tabs_default_and_wiring() {
    let h = render(|| {
        html! {
            <Tabs id="t" label="Asset" tabs={vec![tab("a", true, false), tab("b", false, true)]}>
                <TabPanel tabs_id="t" tab="a" selected=true>{"A"}</TabPanel>
                <TabPanel tabs_id="t" tab="b">{"B"}</TabPanel>
            </Tabs>
        }
    })
    .await;
    assert!(h.contains(r#"<div id="t" class="eona-tabs">"#), "{h}");
    assert!(
        h.contains(r#"<div role="tablist" aria-label="Asset" class="eona-tabs__list">"#),
        "{h}"
    );
    assert!(h.contains(r#"id="t-tab-a""#) && h.contains(r#"aria-controls="t-panel-a""#));
    assert!(h.contains(r#"id="t-tab-b""#) && h.contains(r#"aria-controls="t-panel-b""#));
    assert!(h.contains(r#"aria-selected="true""#) && h.contains(r#"aria-selected="false""#));
    assert!(h.contains(r#"tabindex="0""#) && h.contains(r#"tabindex="-1""#));
    assert!(h.contains(r#"data-tab="a""#) && h.contains(r#"data-tab="b""#));
    assert_eq!(h.matches(r#"disabled="disabled""#).count(), 1, "{h}");
    assert!(h.contains(r#"type="button""#) && h.contains(r#"role="tab""#));
    // Every wiring target exists.
    for id in ["t-panel-a", "t-panel-b"] {
        assert!(h.contains(&format!(r#"id="{id}""#)), "{id}");
    }
    for id in ["t-tab-a", "t-tab-b"] {
        assert!(h.contains(&format!(r#"id="{id}""#)), "{id}");
        assert!(h.contains(&format!(r#"aria-labelledby="{id}""#)), "{id}");
    }
    // Panels: hidden iff not selected.
    assert_eq!(h.matches(r#"hidden="hidden""#).count(), 1, "{h}");
    assert!(h.contains(r#"role="tabpanel""#) && h.contains(r#"tabindex="0""#));
}

#[tokio::test]
async fn tabs_zero_tabs_renders_empty_tablist() {
    let h = render(|| html! { <Tabs id="t" label="L" tabs={Vec::<TabItem>::new()} /> }).await;
    assert!(h.contains(r#"role="tablist""#));
    assert!(!h.contains("role=\"tab\""), "{h}");
}

#[tokio::test]
async fn tab_panel_default_is_hidden() {
    let h = render(|| html! { <TabPanel tabs_id="x" tab="y">{"p"}</TabPanel> }).await;
    assert!(h.contains(r#"class="eona-tabs__panel""#), "{h}");
    assert!(h.contains(r#"id="x-panel-y""#) && h.contains(r#"aria-labelledby="x-tab-y""#));
    assert!(h.contains(r#"data-tab="y""#) && h.contains("hidden"));
}

// ---- ActionMenu

#[tokio::test]
async fn menu_label_default() {
    let h = render(|| {
        html! { <ActionMenu id="m" label="Filter" items={vec![item("One", "one")]} /> }
    })
    .await;
    assert!(h.contains(r#"<details id="m" class="eona-menu">"#), "{h}");
    assert!(
        h.contains(r#"<summary class="eona-menu__toggle">Filter<span aria-hidden="true" class="eona-menu__caret">"#),
        "{h}"
    );
    assert!(h.contains(r#"class="eona-menu__caret""#), "{h}");
    assert!(!h.contains("aria-label"), "{h}");
    assert!(!h.contains(" open"), "{h}");
    assert!(h.contains(r#"<ul class="eona-menu__list">"#));
    assert!(h.contains(r#"<li class="eona-menu__entry">"#));
    assert!(
        h.contains(
            r#"<button type="button" data-action="one" class="eona-menu__item">One</button>"#
        ),
        "{h}"
    );
    assert!(!h.contains("role=\"menu"), "{h}");
    assert!(!h.contains("aria-pressed") && !h.contains("eona-menu__check"));
}

#[tokio::test]
async fn menu_kebab_end_open() {
    let h = render(|| {
        html! { <ActionMenu id="m" label="Row actions" toggle={MenuToggle::Kebab} align={MenuAlign::End} open=true items={vec![item("One", "one")]} /> }
    })
    .await;
    assert!(h.contains(r#"class="eona-menu eona-menu--end""#), "{h}");
    assert!(h.contains(" open"), "{h}");
    assert!(
        h.contains(r#"eona-menu__toggle eona-menu__toggle--kebab"#),
        "{h}"
    );
    assert!(h.contains(r#"aria-label="Row actions""#), "{h}");
    assert!(h.contains("⋮"), "{h}");
    assert!(!h.contains("eona-menu__caret"), "{h}");
}

#[tokio::test]
async fn menu_item_variants() {
    let h = render(|| {
        let mut link = item("View", "view");
        link.href = Some("/v".into());
        let mut dis_link = item("Edit", "edit");
        dis_link.href = Some("/e".into());
        dis_link.disabled = true;
        let mut checked = item("C", "c");
        checked.check = MenuItemCheck::Checked;
        let mut unchecked = item("U", "u");
        unchecked.check = MenuItemCheck::Unchecked;
        let mut danger = item("Del", "del");
        danger.danger = true;
        html! { <ActionMenu id="m" label="L" items={vec![link, dis_link, checked, unchecked, danger]} /> }
    })
    .await;
    assert!(
        h.contains(r#"<a href="/v" data-action="view" class="eona-menu__item">View</a>"#),
        "{h}"
    );
    assert!(!h.contains(r#"href="/e""#), "{h}");
    assert!(
        h.contains(r#"data-action="edit" disabled="disabled""#),
        "{h}"
    );
    assert!(
        h.contains(r#"aria-pressed="true""#) && h.contains(r#"aria-pressed="false""#),
        "{h}"
    );
    assert_eq!(
        h.matches(r#"<span aria-hidden="true" class="eona-menu__check">"#)
            .count(),
        2,
        "{h}"
    );
    assert!(h.contains("eona-menu__item eona-menu__item--danger"), "{h}");
    assert!(!h.contains("role=\"menu"), "{h}");
}

// ---- Breadcrumb

#[tokio::test]
async fn breadcrumb_variants() {
    let h = render(|| {
        html! { <Breadcrumb items={vec![
            BreadcrumbItem { label: "Home".into(), href: Some("/".into()), current: false },
            BreadcrumbItem { label: "Plain".into(), href: None, current: false },
            BreadcrumbItem { label: "Here".into(), href: Some("/x".into()), current: true },
        ]} /> }
    })
    .await;
    assert!(
        h.contains(r#"<nav aria-label="Breadcrumb" class="eona-breadcrumb">"#),
        "{h}"
    );
    assert!(h.contains(r#"<ol class="eona-breadcrumb__list">"#));
    assert_eq!(
        h.matches(r#"<li class="eona-breadcrumb__item">"#).count(),
        3
    );
    assert!(
        h.contains(r#"<a href="/" class="eona-breadcrumb__link">Home</a>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<span class="eona-breadcrumb__text">Plain</span>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<span aria-current="page" class="eona-breadcrumb__current">Here</span>"#),
        "{h}"
    );
    assert!(!h.contains(r#"href="/x""#), "{h}");
}

#[tokio::test]
async fn breadcrumb_custom_label() {
    let h = render(
        || html! { <Breadcrumb label="Fil d'Ariane" items={Vec::<BreadcrumbItem>::new()} /> },
    )
    .await;
    assert!(
        h.contains("aria-label=\"Fil d&#39;Ariane\"") || h.contains("aria-label=\"Fil d'Ariane\""),
        "{h}"
    );
}

// ---- CSS

#[test]
fn emitted_classes_are_defined() {
    for c in [
        "eona-tabs",
        "eona-tabs__list",
        "eona-tabs__tab",
        "eona-tabs__panel",
        "eona-menu",
        "eona-menu--end",
        "eona-menu__toggle",
        "eona-menu__toggle--kebab",
        "eona-menu__caret",
        "eona-menu__list",
        "eona-menu__entry",
        "eona-menu__item",
        "eona-menu__item--danger",
        "eona-menu__check",
        "eona-breadcrumb",
        "eona-breadcrumb__list",
        "eona-breadcrumb__item",
        "eona-breadcrumb__link",
        "eona-breadcrumb__text",
        "eona-breadcrumb__current",
    ] {
        assert!(COMPONENTS_CSS.contains(&format!(".{c}")), "missing .{c}");
    }
}

#[test]
fn nav_block_lint() {
    let s = COMPONENTS_CSS;
    let a = s
        .find("/* ==== app:nav (eona-x/backlog#1462) ==== */")
        .expect("start");
    let b = s.find("/* ==== /app:nav ==== */").expect("end");
    let blk = &s[a..b];
    let blk = &blk[blk.find('\n').unwrap()..];
    let bytes = blk.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        if c == b'#' {
            assert!(
                !bytes.get(i + 1).is_some_and(|d| d.is_ascii_hexdigit()),
                "hex at {i}"
            );
        }
    }
    for bad in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!blk.contains(bad), "{bad}");
    }
    assert!(blk.contains(":focus-visible"));
    assert!(blk.contains("prefers-reduced-motion"));
}
