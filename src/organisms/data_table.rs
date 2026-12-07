use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DataTableSort {
    NotSortable,
    Unsorted,
    Ascending,
    Descending,
}

impl DataTableSort {
    fn attr(self) -> &'static str {
        match self {
            DataTableSort::NotSortable | DataTableSort::Unsorted => "none",
            DataTableSort::Ascending => "ascending",
            DataTableSort::Descending => "descending",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum DataTableStatus {
    Ready,
    Loading,
    Empty,
}

#[derive(Clone, PartialEq)]
pub struct DataTableColumn {
    /// Exposed as `data-sort` on the sort button.
    pub name: AttrValue,
    pub label: AttrValue,
    pub sort: DataTableSort,
    pub numeric: bool,
    /// Keeps the label for assistive technology only (icon or action columns).
    pub label_hidden: bool,
}

#[derive(Properties, PartialEq)]
pub struct DataTableProps {
    pub columns: Vec<DataTableColumn>,
    /// `DataTableRow`s.
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub caption: Option<AttrValue>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or(DataTableStatus::Ready)]
    pub status: DataTableStatus,
    #[prop_or_default]
    pub status_text: Option<AttrValue>,
}

fn head(c: &DataTableColumn) -> Html {
    let class = if c.numeric {
        "eona-table__th eona-table__th--numeric"
    } else {
        "eona-table__th"
    };
    let label = if c.label_hidden {
        html! { <span class="sr-only">{ c.label.clone() }</span> }
    } else {
        html! { { c.label.clone() } }
    };
    match c.sort {
        DataTableSort::NotSortable => html! { <th scope="col" class={class}>{ label }</th> },
        _ => html! {
            <th scope="col" class={class} aria-sort={c.sort.attr()}>
                <button type="button" class="eona-table__sort" data-sort={c.name.clone()}>
                    { label }<span class="eona-table__sort-icon" aria-hidden="true"></span>
                </button>
            </th>
        },
    }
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
                <thead><tr>{ for props.columns.iter().map(head) }</tr></thead>
                <tbody>{ for props.children.iter() }</tbody>
            </table>
            { status }
        </div>
    }
}
