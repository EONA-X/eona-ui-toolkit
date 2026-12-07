use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DataTableBodyProps {
    /// [`crate::DataTableRow`]s.
    #[prop_or_default]
    pub children: Children,
}

/// The `<tbody>` of a [`crate::DataTable`].
#[function_component(DataTableBody)]
pub fn data_table_body(props: &DataTableBodyProps) -> Html {
    html! { <tbody>{ for props.children.iter() }</tbody> }
}
