use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    pub authenticated: bool,
    #[serde(default)]
    pub user_id: Option<String>,
    pub wca_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerSummary {
    pub trainer_id: String,
    pub puzzle: String,
    pub method: String,
    pub name: String,
    pub order: i32,
    pub max_algs_per_row: i32,
    pub selection_key: String,
    pub times_key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerCase {
    pub case_id: String,
    pub name: String,
    pub setup: Option<String>,
    pub image_svg: Option<String>,
    pub algs: Vec<TrainerAlg>,
    pub scrambles: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerAlg {
    pub alg_id: String,
    pub alg: String,
    pub position: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerGroup {
    pub name: String,
    pub cases: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerAlgset {
    pub name: String,
    pub groups: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerBundle {
    pub trainer_id: String,
    pub title: String,
    pub puzzle: String,
    pub method: String,
    pub cases: Vec<TrainerCase>,
    pub groups: Vec<TrainerGroup>,
    pub algsets: Vec<TrainerAlgset>,
    pub pre_rotations: Vec<String>,
    pub post_rotations: Vec<String>,
    pub pre_moves: Vec<String>,
    pub post_moves: Vec<String>,
    pub max_algs_per_row: i32,
    pub include_name: bool,
    pub include_image: bool,
    #[serde(default)]
    pub u_move_cycles: Vec<Vec<usize>>,
    pub selection_key: String,
    pub times_key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SyncBundle<Id = String, Ts = String> {
    pub settings: Option<SettingsSync<Ts>>,
    pub selections: Vec<SelectionSync<Ts>>,
    #[serde(default)]
    pub recaps: Vec<RecapProgressSync<Ts>>,
    pub user_algs: Vec<UserAlgSync<Ts>>,
    pub results: Vec<ResultSync<Id, Ts>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_results: Option<ResultCursor<Id, Ts>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_time: Option<Ts>,
}

impl<Id, Ts> Default for SyncBundle<Id, Ts> {
    fn default() -> Self {
        Self {
            settings: None,
            selections: Vec::new(),
            recaps: Vec::new(),
            user_algs: Vec::new(),
            results: Vec::new(),
            next_results: None,
            server_time: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SettingsSync<Ts = String> {
    pub settings_json: serde_json::Value,
    pub updated_at: Ts,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SelectionSync<Ts = String> {
    pub trainer_id: String,
    #[serde(default)]
    pub selection_json: serde_json::Value,
    pub updated_at: Ts,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapProgress {
    pub selected: Vec<String>,
    pub current_case: String,
    pub remaining: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct RecapProgressSync<Ts = String> {
    pub trainer_id: String,
    #[serde(default)]
    pub progress: Option<RecapProgress>,
    pub updated_at: Ts,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct UserAlgSync<Ts = String> {
    pub trainer_id: String,
    pub case_id: String,
    pub alg_id: String,
    pub alg: String,
    pub position: i32,
    pub hidden: bool,
    pub deleted: bool,
    pub updated_at: Ts,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ResultSync<Id = String, Ts = String> {
    pub id: Id,
    pub datetime: Ts,
    pub result_ms: i64,
    pub trainer_id: String,
    pub case_id: String,
    #[serde(default)]
    pub hint_opened: bool,
    #[serde(default)]
    pub invalidated: bool,
    #[serde(default)]
    pub hint_opened_after: bool,
    pub updated_at: Ts,
    pub deleted: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ResultCursor<Id = String, Ts = String> {
    pub datetime: Ts,
    pub id: Id,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn me_response_uses_camel_case() {
        let value = serde_json::to_value(MeResponse {
            authenticated: true,
            user_id: Some("f47ac10b-58cc-4372-a567-0e02b2c3d479".to_owned()),
            wca_id: Some("2020TEST01".to_owned()),
        })
        .expect("serialize MeResponse");
        assert_eq!(value["userId"], "f47ac10b-58cc-4372-a567-0e02b2c3d479");
        assert_eq!(value["wcaId"], "2020TEST01");
        assert!(value.get("user_id").is_none());
        assert!(value.get("wca_id").is_none());
        assert!(value.get("email").is_none());
    }

    #[test]
    fn legacy_result_sync_defaults_flags_to_false() {
        let result = serde_json::from_str::<ResultSync>(
            r#"{
                "id":"00000000-0000-4000-8000-000000000000",
                "datetime":"2026-01-01T00:00:00Z",
                "result_ms":1000,
                "trainer_id":"trainer",
                "case_id":"case",
                "updated_at":"2026-01-01T00:00:00Z",
                "deleted":false
            }"#,
        )
        .expect("deserialize legacy result sync");

        assert!(!result.hint_opened);
        assert!(!result.invalidated);
        assert!(!result.hint_opened_after);
    }
}
