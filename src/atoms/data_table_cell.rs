use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DataTableCellKind {
    Text,
    Numeric,
    Mono,
    Actions,
    RowHeader,
}

impl DataTableCellKind {
    fn class(self) -> &'static str {
        match self {
            DataTableCellKind::Text => "eona-table__cell eona-table__cell--text",
            DataTableCellKind::Numeric => "eona-table__cell eona-table__cell--numeric",
            DataTableCellKind::Mono => "eona-table__cell eona-table__cell--mono",
            DataTableCellKind::Actions => "eona-table__cell eona-table__cell--actions",
            DataTableCellKind::RowHeader => "eona-table__cell eona-table__cell--row-header",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DataTableCellProps {
    pub children: Children,
    #[prop_or(DataTableCellKind::Text)]
    pub kind: DataTableCellKind,
    /// Column label, shown before the value in the stacked mobile layout.
    #[prop_or_default]
    pub label: Option<AttrValue>,
}

/// A cell of a [`DataTableRow`](crate::DataTableRow). `RowHeader` renders a `<th scope="row">`.
#[function_component(DataTableCell)]
pub fn data_table_cell(props: &DataTableCellProps) -> Html {
    let class = props.kind.class();
    match props.kind {
        DataTableCellKind::RowHeader => html! {
            <th scope="row" class={class} data-label={props.label.clone()}>{ for props.children.iter() }</th>
        },
        _ => html! {
            <td class={class} data-label={props.label.clone()}>{ for props.children.iter() }</td>
        },
    }
}
