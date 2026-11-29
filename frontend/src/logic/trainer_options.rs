const OVERRIDES_KEY: &str = "trainerDisplayOverrides";
const INCLUDE_NAME: &str = "includeName";
const INCLUDE_IMAGE: &str = "includeImage";

pub fn case_visibility(
    settings: &serde_json::Value,
    selection_key: &str,
    default_names: bool,
    default_images: bool,
) -> (bool, bool) {
    let overrides = settings
        .get(OVERRIDES_KEY)
        .and_then(serde_json::Value::as_object)
        .and_then(|overrides| overrides.get(selection_key))
        .and_then(serde_json::Value::as_object);
    let names = overrides
        .and_then(|value| value.get(INCLUDE_NAME))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(default_names);
    let images = overrides
        .and_then(|value| value.get(INCLUDE_IMAGE))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(default_images);
    validate_visibility(names, images)
}

pub fn update_case_visibility(
    settings: &serde_json::Value,
    selection_key: &str,
    defaults: (bool, bool),
    changed: &str,
    value: bool,
) -> serde_json::Value {
    let (mut names, mut images) = case_visibility(settings, selection_key, defaults.0, defaults.1);
    match changed {
        INCLUDE_NAME => names = value,
        INCLUDE_IMAGE => images = value,
        _ => return settings.clone(),
    }
    if !names && !images {
        if changed == INCLUDE_NAME {
            images = true;
        } else {
            names = true;
        }
    }

    let mut next = settings.clone();
    if next
        .get(OVERRIDES_KEY)
        .and_then(serde_json::Value::as_object)
        .is_none()
    {
        next[OVERRIDES_KEY] = serde_json::json!({});
    }
    if next[OVERRIDES_KEY]
        .get(selection_key)
        .and_then(serde_json::Value::as_object)
        .is_none()
    {
        next[OVERRIDES_KEY][selection_key] = serde_json::json!({});
    }
    next[OVERRIDES_KEY][selection_key][INCLUDE_NAME] = names.into();
    next[OVERRIDES_KEY][selection_key][INCLUDE_IMAGE] = images.into();
    next
}

fn validate_visibility(names: bool, images: bool) -> (bool, bool) {
    if !names && !images {
        (true, false)
    } else {
        (names, images)
    }
}

pub const CASE_VISIBILITY_OPTIONS: [(&str, &str); 2] = [
    (INCLUDE_NAME, "Show case names"),
    (INCLUDE_IMAGE, "Show case images"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_defaults_and_falls_back_from_invalid_overrides() {
        assert_eq!(
            case_visibility(&serde_json::json!({}), "pll", false, true),
            (false, true)
        );
        let settings = serde_json::json!({
            "trainerDisplayOverrides": {
                "pll": {"includeName": false, "includeImage": false}
            }
        });
        assert_eq!(
            case_visibility(&settings, "pll", false, true),
            (true, false)
        );
    }

    #[test]
    fn turning_off_last_visible_representation_turns_on_other() {
        let settings = serde_json::json!({
            "trainerDisplayOverrides": {
                "pll": {"includeName": true, "includeImage": false}
            }
        });
        let updated = update_case_visibility(&settings, "pll", (false, true), INCLUDE_NAME, false);
        assert_eq!(
            updated["trainerDisplayOverrides"]["pll"],
            serde_json::json!({"includeName": false, "includeImage": true})
        );

        let updated = update_case_visibility(&updated, "pll", (false, true), INCLUDE_IMAGE, false);
        assert_eq!(
            updated["trainerDisplayOverrides"]["pll"],
            serde_json::json!({"includeName": true, "includeImage": false})
        );
    }
}
