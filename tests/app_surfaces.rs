//! Card surface, heading levels and layout classes of the application primitives.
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
async fn card_composition() {
    let h = render(|| html! { <Card><CardBody>{"x"}</CardBody></Card> }).await;
    assert_eq!(
        h,
        r#"<section class="eona-card"><div class="eona-card__body">x</div></section>"#
    );
}

#[tokio::test]
async fn card_header_level_and_actions() {
    let h = render(|| html! { <CardHeader title="T" level={HeadingLevel::H4} /> }).await;
    assert!(h.contains(r#"<h4 class="eona-card__title">T</h4>"#), "{h}");
    let h = render(|| html! { <CardHeader title="T" /> }).await;
    assert!(h.contains(r#"<h3 class="eona-card__title">T</h3>"#), "{h}");
    let h = render(|| html! { <CardHeader title="T"><a href="/e">{"Edit"}</a></CardHeader> }).await;
    assert!(
        h.contains(r#"<div class="eona-card__actions"><a href="/e">Edit</a></div>"#),
        "{h}"
    );
    assert!(h.starts_with("<header"), "{h}");
}

#[tokio::test]
async fn empty_state_heading_level() {
    let h =
        render(|| html! { <EmptyState title="None" level={HeadingLevel::H4}></EmptyState> }).await;
    assert!(
        h.contains(r#"<h4 class="eona-empty__title">None</h4>"#),
        "{h}"
    );
}

#[test]
fn layout_classes_are_defined() {
    for c in [
        ".eona-stack",
        ".eona-split",
        ".eona-cluster",
        ".eona-gallery",
        ".eona-center",
        ".eona-card",
        ".eona-card__title",
        ".eona-card__body",
        ".eona-card__actions",
    ] {
        assert!(COMPONENTS_CSS.contains(c), "{c}");
    }
}
