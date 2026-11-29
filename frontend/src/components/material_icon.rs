use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MaterialIconProps {
    pub name: AttrValue,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(MaterialIcon)]
pub fn material_icon(props: &MaterialIconProps) -> Html {
    html! {
        <span
            class={classes!("material-icon", props.class.clone())}
            style={format!("--material-icon: url('/icons/{}.svg')", props.name)}
            aria-hidden="true"
        />
    }
}
