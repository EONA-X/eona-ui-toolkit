//! `ChartRow` and the `bordered` switch shared by `ScoreDonut` and `MetricTile`.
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
async fn chart_row_wraps_children() {
    let h = render(|| html! { <ChartRow>{"x"}</ChartRow> }).await;
    assert_eq!(h, r#"<div class="chart-row">x</div>"#);
}

#[tokio::test]
async fn metric_tile_is_bordered_by_default() {
    let h = render(|| html! { <MetricTile label="L" value="V" /> }).await;
    assert_eq!(
        h,
        r#"<div class="metric-tile"><span class="metric-tile__label">L</span><span class="metric-tile__value">V</span></div>"#
    );
}

#[tokio::test]
async fn metric_tile_bordered_false_adds_borderless() {
    let h = render(|| html! { <MetricTile label="L" value="V" bordered={false} /> }).await;
    assert!(h.starts_with(r#"<div class="metric-tile metric-tile--borderless">"#), "{h}");
    let h = render(|| html! { <MetricTile label="L" value="V" bordered={true} /> }).await;
    assert!(!h.contains("--borderless"), "{h}");
}

#[tokio::test]
async fn score_donut_has_no_border_by_default() {
    let h = render(|| {
        let a = donut_arc(0.842);
        html! { <ScoreDonut dash_array={a.dash_array} band={a.band} label={a.label} caption="C" /> }
    })
    .await;
    assert!(h.starts_with(r#"<figure class="chart-donut">"#), "{h}");
    assert!(!h.contains("chart-donut--bordered"), "{h}");
}

#[tokio::test]
async fn score_donut_bordered_adds_modifier() {
    let h = render(|| {
        let a = donut_arc(0.842);
        html! { <ScoreDonut dash_array={a.dash_array} band={a.band} label={a.label} caption="C" bordered={true} /> }
    })
    .await;
    assert!(h.starts_with(r#"<figure class="chart-donut chart-donut--bordered">"#), "{h}");
}

fn rule(sel: &str) -> &'static str {
    let key = format!("\n{sel} {{");
    let i = COMPONENTS_CSS.find(&key).unwrap_or_else(|| panic!("no rule {sel}"));
    let rest = &COMPONENTS_CSS[i..];
    &rest[..rest.find('}').unwrap()]
}

#[test]
fn new_classes_have_rules() {
    let row = rule(".chart-row");
    for d in ["display: flex", "flex-wrap: wrap", "gap:", "align-items: stretch"] {
        assert!(row.contains(d), "{d} missing from .chart-row");
    }
    assert!(rule(".metric-tile__delta").contains("margin-top: auto"));
    assert!(rule(".chart-donut").contains("justify-content: flex-start"));
    let b = rule(".chart-donut--bordered");
    for d in ["var(--eona-border-subtle)", "var(--eona-radius-card)", "var(--eona-surface-raised)"] {
        assert!(b.contains(d), "{d} missing from .chart-donut--bordered");
    }
    rule(".metric-tile--borderless");
    for s in [".chart-row", ".metric-tile__delta", ".chart-donut--bordered", ".metric-tile--borderless"] {
        assert!(!rule(s).contains('#'), "{s} uses a literal colour");
    }
}
