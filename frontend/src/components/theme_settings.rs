use crate::components::settings_controls::ColorInputRow;
use crate::logic::theme;
use serde_json::{json, Value};
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub settings: Value,
    pub on_change: Callback<Value>,
}

const THEME_COLORS: [(&str, &str); 5] = [
    ("--background", "Background"),
    ("--text", "Text"),
    ("--primary", "Primary"),
    ("--secondary", "Secondary"),
    ("--accent", "Accent"),
];

fn notify(message: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.alert_with_message(message);
    }
}

fn theme_options(settings: &Value, selected: &str) -> Vec<Html> {
    let mut options = theme::PRESETS
        .iter()
        .map(|(id, name)| {
            html! { <option value={*id} selected={*id == selected}>{*name}</option> }
        })
        .collect::<Vec<_>>();
    if let Some(themes) = settings.get("themes").and_then(Value::as_array) {
        options.extend(themes.iter().filter_map(|theme| {
            let id = theme.get("id").and_then(Value::as_str)?.to_owned();
            let name = theme.get("name").and_then(Value::as_str)?.to_owned();
            let is_selected = id == selected;
            Some(html! { <option value={id} selected={is_selected}>{name}</option> })
        }));
    }
    options
}

fn unique_theme_id(themes: &[Value]) -> String {
    loop {
        let id = format!(
            "theme-{}-{}",
            js_sys::Date::now() as u64,
            (js_sys::Math::random() * 1_000_000_000.0) as u64
        );
        if !themes
            .iter()
            .any(|theme| theme.get("id").and_then(Value::as_str) == Some(&id))
        {
            return id;
        }
    }
}

#[function_component(ThemeSettings)]
pub fn theme_settings(props: &Props) -> Html {
    let settings = &props.settings;
    let selected_id = theme::selected_theme_id(settings);
    let selected_name = theme::theme_name(settings, &selected_id);
    let is_custom = theme::theme_is_custom(settings, &selected_id);
    let colors = theme::colors_for_theme(settings, &selected_id);
    let background = colors
        .get("--background")
        .cloned()
        .unwrap_or_else(|| "var(--background)".to_owned());

    html! {
        <div class="colFlex">
            <div class="trainerScrambleHelp">{"Choose a built-in theme or add an editable copy. Custom themes are synced and included in backups."}</div>
            <label class="settingsEntry themeSettingEntry">
                <span>{"Theme"}</span>
                <select
                    aria-label="Theme"
                    value={selected_id.clone()}
                    onchange={{
                        let next = settings.clone();
                        let on_change = props.on_change.clone();
                        Callback::from(move |event: Event| {
                            let mut next = next.clone();
                            next["selectedTheme"] =
                                json!(event.target_unchecked_into::<HtmlSelectElement>().value());
                            on_change.emit(next);
                        })
                    }}
                >{for theme_options(settings, &selected_id)}</select>
            </label>
            <label class="settingsEntry themeSettingEntry">
                <span>{"Name"}</span>
                <input
                    type="text"
                    aria-label="Theme name"
                    value={selected_name.clone()}
                    disabled={!is_custom}
                    onchange={{
                        let next = settings.clone();
                        let id = selected_id.clone();
                        let previous = selected_name.clone();
                        let on_change = props.on_change.clone();
                        Callback::from(move |event: Event| {
                            let input = event.target_unchecked_into::<HtmlInputElement>();
                            let value = input.value().trim().to_owned();
                            if value.is_empty() {
                                notify("Please enter a theme name.");
                                input.set_value(&previous);
                                return;
                            }
                            let mut next = next.clone();
                            if let Some(custom) = next
                                .get_mut("themes")
                                .and_then(Value::as_array_mut)
                                .and_then(|themes| {
                                    themes.iter_mut().find(|theme| {
                                        theme.get("id").and_then(Value::as_str) == Some(&id)
                                    })
                                })
                            {
                                custom["name"] = json!(value);
                                on_change.emit(next);
                            }
                        })
                    }}
                />
            </label>
            <div class="themeActions">
                <button
                    class="abutton"
                    onclick={{
                        let next = settings.clone();
                        let selected_name = selected_name.clone();
                        let colors = colors.clone();
                        let base = theme::theme_base(settings);
                        let on_change = props.on_change.clone();
                        Callback::from(move |_| {
                            let mut next = next.clone();
                            let themes = next["themes"]
                                .as_array_mut()
                                .expect("theme migration initializes themes");
                            let id = unique_theme_id(themes);
                            themes.push(json!({
                                "id": id,
                                "name": format!("{selected_name} copy"),
                                "baseTheme": base,
                                "colors": colors
                            }));
                            next["selectedTheme"] = json!(id);
                            on_change.emit(next);
                        })
                    }}
                >{"Add copy"}</button>
                <button
                    class="abutton"
                    disabled={!is_custom}
                    onclick={{
                        let next = settings.clone();
                        let id = selected_id.clone();
                        let name = selected_name.clone();
                        let on_change = props.on_change.clone();
                        Callback::from(move |_| {
                            let confirmed = web_sys::window()
                                .and_then(|window| {
                                    window
                                        .confirm_with_message(&format!("Delete \"{name}\"?"))
                                        .ok()
                                })
                                .unwrap_or(false);
                            if confirmed {
                                let mut next = next.clone();
                                theme::delete_theme(&mut next, &id);
                                on_change.emit(next);
                            }
                        })
                    }}
                >{"Delete"}</button>
            </div>
            {for THEME_COLORS.into_iter().map(|(key, label)| {
                let next = settings.clone();
                let id = selected_id.clone();
                let value = colors.get(key).cloned().unwrap_or_default();
                let background = background.clone();
                let on_change = props.on_change.clone();
                html! {
                    <ColorInputRow
                        {label}
                        aria_label={format!("{label} theme color")}
                        {value}
                        {background}
                        disabled={!is_custom}
                        on_change={Callback::from(move |new_value: String| {
                            let mut next = next.clone();
                            if let Some(custom) = next
                                .get_mut("themes")
                                .and_then(Value::as_array_mut)
                                .and_then(|themes| {
                                    themes.iter_mut().find(|theme| {
                                        theme.get("id").and_then(Value::as_str) == Some(&id)
                                    })
                                })
                            {
                                custom["colors"][key] = json!(new_value);
                                on_change.emit(next);
                            }
                        })}
                    />
                }
            })}
        </div>
    }
}
