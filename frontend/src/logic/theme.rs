use crate::services::storage::colorInputStyle;
#[cfg(target_arch = "wasm32")]
use crate::services::storage::isMobileLayout;
#[cfg(target_arch = "wasm32")]
use crate::services::storage::prefersLightTheme;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const PRESETS: [(&str, &str); 2] = [("dark", "Dark"), ("light", "Light")];

pub fn set_body_background(value: &str) {
    if let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    {
        let _ = body.style().set_property("background", value);
    }
}

pub fn default_base_size() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        default_base_size_for_mobile(isMobileLayout().unwrap_or(false))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        1.0
    }
}

fn default_base_size_for_mobile(is_mobile: bool) -> f64 {
    if is_mobile {
        0.7
    } else {
        1.0
    }
}

pub fn apply_settings(settings: &serde_json::Value) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(body) = document.body() else {
        return;
    };
    let base_size = settings
        .get("baseSize")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or_else(default_base_size);
    let style = body.style();
    let _ = style.set_property("font-size", &format!("{base_size}em"));
    let colors = theme_colors(settings);
    for (key, value) in &colors {
        let _ = style.set_property(key, value);
    }
    let _ = style.set_property(
        "--backgroundDarker",
        "color-mix(in oklch, var(--background), black 20%)",
    );
    let derived_text = if theme_base(settings) == "light" {
        ("var(--text)", "var(--background)", "var(--text)")
    } else {
        (
            "var(--background)",
            "var(--background)",
            "var(--background)",
        )
    };
    let _ = style.set_property("--secondaryText", derived_text.0);
    let _ = style.set_property("--primaryText", derived_text.1);
    let _ = style.set_property("--accentText", derived_text.2);
    let primary = colors.get("--primary").expect("theme has a primary color");
    let secondary = colors
        .get("--secondary")
        .expect("theme has a secondary color");
    let accent = colors.get("--accent").expect("theme has an accent color");
    let _ = style.set_property("--primaryBG", &primary);
    let _ = style.set_property(
        "--primaryBGHover",
        &format!("color-mix(in oklch, {primary}, var(--background) 18%)"),
    );
    let _ = style.set_property(
        "--secondaryHover",
        &format!("color-mix(in oklch, {secondary}, var(--background) 18%)"),
    );
    let _ = style.set_property(
        "--accentHover",
        &format!("color-mix(in oklch, {accent}, var(--background) 18%)"),
    );
}

pub fn default_theme_colors(theme: &str) -> BTreeMap<&'static str, &'static str> {
    if theme == "light" {
        BTreeMap::from([
            ("--text", "oklch(25% 0 0)"),
            ("--background", "oklch(96% 0.01 97)"),
            ("--secondary", "oklch(75% 0.09 99)"),
            ("--primary", "oklch(45% 0.08 136)"),
            ("--accent", "oklch(85% 0.16 98)"),
        ])
    } else {
        BTreeMap::from([
            ("--text", "oklch(99% 0 91)"),
            ("--background", "oklch(33% 0 0)"),
            ("--secondary", "oklch(69% 0.09 98)"),
            ("--primary", "oklch(82% 0.07 135)"),
            ("--accent", "oklch(91% 0.16 98)"),
        ])
    }
}

pub fn setting_color(settings: &serde_json::Value, key: &'static str) -> String {
    theme_colors(settings)
        .get(key)
        .cloned()
        .unwrap_or_else(|| default_theme_colors(default_theme_id())[key].to_owned())
}

fn default_theme_id() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    {
        if prefersLightTheme().unwrap_or(false) {
            "light"
        } else {
            "dark"
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "dark"
    }
}

pub fn migrate(settings: &mut Value) -> bool {
    if !settings.is_object() {
        *settings = json!({});
    }
    let mut changed = false;
    if settings.get("themes").is_none() {
        let fallback = default_theme_id();
        let mut themes = Vec::new();
        if let Some(legacy) = settings.get("colors").and_then(Value::as_object) {
            let mut colors = default_theme_colors(fallback)
                .into_iter()
                .map(|(key, value)| (key.to_owned(), json!(value)))
                .collect::<serde_json::Map<_, _>>();
            for (key, value) in legacy {
                colors.insert(key.clone(), value.clone());
            }
            themes.push(json!({
                "id": "custom",
                "name": "Custom",
                "baseTheme": fallback,
                "colors": colors
            }));
            settings["selectedTheme"] = json!("custom");
        } else {
            settings["selectedTheme"] = json!(fallback);
        }
        settings["themes"] = Value::Array(themes);
        settings
            .as_object_mut()
            .expect("settings is an object")
            .remove("colors");
        changed = true;
    } else if !settings.get("themes").is_some_and(Value::is_array) {
        settings["themes"] = json!([]);
        settings["selectedTheme"] = json!(default_theme_id());
        changed = true;
    } else if settings.get("selectedTheme").is_none() {
        settings["selectedTheme"] = json!(default_theme_id());
        changed = true;
    }
    if !theme_exists(
        settings,
        settings
            .get("selectedTheme")
            .and_then(Value::as_str)
            .unwrap_or(""),
    ) {
        settings["selectedTheme"] = json!(default_theme_id());
        changed = true;
    }
    changed
}

pub fn selected_theme_id(settings: &Value) -> String {
    let Some(selected) = settings.get("selectedTheme").and_then(Value::as_str) else {
        return default_theme_id().to_owned();
    };
    if theme_exists(settings, selected) {
        return selected.to_owned();
    }
    default_theme_id().to_owned()
}

pub fn theme_name(settings: &Value, id: &str) -> String {
    PRESETS
        .iter()
        .find(|(preset_id, _)| *preset_id == id)
        .map(|(_, name)| (*name).to_owned())
        .or_else(|| {
            custom_theme(settings, id)
                .and_then(|theme| theme.get("name"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "Unknown theme".to_owned())
}

pub fn theme_is_custom(settings: &Value, id: &str) -> bool {
    custom_theme(settings, id).is_some()
}

pub fn theme_colors(settings: &Value) -> BTreeMap<String, String> {
    let id = selected_theme_id(settings);
    colors_for_theme(settings, &id)
}

pub fn colors_for_theme(settings: &Value, id: &str) -> BTreeMap<String, String> {
    let preset = if is_preset(id) {
        id.to_owned()
    } else {
        match custom_theme(settings, id)
            .and_then(|theme| theme.get("baseTheme"))
            .and_then(Value::as_str)
            .filter(|base| is_preset(base))
        {
            Some(base) => base.to_owned(),
            None => default_theme_id().to_owned(),
        }
    };
    let mut colors = default_theme_colors(&preset)
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect::<BTreeMap<_, _>>();
    if let Some(custom) = custom_theme(settings, id)
        .and_then(|theme| theme.get("colors"))
        .and_then(Value::as_object)
    {
        for (key, value) in custom {
            if let Some(value) = value.as_str() {
                colors.insert(key.clone(), value.to_owned());
            }
        }
    } else if settings.get("themes").is_none() {
        if let Some(legacy) = settings.get("colors").and_then(Value::as_object) {
            for (key, value) in legacy {
                if let Some(value) = value.as_str() {
                    colors.insert(key.clone(), value.to_owned());
                }
            }
        }
    }
    colors
}

pub fn theme_base(settings: &Value) -> String {
    let id = selected_theme_id(settings);
    if is_preset(&id) {
        return id;
    }
    match custom_theme(settings, &id)
        .and_then(|theme| theme.get("baseTheme"))
        .and_then(Value::as_str)
        .filter(|base| is_preset(base))
    {
        Some(base) => base.to_owned(),
        None => default_theme_id().to_owned(),
    }
}

pub fn delete_theme(settings: &mut Value, id: &str) {
    if is_preset(id) {
        return;
    }
    if let Some(themes) = settings.get_mut("themes").and_then(Value::as_array_mut) {
        themes.retain(|theme| theme.get("id").and_then(Value::as_str) != Some(id));
    }
    if settings.get("selectedTheme").and_then(Value::as_str) == Some(id) {
        settings["selectedTheme"] = json!(default_theme_id());
    }
}

fn theme_exists(settings: &Value, id: &str) -> bool {
    is_preset(id) || custom_theme(settings, id).is_some()
}

fn custom_theme<'a>(settings: &'a Value, id: &str) -> Option<&'a Value> {
    if is_preset(id) {
        return None;
    }
    settings
        .get("themes")
        .and_then(Value::as_array)
        .and_then(|themes| {
            themes
                .iter()
                .find(|theme| theme.get("id").and_then(Value::as_str) == Some(id))
        })
}

fn is_preset(id: &str) -> bool {
    PRESETS.iter().any(|(preset_id, _)| *preset_id == id)
}

pub fn default_cube_colors() -> BTreeMap<&'static str, &'static str> {
    BTreeMap::from([
        ("white", "#FAFAFA"),
        ("ignore", "#777777"),
        ("black", "#222222"),
        ("lightblue", "#A0CBE8"),
        ("blue", "#4E79A7"),
        ("red", "#E15759"),
        ("pink", "#FF9D9A"),
        ("beige", "#F4F3AA"),
        ("yellow", "#F1CE63"),
        ("green", "#59A14F"),
        ("lightgreen", "#8CD17D"),
        ("purple", "#B07AA1"),
        ("orange", "#F28E2B"),
    ])
}

pub fn color_input_style(value: &str, background: &str) -> String {
    match colorInputStyle(value, background) {
        Ok(style) => style,
        Err(error) => {
            web_sys::console::warn_1(&error);
            "background-color:var(--background);color:var(--text)".to_owned()
        }
    }
}

pub fn case_image_data(svg: &str, colors: &BTreeMap<String, String>) -> String {
    let originals = default_cube_colors();
    let mut rendered = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(index) = rest.find('#') {
        rendered.push_str(&rest[..index]);
        rest = &rest[index..];
        if let Some((name, original)) = originals
            .iter()
            .find(|(_, original)| rest.starts_with(**original))
        {
            rendered.push_str(colors.get(*name).map(String::as_str).unwrap_or(original));
            rest = &rest[original.len()..];
        } else {
            rendered.push('#');
            rest = &rest[1..];
        }
    }
    rendered.push_str(rest);
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(rendered))
}

pub fn adjust_size_setting(
    settings: &serde_json::Value,
    key: &'static str,
    amount: f64,
) -> serde_json::Value {
    let mut next = settings.clone();
    let current = next
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(match key {
            "timerSize" => 5.0,
            "scrambleSize" => 2.0,
            "baseSize" => default_base_size(),
            _ => 1.0,
        });
    next[key] = serde_json::json!((current + amount).max(0.5));
    next
}

pub fn update_scramble_override(
    settings: &serde_json::Value,
    selection_key: &str,
    option: &'static str,
    value: &str,
) -> serde_json::Value {
    let mut next = settings.clone();
    if next
        .get("trainerScrambleOverrides")
        .and_then(serde_json::Value::as_object)
        .is_none()
    {
        next["trainerScrambleOverrides"] = serde_json::json!({});
    }
    if next["trainerScrambleOverrides"]
        .get(selection_key)
        .and_then(serde_json::Value::as_object)
        .is_none()
    {
        next["trainerScrambleOverrides"][selection_key] = serde_json::json!({});
    }
    let options = value
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if options.is_empty() {
        if let Some(overrides) = next["trainerScrambleOverrides"][selection_key].as_object_mut() {
            overrides.remove(option);
        }
    } else {
        next["trainerScrambleOverrides"][selection_key][option] =
            serde_json::to_value(options).unwrap();
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_default_base_size_is_three_steps_smaller() {
        assert_eq!(default_base_size_for_mobile(false), 1.0);
        assert_eq!(default_base_size_for_mobile(true), 0.7);
    }

    #[test]
    fn recoloring_does_not_replace_new_colors_twice() {
        let colors = BTreeMap::from([
            ("red".to_owned(), "#4E79A7".to_owned()),
            ("blue".to_owned(), "#123456".to_owned()),
        ]);
        let image = case_image_data("<svg fill='#E15759' stroke='#4E79A7'/>", &colors);
        let encoded = image.strip_prefix("data:image/svg+xml;base64,").unwrap();
        let decoded = String::from_utf8(STANDARD.decode(encoded).unwrap()).unwrap();
        assert_eq!(decoded, "<svg fill='#4E79A7' stroke='#123456'/>");
    }

    #[test]
    fn adjust_size_clamps_to_minimum() {
        let settings = serde_json::json!({"baseSize": 0.55});
        let updated = adjust_size_setting(&settings, "baseSize", -0.2);
        assert_eq!(updated["baseSize"], serde_json::json!(0.5));
    }

    #[test]
    fn scramble_override_trims_and_clears_when_empty() {
        let settings = serde_json::json!({});
        let updated = update_scramble_override(&settings, "pllSel", "preMoves", " U \n\n U2 ");
        assert_eq!(
            updated["trainerScrambleOverrides"]["pllSel"]["preMoves"],
            serde_json::json!(["U", "U2"])
        );
        let cleared = update_scramble_override(&updated, "pllSel", "preMoves", "   \n ");
        assert!(cleared["trainerScrambleOverrides"]["pllSel"]
            .get("preMoves")
            .is_none());
    }

    #[test]
    fn migration_moves_legacy_colors_to_custom_theme() {
        let mut settings = serde_json::json!({"colors": {"--text": "#123456"}});
        assert!(migrate(&mut settings));
        assert_eq!(settings["selectedTheme"], "custom");
        assert_eq!(settings["themes"][0]["name"], "Custom");
        assert_eq!(settings["themes"][0]["colors"]["--text"], "#123456");
        assert!(settings.get("colors").is_none());
        assert!(!migrate(&mut settings));
    }

    #[test]
    fn migration_without_legacy_colors_selects_default_theme() {
        let mut settings = serde_json::json!({});
        assert!(migrate(&mut settings));
        assert_eq!(settings["themes"], serde_json::json!([]));
        assert_eq!(settings["selectedTheme"], default_theme_id());
        assert_eq!(theme_name(&settings, &selected_theme_id(&settings)), "Dark");
    }

    #[test]
    fn custom_theme_updates_resolve_through_selected_id() {
        let settings = serde_json::json!({
            "selectedTheme": "night",
            "themes": [{
                "id": "night",
                "name": "Night",
                "baseTheme": "dark",
                "colors": {"--background": "#101010"}
            }]
        });
        assert_eq!(setting_color(&settings, "--background"), "#101010");
        assert_eq!(theme_base(&settings), "dark");
        assert_eq!(theme_name(&settings, "night"), "Night");
    }

    #[test]
    fn deleting_selected_custom_theme_selects_a_builtin() {
        let mut settings = serde_json::json!({
            "selectedTheme": "custom",
            "themes": [{"id": "custom", "name": "Custom", "colors": {}}]
        });
        delete_theme(&mut settings, "custom");
        assert_eq!(settings["themes"], serde_json::json!([]));
        assert_eq!(settings["selectedTheme"], default_theme_id());
    }

    #[test]
    fn builtin_themes_cannot_be_deleted_or_reported_as_custom() {
        let mut settings = serde_json::json!({
            "selectedTheme": "light",
            "themes": []
        });
        assert!(!theme_is_custom(&settings, "light"));
        delete_theme(&mut settings, "light");
        assert_eq!(settings["selectedTheme"], "light");
    }
}
