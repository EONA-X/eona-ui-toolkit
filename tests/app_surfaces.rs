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

#[tokio::test]
async fn dataset_card_with_href_is_a_link() {
    let h = render(|| {
        html! { <DatasetCard title="T" initial="T" href="/d" action_label="Open" /> }
    })
    .await;
    assert!(
        h.starts_with(r#"<a href="/d" class="dataset-card">"#),
        "{h}"
    );
    assert!(h.ends_with("</a>"), "{h}");
    assert!(
        h.contains(r#"<span class="dataset-card__action">Open</span>"#),
        "{h}"
    );
    assert!(!h.contains("dataset-card--static"), "{h}");
}

#[tokio::test]
async fn dataset_card_without_href_is_static() {
    let h = render(|| {
        html! { <DatasetCard title="T" initial="T" action_label="Open" publisher="P" /> }
    })
    .await;
    assert!(
        h.starts_with(
            r#"<div class="dataset-card dataset-card--static"><div class="dataset-card__media">"#
        ),
        "{h}"
    );
    assert!(h.ends_with("</div>"), "{h}");
    assert!(!h.contains("<a "), "{h}");
    assert!(!h.contains("href"), "{h}");
    assert!(
        h.contains(r#"<p class="dataset-card__publisher">P</p>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<span class="dataset-card__action">Open</span>"#),
        "{h}"
    );
}

#[tokio::test]
async fn card_footer_alignment() {
    let h = render(|| html! { <CardFooter>{"x"}</CardFooter> }).await;
    assert_eq!(
        h,
        r#"<div class="eona-card__footer eona-card__footer--end">x</div>"#
    );
    let h =
        render(|| html! { <CardFooter align={CardFooterAlign::Start}>{"x"}</CardFooter> }).await;
    assert_eq!(
        h,
        r#"<div class="eona-card__footer eona-card__footer--start">x</div>"#
    );
    let h =
        render(|| html! { <CardFooter align={CardFooterAlign::Center}>{"x"}</CardFooter> }).await;
    assert_eq!(
        h,
        r#"<div class="eona-card__footer eona-card__footer--center">x</div>"#
    );
}

#[tokio::test]
async fn card_composition_with_footer() {
    let h =
        render(|| html! { <Card><CardBody>{"b"}</CardBody><CardFooter>{"f"}</CardFooter></Card> })
            .await;
    assert_eq!(
        h,
        r#"<section class="eona-card"><div class="eona-card__body">b</div><div class="eona-card__footer eona-card__footer--end">f</div></section>"#
    );
}
