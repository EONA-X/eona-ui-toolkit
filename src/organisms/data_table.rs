use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DataTableStatus {
    Ready,
    Loading,
    Empty,
}

/// Table frame: caption, density, loading and empty states. The head and rows
/// are children ([`crate::DataTableHead`], [`crate::DataTableBody`]), not list
/// props, so the React/Svelte generator keeps every structural axis of this
/// component in a small render matrix.
#[derive(Properties, PartialEq)]
pub struct DataTableProps {
    /// [`crate::DataTableHead`] then [`crate::DataTableBody`].
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub caption: Option<AttrValue>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or(DataTableStatus::Ready)]
    pub status: DataTableStatus,
    /// Replaces the default "Loading…" / "No items" text.
    #[prop_or_default]
    pub status_text: Option<AttrValue>,
}

#[function_component(DataTable)]
pub fn data_table(props: &DataTableProps) -> Html {
    let class = if props.compact {
        "eona-table eona-table--compact"
    } else {
        "eona-table"
    };
    let busy = match props.status {
        DataTableStatus::Loading => Some("true"),
        _ => None,
    };
    let status = match props.status {
        DataTableStatus::Ready => html! {},
        DataTableStatus::Loading => html! {
            <p class="eona-table__status eona-table__status--loading" role="status">
                { props.status_text.clone().unwrap_or(AttrValue::Static("Loading…")) }
            </p>
        },
        DataTableStatus::Empty => html! {
            <p class="eona-table__status eona-table__status--empty" role="status">
                { props.status_text.clone().unwrap_or(AttrValue::Static("No items")) }
            </p>
        },
    };
    html! {
        <div class="eona-table-wrap">
            <table class={class} aria-busy={busy}>
                if let Some(caption) = &props.caption {
                    <caption class="sr-only">{ caption.clone() }</caption>
                }
                { for props.children.iter() }
            </table>
            { status }
        </div>
    }
}
