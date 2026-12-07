//! Data bundle of the application primitives (eona-x/backlog#1462, phase 0).

use eona_ui_toolkit::{
    CopyableValue, DataTable, DataTableBody, DataTableCell, DataTableCellKind, DataTableHead,
    DataTableHeading, DataTableRow, DataTableSort, DataTableStatus, DescriptionItem,
    DescriptionLayout, DescriptionList, EmptyState, Pagination, PaginationItem, PaginationItemKind,
    COMPONENTS_CSS,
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

// ---------- DataTable ----------

#[tokio::test]
async fn table_default() {
    let h = render(|| {
        html! { <DataTable>
            <DataTableHead><DataTableHeading name="a" label="A" /></DataTableHead>
            <DataTableBody><tr><td>{"x"}</td></tr></DataTableBody>
        </DataTable> }
    })
    .await;
    assert!(
        h.starts_with(r#"<div class="eona-table-wrap"><table class="eona-table">"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<th scope="col" class="eona-table__th">A</th>"#),
        "{h}"
    );
    assert!(h.contains("<thead><tr>"));
    assert!(h.contains("<tbody><tr><td>x</td></tr></tbody>"));
    assert!(!h.contains("<caption"));
    assert!(!h.contains("<button"));
    assert!(!h.contains("aria-busy"));
    assert!(!h.contains("eona-table__status"));
    assert!(!h.contains("eona-table--compact"));
}

#[tokio::test]
async fn table_sort_variants() {
    let h = render(|| {
        html! { <DataTable><DataTableHead>
            <DataTableHeading name="u" label="U" sort={DataTableSort::Unsorted} />
            <DataTableHeading name="asc" label="ASC" sort={DataTableSort::Ascending} />
            <DataTableHeading name="desc" label="DESC" sort={DataTableSort::Descending} />
            <DataTableHeading name="n" label="N" />
        </DataTableHead></DataTable> }
    })
    .await;
    assert!(h.contains(r#"aria-sort="none" class="eona-table__th"><button type="button" data-sort="u" class="eona-table__sort">U<span aria-hidden="true" class="eona-table__sort-icon"></span></button>"#), "{h}");
    assert!(h.contains(r#"aria-sort="ascending" class="eona-table__th"><button type="button" data-sort="asc" class="eona-table__sort">"#), "{h}");
    assert!(h.contains(r#"aria-sort="descending" class="eona-table__th"><button type="button" data-sort="desc" class="eona-table__sort">"#), "{h}");
    assert_eq!(h.matches("<button").count(), 3);
    assert_eq!(h.matches(r#"scope="col""#).count(), 4);
}

#[tokio::test]
async fn table_numeric_and_hidden_label() {
    let h = render(|| {
        html! { <DataTable><DataTableHead>
            <DataTableHeading name="n" label="N" numeric=true />
            <DataTableHeading name="act" label="ACT" sort={DataTableSort::Unsorted} numeric=true label_hidden=true />
        </DataTableHead></DataTable> }
    })
    .await;
    assert!(
        h.contains(r#"class="eona-table__th eona-table__th--numeric">N</th>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"aria-sort="none" class="eona-table__th eona-table__th--numeric""#),
        "{h}"
    );
    assert!(h.contains(r#"<span class="sr-only">ACT</span>"#), "{h}");
    // A hidden label on a sortable column keeps the sort button around the span.
    assert!(
        h.contains(r#"data-sort="act" class="eona-table__sort"><span class="sr-only">ACT</span>"#),
        "{h}"
    );
}

#[tokio::test]
async fn table_caption_compact() {
    let h = render(|| {
        html! { <DataTable caption="Negotiations" compact=true></DataTable> }
    })
    .await;
    assert!(
        h.contains(r#"<caption class="sr-only">Negotiations</caption>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"class="eona-table eona-table--compact""#),
        "{h}"
    );
}

#[tokio::test]
async fn table_status() {
    let l = render(|| html! { <DataTable status={DataTableStatus::Loading}></DataTable> }).await;
    assert!(l.contains(r#"aria-busy="true""#), "{l}");
    assert!(l.contains(r#"<p role="status" class="eona-table__status eona-table__status--loading">Loading…</p>"#), "{l}");
    let e = render(|| html! { <DataTable status={DataTableStatus::Empty}></DataTable> }).await;
    assert!(
        e.contains(
            r#"<p role="status" class="eona-table__status eona-table__status--empty">No items</p>"#
        ),
        "{e}"
    );
    assert!(!e.contains("aria-busy"));
    let t = render(
        || html! { <DataTable status={DataTableStatus::Empty} status_text="Nothing"></DataTable> },
    )
    .await;
    assert!(t.contains(">Nothing</p>") && !t.contains("No items"), "{t}");
    let r = render(|| html! { <DataTable status_text="Nothing"></DataTable> }).await;
    assert!(
        !r.contains("role=\"status\"") && !r.contains("Nothing"),
        "{r}"
    );
}

// ---------- rows and cells ----------

#[tokio::test]
async fn row() {
    let a = render(|| html! { <DataTableRow>{"x"}</DataTableRow> }).await;
    assert_eq!(a, r#"<tr class="eona-table__row">x</tr>"#);
    let b = render(|| html! { <DataTableRow row_id="n-1">{"x"}</DataTableRow> }).await;
    assert_eq!(b, r#"<tr data-row="n-1" class="eona-table__row">x</tr>"#);
}

#[tokio::test]
async fn cells() {
    let d = render(|| html! { <DataTableCell>{"x"}</DataTableCell> }).await;
    assert_eq!(
        d,
        r#"<td class="eona-table__cell eona-table__cell--text">x</td>"#
    );
    let n = render(|| html! { <DataTableCell kind={DataTableCellKind::Numeric} label="Qty">{"1"}</DataTableCell> }).await;
    assert_eq!(
        n,
        r#"<td data-label="Qty" class="eona-table__cell eona-table__cell--numeric">1</td>"#
    );
    let m =
        render(|| html! { <DataTableCell kind={DataTableCellKind::Mono}>{"id"}</DataTableCell> })
            .await;
    assert!(
        m.contains("eona-table__cell--mono") && m.starts_with("<td"),
        "{m}"
    );
    let a = render(
        || html! { <DataTableCell kind={DataTableCellKind::Actions}>{"id"}</DataTableCell> },
    )
    .await;
    assert!(
        a.contains("eona-table__cell--actions") && a.starts_with("<td"),
        "{a}"
    );
    let r = render(|| html! { <DataTableCell kind={DataTableCellKind::RowHeader} label="Name">{"id"}</DataTableCell> }).await;
    assert_eq!(
        r,
        r#"<th scope="row" data-label="Name" class="eona-table__cell eona-table__cell--row-header">id</th>"#
    );
}

// ---------- Pagination ----------

#[tokio::test]
async fn pagination_default_and_disabled() {
    let h = render(|| {
        html! { <Pagination summary="1 – 10">
            <PaginationItem label="Previous" page="prev" kind={PaginationItemKind::Previous} disabled=true />
            <PaginationItem label="Next" page="next" kind={PaginationItemKind::Next} />
        </Pagination> }
    })
    .await;
    assert!(
        h.starts_with(r#"<nav aria-label="Pagination" class="eona-pagination">"#),
        "{h}"
    );
    assert!(h.contains(r#"<p class="eona-pagination__summary">1 – 10</p>"#));
    assert!(h.contains(r#"<li class="eona-pagination__edge"><button type="button" data-page="prev" disabled="disabled" class="eona-pagination__link eona-pagination__link--prev">Previous</button></li>"#), "{h}");
    assert!(h.contains(r#"<li class="eona-pagination__edge"><button type="button" data-page="next" class="eona-pagination__link eona-pagination__link--next">Next</button></li>"#), "{h}");
    assert_eq!(h.matches("<li").count(), 2);
}

#[tokio::test]
async fn pagination_pages() {
    let h = render(|| {
        html! { <Pagination label="Offers" summary="s">
            <PaginationItem label="P" page="p" kind={PaginationItemKind::Previous} />
            <PaginationItem label="2" page="2" current=true />
            <PaginationItem label="3" page="3" href="?p=3" />
            <PaginationItem label="4" page="4" href="?p=4" current=true />
            <PaginationItem label="N" page="n" kind={PaginationItemKind::Next} />
        </Pagination> }
    })
    .await;
    assert!(h.contains(r#"aria-label="Offers""#));
    assert!(h.contains(r#"<li><button type="button" data-page="2" aria-current="page" class="eona-pagination__link">2</button></li>"#), "{h}");
    assert!(
        h.contains(r#"<a href="?p=3" class="eona-pagination__link">3</a>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<a href="?p=4" aria-current="page" class="eona-pagination__link">4</a>"#),
        "{h}"
    );
    assert_eq!(h.matches("<li").count(), 5);
}

#[tokio::test]
async fn pagination_disabled_wins_over_href() {
    let h = render(|| {
        html! { <Pagination summary="s">
            <PaginationItem label="P" page="p" kind={PaginationItemKind::Previous} href="/x" disabled=true />
        </Pagination> }
    })
    .await;
    assert!(!h.contains("<a "), "{h}");
}

// ---------- DescriptionList ----------

#[tokio::test]
async fn dl_layouts() {
    let s = render(|| html! { <DescriptionList><DescriptionItem term="Id">{"7"}</DescriptionItem></DescriptionList> }).await;
    assert_eq!(
        s,
        r#"<dl class="eona-dl eona-dl--stacked"><div class="eona-dl__item"><dt class="eona-dl__term">Id</dt><dd class="eona-dl__description">7</dd></div></dl>"#
    );
    let h = render(|| html! { <DescriptionList layout={DescriptionLayout::Horizontal} compact=true></DescriptionList> }).await;
    assert_eq!(
        h,
        r#"<dl class="eona-dl eona-dl--horizontal eona-dl--compact"></dl>"#
    );
    let c = render(
        || html! { <DescriptionList layout={DescriptionLayout::Columns}></DescriptionList> },
    )
    .await;
    assert_eq!(c, r#"<dl class="eona-dl eona-dl--columns"></dl>"#);
}

// ---------- EmptyState ----------

#[tokio::test]
async fn empty_default_and_full() {
    let d = render(|| html! { <EmptyState title="None"></EmptyState> }).await;
    assert_eq!(
        d,
        r#"<div class="eona-empty"><h2 class="eona-empty__title">None</h2><div class="eona-empty__actions"></div></div>"#
    );
    let f = render(|| html! { <EmptyState title="None" body="Create one" icon="/i.svg" compact=true><a href="/n">{"New"}</a></EmptyState> }).await;
    assert!(f.starts_with(r#"<div class="eona-empty eona-empty--compact"><span aria-hidden="true" style="--eona-icon:url('/i.svg')" class="eona-empty__icon"></span>"#), "{f}");
    assert!(f.contains(r#"<p class="eona-empty__body">Create one</p>"#));
    assert!(f.contains(r#"<div class="eona-empty__actions"><a href="/n">New</a></div>"#));
}

// ---------- CopyableValue ----------

#[tokio::test]
async fn copyable() {
    let d = render(|| html! { <CopyableValue value="urn:abc" /> }).await;
    assert_eq!(
        d,
        r#"<span class="eona-copyable eona-copyable--truncate"><code title="urn:abc" class="eona-copyable__value">urn:abc</code><button type="button" data-copy="urn:abc" class="eona-copyable__copy">Copy</button></span>"#
    );
    let n = render(|| html! { <CopyableValue value="v" copyable=false truncate=false /> }).await;
    assert_eq!(
        n,
        r#"<span class="eona-copyable"><code title="v" class="eona-copyable__value">v</code></span>"#
    );
    let l = render(|| html! { <CopyableValue value="v" label="Id" copy_label="Copier" /> }).await;
    assert!(
        l.contains(r#"<span class="eona-copyable__label">Id</span>"#),
        "{l}"
    );
    assert!(l.contains(r#"data-copy="v" class="eona-copyable__copy">Copier<span class="sr-only"> Id</span></button>"#), "{l}");
}

// ---------- CSS ----------

#[tokio::test]
async fn every_emitted_class_is_defined_in_components_css() {
    let pages = [
        render(|| html! {
            <DataTable compact=true caption="c" status={DataTableStatus::Loading}>
                <DataTableHead><DataTableHeading name="a" label="A" sort={DataTableSort::Unsorted} /></DataTableHead>
                <DataTableBody>
                <DataTableRow row_id="1">
                    <DataTableCell kind={DataTableCellKind::RowHeader}>{"a"}</DataTableCell>
                    <DataTableCell kind={DataTableCellKind::Numeric}>{"a"}</DataTableCell>
                    <DataTableCell kind={DataTableCellKind::Mono}>{"a"}</DataTableCell>
                    <DataTableCell kind={DataTableCellKind::Actions}>{"a"}</DataTableCell>
                    <DataTableCell>{"a"}</DataTableCell>
                </DataTableRow>
                </DataTableBody>
            </DataTable>
        }).await,
        render(|| html! { <DataTable status={DataTableStatus::Empty}></DataTable> }).await,
        render(|| html! { <Pagination summary="s"><PaginationItem label="P" page="p" kind={PaginationItemKind::Previous} /><PaginationItem label="1" page="1" /><PaginationItem label="N" page="n" kind={PaginationItemKind::Next} /></Pagination> }).await,
        render(|| html! { <DescriptionList layout={DescriptionLayout::Horizontal} compact=true><DescriptionItem term="a">{"b"}</DescriptionItem></DescriptionList> }).await,
        render(|| html! { <DescriptionList layout={DescriptionLayout::Columns}></DescriptionList> }).await,
        render(|| html! { <EmptyState title="t" body="b" icon="/i.svg" compact=true>{"x"}</EmptyState> }).await,
        render(|| html! { <CopyableValue value="v" label="l" /> }).await,
    ];
    let mut checked = std::collections::BTreeSet::new();
    for html in &pages {
        for chunk in html.split(r#" class=""#).skip(1) {
            for class in chunk.split('"').next().unwrap().split_whitespace() {
                checked.insert(class.to_owned());
            }
        }
    }
    for class in &checked {
        assert!(
            COMPONENTS_CSS.contains(&format!(".{class}")),
            "app:data emits `.{class}`, which components.css does not define (eona-x/backlog#1462)"
        );
    }
    assert!(checked.contains("eona-table__sort") && checked.contains("eona-copyable__copy"));
}

fn block() -> &'static str {
    let marker = "/* ==== app:data (eona-x/backlog#1462) ==== */";
    let start = COMPONENTS_CSS.find(marker).expect("start marker") + marker.len();
    let end = COMPONENTS_CSS
        .find("/* ==== /app:data ==== */")
        .expect("end marker");
    &COMPONENTS_CSS[start..end]
}

#[test]
fn css_block_lint() {
    let b = block();
    assert!(
        b.len() > 500,
        "app:data block is empty (eona-x/backlog#1462)"
    );
    let bytes = b.as_bytes();
    for i in 0..bytes.len().saturating_sub(1) {
        assert!(
            !(bytes[i] == b'#' && (bytes[i + 1] as char).is_ascii_hexdigit()),
            "hex colour near {:?}",
            &b[i..(i + 8).min(b.len())]
        );
    }
    for bad in ["rgb(", "rgba(", "hsl("] {
        assert!(!b.contains(bad), "literal colour `{bad}`");
    }
    // ` white` / ` black` as keywords, not as a prefix of `white-space`.
    for kw in ["white", "black"] {
        for (i, _) in b.match_indices(&format!(" {kw}")) {
            let next = b[i + 1 + kw.len()..].chars().next();
            assert!(next == Some('-'), "colour keyword `{kw}`");
        }
    }
    assert!(b.contains(":focus-visible"));
    assert!(b.contains("prefers-reduced-motion") || !b.contains("transition"));
}
