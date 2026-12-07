use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DataTableHeadProps {
    /// [`crate::DataTableHeading`]s.
    #[prop_or_default]
    pub children: Children,
}

/// The `<thead>` of a [`crate::DataTable`], with its single header row.
#[function_component(DataTableHead)]
pub fn data_table_head(props: &DataTableHeadProps) -> Html {
    html! { <thead><tr>{ for props.children.iter() }</tr></thead> }
}
