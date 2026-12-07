use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum SkeletonShape {
    Line,
    Block,
    Circle,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SkeletonWidth {
    Full,
    ThreeQuarters,
    Half,
    Quarter,
}

impl SkeletonShape {
    fn class(self) -> &'static str {
        match self {
            SkeletonShape::Line => "eona-skeleton--line",
            SkeletonShape::Block => "eona-skeleton--block",
            SkeletonShape::Circle => "eona-skeleton--circle",
        }
    }
}

impl SkeletonWidth {
    fn class(self) -> &'static str {
        match self {
            SkeletonWidth::Full => "eona-skeleton--w-100",
            SkeletonWidth::ThreeQuarters => "eona-skeleton--w-75",
            SkeletonWidth::Half => "eona-skeleton--w-50",
            SkeletonWidth::Quarter => "eona-skeleton--w-25",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SkeletonProps {
    #[prop_or(SkeletonShape::Line)]
    pub shape: SkeletonShape,
    /// Ignored by `Circle`.
    #[prop_or(SkeletonWidth::Full)]
    pub width: SkeletonWidth,
}

/// A loading placeholder. It is `aria-hidden`: the loading container must carry
/// `aria-busy="true"`, or a `Spinner` must provide the announcement.
#[function_component(Skeleton)]
pub fn skeleton(props: &SkeletonProps) -> Html {
    html! {
        <span class={format!("eona-skeleton {} {}", props.shape.class(), props.width.class())} aria-hidden="true"></span>
    }
}
