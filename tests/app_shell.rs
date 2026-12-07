//! Application shell primitives (eona-x/backlog#1462, bundle shell).
#![cfg(feature = "ssr")]

use eona_ui_toolkit::*;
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

#[tokio::test]
async fn shell_default_and_skip_link() {
    let h = render(|| html! { <AppShell><AppMain>{"x"}</AppMain></AppShell> }).await;
    assert!(
        h.contains(r##"<div data-sidebar="auto" class="eona-shell">"##),
        "{h}"
    );
    assert!(
        h.contains(r##"<a href="#main" class="eona-shell__skip">Skip to content</a>"##),
        "{h}"
    );
    assert!(
        h.contains(r##"<main id="main" tabindex="-1" class="eona-shell__main">x</main>"##),
        "{h}"
    );
}

#[tokio::test]
async fn shell_custom_main_id_and_label() {
    let h = render(|| html! {
        <AppShell main_id="content" skip_label="Aller au contenu"><AppMain id="content">{"x"}</AppMain></AppShell>
    }).await;
    assert!(
        h.contains(r##"href="#content" class="eona-shell__skip">Aller au contenu</a>"##),
        "{h}"
    );
    assert!(
        h.contains(r#"id="content" tabindex="-1" class="eona-shell__main""#),
        "{h}"
    );
}

#[tokio::test]
async fn shell_sidebar_values_and_contained() {
    let h = render(|| html! { <AppShell sidebar={ShellSidebar::Expanded}>{"x"}</AppShell> }).await;
    assert!(h.contains(r#"data-sidebar="expanded""#), "{h}");
    let h = render(|| html! { <AppShell sidebar={ShellSidebar::Collapsed}>{"x"}</AppShell> }).await;
    assert!(h.contains(r#"data-sidebar="collapsed""#), "{h}");
    let h = render(|| html! { <AppShell contained=true>{"x"}</AppShell> }).await;
    assert!(
        h.contains(r#"class="eona-shell eona-shell--contained""#),
        "{h}"
    );
}

#[tokio::test]
async fn masthead_without_toggle() {
    let h = render(|| html! { <AppMasthead product="Portal">{"act"}</AppMasthead> }).await;
    assert!(!h.contains("eona-shell__toggle"), "{h}");
    assert!(
        h.contains(r#"<header class="eona-shell__masthead">"#),
        "{h}"
    );
    assert!(h.contains(r#"<a href="/" class="eona-shell__brand"><img src="logo/logo-transparent.svg" alt="" class="eona-shell__logo"><span class="eona-shell__product">Portal</span></a>"#), "{h}");
    assert!(
        h.contains(r#"<div class="eona-shell__actions">act</div>"#),
        "{h}"
    );
}

#[tokio::test]
async fn masthead_toggle_wiring() {
    let h = render(|| html! { <AppMasthead product="P" sidebar_id="sb">{"a"}</AppMasthead> }).await;
    assert!(h.contains(r#"data-shell-toggle="sb""#), "{h}");
    assert!(h.contains(r#"aria-controls="sb""#), "{h}");
    assert!(h.contains(r#"aria-expanded="false""#), "{h}");
    assert!(h.contains(r#"aria-label="Toggle navigation""#), "{h}");
    assert!(h.contains(r#"type="button""#), "{h}");
    assert!(
        h.contains(r#"<span aria-hidden="true" class="eona-shell__toggle-bars"></span>"#),
        "{h}"
    );
    let h = render(|| html! { <AppMasthead product="P" sidebar_id="sb" sidebar_expanded=true home_href="/h" logo_src="l.svg" toggle_label="Menu">{"a"}</AppMasthead> }).await;
    assert!(h.contains(r#"aria-expanded="true""#), "{h}");
    assert!(
        h.contains(r#"href="/h""#)
            && h.contains(r#"src="l.svg""#)
            && h.contains(r#"aria-label="Menu""#),
        "{h}"
    );
}

#[tokio::test]
async fn sidebar_id_is_toggle_target() {
    let h = render(|| html! { <><AppMasthead product="P" sidebar_id="sb">{"a"}</AppMasthead><AppSidebar id="sb">{"s"}</AppSidebar></> }).await;
    assert!(
        h.contains(r#"<div id="sb" class="eona-shell__sidebar">s</div>"#),
        "{h}"
    );
    assert!(h.contains(r#"aria-controls="sb""#), "{h}");
}

#[tokio::test]
async fn sidenav_structure() {
    let h = render(|| html! { <SidebarNav>{"c"}</SidebarNav> }).await;
    assert!(
        h.contains(r#"<nav aria-label="Main navigation" class="eona-sidenav">c</nav>"#),
        "{h}"
    );
    let h = render(|| html! { <SidebarNav label="Principale">{"c"}</SidebarNav> }).await;
    assert!(h.contains(r#"aria-label="Principale""#), "{h}");
}

#[tokio::test]
async fn sidenav_group_title_optional() {
    let h = render(|| html! { <SidebarNavGroup>{"c"}</SidebarNavGroup> }).await;
    assert!(!h.contains("<h2"), "{h}");
    assert!(
        h.contains(
            r#"<div class="eona-sidenav__group"><ul class="eona-sidenav__list">c</ul></div>"#
        ),
        "{h}"
    );
    let h = render(|| html! { <SidebarNavGroup title="Provide">{"c"}</SidebarNavGroup> }).await;
    assert!(
        h.contains(r#"<h2 class="eona-sidenav__title">Provide</h2>"#),
        "{h}"
    );
}

#[tokio::test]
async fn sidenav_item_states() {
    let h = render(|| html! { <SidebarNavItem href="/a" label="A" /> }).await;
    assert!(
        h.contains(r#"<li class="eona-sidenav__item"><a href="/a" class="eona-sidenav__link">"#),
        "{h}"
    );
    assert!(
        !h.contains("aria-current") && !h.contains("eona-sidenav__icon"),
        "{h}"
    );
    assert!(
        h.contains(r#"<span class="eona-sidenav__label">A</span>"#),
        "{h}"
    );
    let h = render(|| html! { <SidebarNavItem href="/a" label="A" active=true icon="/p/x.svg" /> })
        .await;
    assert!(h.contains(r#"aria-current="page""#), "{h}");
    assert!(h.contains(r#"<span aria-hidden="true" style="--eona-icon:url('/p/x.svg')" class="eona-sidenav__icon"></span>"#), "{h}");
}

#[tokio::test]
async fn page_header_parts() {
    let h = render(|| html! { <PageHeader title="T">{"act"}</PageHeader> }).await;
    assert!(h.contains(r#"<header class="eona-page-header"><div class="eona-page-header__text"><h1 class="eona-page-header__title">T</h1></div><div class="eona-page-header__actions">act</div></header>"#), "{h}");
    let h = render(|| html! { <PageHeader title="T" description="D"></PageHeader> }).await;
    assert!(
        h.contains(r#"<p class="eona-page-header__description">D</p>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<div class="eona-page-header__actions"></div>"#),
        "{h}"
    );
}

#[tokio::test]
async fn toolbar_role_only_with_label() {
    let h = render(|| html! { <Toolbar>{"c"}</Toolbar> }).await;
    assert!(h.contains(r#"<div class="eona-toolbar">c</div>"#), "{h}");
    let h = render(|| html! { <Toolbar label="Filters">{"c"}</Toolbar> }).await;
    assert!(
        h.contains(r#"role="group""#) && h.contains(r#"aria-label="Filters""#),
        "{h}"
    );
}

#[tokio::test]
async fn toolbar_group_align() {
    let h = render(|| html! { <ToolbarGroup>{"c"}</ToolbarGroup> }).await;
    assert!(
        h.contains(r#"<div class="eona-toolbar__group">c</div>"#),
        "{h}"
    );
    let h = render(|| html! { <ToolbarGroup align={ToolbarAlign::End}>{"c"}</ToolbarGroup> }).await;
    assert!(
        h.contains(r#"class="eona-toolbar__group eona-toolbar__group--end""#),
        "{h}"
    );
}

fn block() -> &'static str {
    let css = COMPONENTS_CSS;
    let a = css
        .find("/* ==== app:shell (eona-x/backlog#1462) ==== */")
        .unwrap()
        + 50;
    let b = css.find("/* ==== /app:shell ==== */").unwrap();
    &css[a..b]
}

#[tokio::test]
async fn every_emitted_class_is_defined() {
    let h = render(|| html! {
        <AppShell contained=true>
            <AppMasthead product="P" sidebar_id="s">{"a"}</AppMasthead>
            <AppSidebar id="s"><SidebarNav>
                <SidebarNavGroup title="G"><SidebarNavItem href="/" label="L" icon="/i.svg" active=true /></SidebarNavGroup>
            </SidebarNav></AppSidebar>
            <AppMain>
                <PageHeader title="T" description="D">{"x"}</PageHeader>
                <Toolbar label="t"><ToolbarGroup align={ToolbarAlign::End}>{"x"}</ToolbarGroup></Toolbar>
            </AppMain>
        </AppShell>
    }).await;
    let mut n = 0;
    for part in h.split("class=\"").skip(1) {
        let classes = part.split('"').next().unwrap();
        for c in classes.split_whitespace() {
            n += 1;
            assert!(
                COMPONENTS_CSS.contains(&format!(".{c}")),
                "class {c} missing from CSS"
            );
        }
    }
    assert!(n > 20);
}

#[test]
fn css_block_lint() {
    let b = block();
    assert!(b.len() > 500);
    for (i, _) in b.match_indices('#') {
        let next = b[i + 1..].chars().next().unwrap_or(' ');
        assert!(
            !next.is_ascii_hexdigit(),
            "hex colour near {}",
            &b[i..i + 8.min(b.len() - i)]
        );
    }
    for bad in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!b.contains(bad), "{bad}");
    }
    assert!(b.contains(":focus-visible"));
}

/// The default shell hides its sidebar below 1024px (`data-sidebar="auto"`), so the
/// default toggle must not claim it is expanded: a host flipping state from
/// `aria-expanded` would otherwise swallow the first press on narrow screens.
#[tokio::test]
async fn default_shell_and_masthead_states_agree() {
    let shell = render(|| html! { <AppShell><AppMain>{"x"}</AppMain></AppShell> }).await;
    let bar = render(|| html! { <AppMasthead product="P" sidebar_id="sb">{"a"}</AppMasthead> }).await;
    assert!(shell.contains(r#"data-sidebar="auto""#), "{shell}");
    assert!(bar.contains(r#"aria-expanded="false""#), "{bar}");
}
