use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DataTableRowProps {
    pub children: Children,
    /// Exposed as `data-row` so a host can resolve the clicked row.
    #[prop_or_default]
    pub row_id: Option<AttrValue>,
}

/// A body row of a [`DataTable`](crate::DataTable).
#[function_component(DataTableRow)]
pub fn data_table_row(props: &DataTableRowProps) -> Html {
    html! {
        <tr class="eona-table__row" data-row={props.row_id.clone()}>{ for props.children.iter() }</tr>
    }
}
