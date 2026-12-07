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

/// One column heading (`<th scope="col">`) of a [`crate::DataTable`].
#[derive(Properties, PartialEq)]
pub struct DataTableHeadingProps {
    /// Exposed as `data-sort` on the sort button.
    pub name: AttrValue,
    pub label: AttrValue,
    #[prop_or(DataTableSort::NotSortable)]
    pub sort: DataTableSort,
    #[prop_or_default]
    pub numeric: bool,
    /// Keeps the label for assistive technology only (icon or action columns).
    #[prop_or_default]
    pub label_hidden: bool,
}

#[function_component(DataTableHeading)]
pub fn data_table_heading(props: &DataTableHeadingProps) -> Html {
    let class = if props.numeric {
        "eona-table__th eona-table__th--numeric"
    } else {
        "eona-table__th"
    };
    let label = if props.label_hidden {
        html! { <span class="sr-only">{ props.label.clone() }</span> }
    } else {
        html! { { props.label.clone() } }
    };
    match props.sort {
        DataTableSort::NotSortable => html! { <th scope="col" class={class}>{ label }</th> },
        _ => html! {
            <th scope="col" class={class} aria-sort={props.sort.attr()}>
                <button type="button" class="eona-table__sort" data-sort={props.name.clone()}>
                    { label }<span class="eona-table__sort-icon" aria-hidden="true"></span>
                </button>
            </th>
        },
    }
}
