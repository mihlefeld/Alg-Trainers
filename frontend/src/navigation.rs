use wasm_bindgen::JsValue;

pub(crate) fn home_state() -> &'static str {
    "home"
}

pub(crate) fn selection_state(trainer_id: &str) -> String {
    format!("selection:{trainer_id}")
}

pub(crate) fn practice_state(query: &str) -> Option<&'static str> {
    match query {
        "?recap" => Some("recap"),
        "?train" => Some("train"),
        "?stats" => Some("stats"),
        _ => None,
    }
}

pub(crate) fn alg_sheet_state(trainer_id: &str) -> String {
    format!("alg-sheet:{trainer_id}")
}

pub(crate) fn mark_home() {
    replace_history_state(home_state(), None);
}

pub(crate) fn mark_selection(trainer_id: &str) {
    replace_history_state(&selection_state(trainer_id), None);
}

pub(crate) fn mark_alg_sheet(trainer_id: &str) {
    replace_history_state(&alg_sheet_state(trainer_id), None);
}

pub(crate) fn ensure_trainer_history(trainer_id: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let query = window.location().search().unwrap_or_default();
    let expected = practice_state(&query)
        .map(str::to_owned)
        .unwrap_or_else(|| selection_state(trainer_id));
    if history
        .state()
        .ok()
        .and_then(|state| state.as_string())
        .as_deref()
        == Some(expected.as_str())
    {
        return;
    }

    let selection_url = format!("/trainer/{trainer_id}");
    let _ = history.replace_state_with_url(&JsValue::from_str(home_state()), "", Some("/"));
    let _ = history.push_state_with_url(
        &JsValue::from_str(&selection_state(trainer_id)),
        "",
        Some(&selection_url),
    );
    if let Some(state) = practice_state(&query) {
        let _ = history.push_state_with_url(
            &JsValue::from_str(state),
            "",
            Some(&format!("{selection_url}{query}")),
        );
    }
}

pub(crate) fn ensure_alg_sheet_history(trainer_id: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let expected = alg_sheet_state(trainer_id);
    if history
        .state()
        .ok()
        .and_then(|state| state.as_string())
        .as_deref()
        == Some(expected.as_str())
    {
        return;
    }

    let selection_url = format!("/trainer/{trainer_id}");
    let _ = history.replace_state_with_url(&JsValue::from_str(home_state()), "", Some("/"));
    let _ = history.push_state_with_url(
        &JsValue::from_str(&selection_state(trainer_id)),
        "",
        Some(&selection_url),
    );
    let _ = history.push_state_with_url(
        &JsValue::from_str(&expected),
        "",
        Some(&format!("/algsheet?algset={trainer_id}")),
    );
}

fn replace_history_state(state: &str, url: Option<&str>) {
    if let Some(window) = web_sys::window() {
        if let Ok(history) = window.history() {
            let _ = history.replace_state_with_url(&JsValue::from_str(state), "", url);
        }
    }
}
