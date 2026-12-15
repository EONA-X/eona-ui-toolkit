use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ChartRowProps {
    /// `ScoreDonut`s or `MetricTile`s; laid out at one shared height.
    #[prop_or_default]
    pub children: Children,
}

/// `.chart-row` — a wrapping row of chart cards that share one height.
#[function_component(ChartRow)]
pub fn chart_row(props: &ChartRowProps) -> Html {
    html! { <div class="chart-row">{ for props.children.iter() }</div> }
}
