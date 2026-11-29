use crate::components::account_settings::AccountSettings;
use crate::components::cube_settings::CubeSettings;
use crate::components::material_icon::MaterialIcon;
use crate::components::modal::ModalDialog;
use crate::components::settings_controls::{SettingsSection, StepperSetting, ToggleSetting};
use crate::components::theme_settings::ThemeSettings;
use crate::logic::theme::{adjust_size_setting, update_scramble_override};
use crate::logic::trainer_options::{
    case_visibility, update_case_visibility, CASE_VISIBILITY_OPTIONS,
};
use crate::services::storage::{export_backup, import_backup_file, read_file_text};
use std::collections::BTreeMap;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SettingsDialogProps {
    pub settings: serde_json::Value,
    pub settings_ready: bool,
    pub selection_key: String,
    pub include_name: bool,
    pub include_image: bool,
    pub on_update_settings: Callback<serde_json::Value>,
    pub on_close: Callback<()>,
    #[prop_or_default]
    pub home_page: bool,
}

const BEHAVIOR_TOGGLES: [(&str, &str); 6] = [
    ("enableHoldDelay", "Hold down delay"),
    ("saveRecapProgress", "Save recap progress"),
    ("weightedChoice", "Weighted choice (# of Solves)"),
    ("weightedChoiceTime", "Weighted choice (Mean time)"),
    ("weightedChoiceStd", "Weighted choice (Standard deviation)"),
    ("showProbabilities", "Show case probabilities"),
];

const SCRAMBLE_OPTIONS: [(&str, &str); 4] = [
    ("preRotations", "Pre-rotations"),
    ("postRotations", "Post-rotations"),
    ("preMoves", "Pre-moves"),
    ("postMoves", "Post-moves"),
];

const SIZE_SETTINGS: [(&str, &str); 3] = [
    ("baseSize", "Base size"),
    ("timerSize", "Timer size"),
    ("scrambleSize", "Scramble size"),
];

const BLD_SCHEMES: [(&str, &str); 2] = [
    ("letterSchemeCorners", "Corner letter scheme"),
    ("letterSchemeEdges", "Edge letter scheme"),
];

const BLD_TOGGLES: [(&str, &str); 2] = [
    ("useCornersLetterPairs", "Corner letter-pair words"),
    ("useEdgesLetterPairs", "Edge letter-pair words"),
];

#[function_component(SettingsDialog)]
pub fn settings_dialog(props: &SettingsDialogProps) -> Html {
    let settings = &props.settings;
    let on_update = &props.on_update_settings;

    let on_export_backup = Callback::from(|_| {
        spawn_local(async {
            export_backup().await;
        });
    });

    let on_import_backup = Callback::from(|event: Event| {
        let input = event.target_unchecked_into::<HtmlInputElement>();
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        spawn_local(async move {
            let result = import_backup_file(&file).await;
            if let Some(window) = web_sys::window() {
                let message = match result {
                    Ok(()) => "Backup imported. Reload the page to load the restored data.",
                    Err(message) => message,
                };
                let _ = window.alert_with_message(message);
            }
        });
    });

    let on_import_letter_pairs = {
        let settings = settings.clone();
        let on_update = on_update.clone();
        Callback::from(move |event: Event| {
            let input = event.target_unchecked_into::<HtmlInputElement>();
            let Some(file) = input.files().and_then(|files| files.get(0)) else {
                return;
            };
            let settings = settings.clone();
            let on_update = on_update.clone();
            spawn_local(async move {
                let result = async {
                    let text = read_file_text(&file, "Unable to read letter-pair file").await?;
                    let pairs = serde_json::from_str::<BTreeMap<String, String>>(&text)
                        .map_err(|_| "Invalid letter-pair JSON")?;
                    let mut next = settings.clone();
                    next["letterpairs"] = serde_json::to_value(pairs).unwrap();
                    on_update.emit(next);
                    Ok::<(), &str>(())
                }
                .await;
                if let Some(window) = web_sys::window() {
                    let message = match result {
                        Ok(()) => "Letter-pair words imported.",
                        Err(message) => message,
                    };
                    let _ = window.alert_with_message(message);
                }
            });
        })
    };

    html! {
        <ModalDialog id="settings" class="colFlex borderedContainer" on_close={props.on_close.clone()}>
            <AccountSettings />

            if !props.home_page {
            <SettingsSection title="Behavior">
                <div class="colFlex">
                    <div class="trainerScrambleHelp">{"Hold down delay is specific to this device."}</div>
                    {for BEHAVIOR_TOGGLES.into_iter().map(|(key, label)| {
                        let checked = settings
                            .get(key)
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(
                                key == "enableHoldDelay"
                                    || key == "saveRecapProgress"
                                    || key == "weightedChoiceTime",
                            );
                        let next = settings.clone();
                        let on_update = on_update.clone();
                        html! {
                            <ToggleSetting
                                {label}
                                {checked}
                                on_change={Callback::from(move |value: bool| {
                                    let mut next = next.clone();
                                    next[key] = value.into();
                                    on_update.emit(next);
                                })}
                            />
                        }
                    })}
                </div>
            </SettingsSection>


            <SettingsSection title="Per-trainer options">
                <div class="colFlex">
                    {for CASE_VISIBILITY_OPTIONS.into_iter().map(|(key, label)| {
                        let (names, images) = case_visibility(
                            settings,
                            &props.selection_key,
                            props.include_name,
                            props.include_image,
                        );
                        let checked = if key == "includeName" { names } else { images };
                        let next = settings.clone();
                        let selection_key = props.selection_key.clone();
                        let defaults = (props.include_name, props.include_image);
                        let on_update = on_update.clone();
                        html! {
                            <ToggleSetting
                                {label}
                                {checked}
                                on_change={Callback::from(move |value: bool| {
                                    on_update.emit(update_case_visibility(
                                        &next,
                                        &selection_key,
                                        defaults,
                                        key,
                                        value,
                                    ));
                                })}
                            />
                        }
                    })}
                    <div class="trainerScrambleHelp">{"Enter one option per line. Leave blank to use the trainer defaults."}</div>
                    {for SCRAMBLE_OPTIONS.into_iter().map(|(key, label)| {
                        let value = settings
                            .get("trainerScrambleOverrides")
                            .and_then(|value| value.get(&props.selection_key))
                            .and_then(|value| value.get(key))
                            .and_then(serde_json::Value::as_array)
                            .map(|items| {
                                items
                                    .iter()
                                    .filter_map(serde_json::Value::as_str)
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            })
                            .unwrap_or_default();
                        let next = settings.clone();
                        let selection_key = props.selection_key.clone();
                        let on_update = on_update.clone();
                        html! {
                            <div class="settingsEntry trainerScrambleEntry">
                                <label>{label}</label>
                                <textarea
                                    rows="2"
                                    placeholder="Trainer default"
                                    value={value}
                                    onchange={Callback::from(move |event: Event| {
                                        let raw = event.target_unchecked_into::<HtmlTextAreaElement>().value();
                                        on_update.emit(update_scramble_override(&next, &selection_key, key, &raw));
                                    })}
                                />
                            </div>
                        }
                    })}
                </div>
            </SettingsSection>
            }

            <SettingsSection title="Styling">
                <div class="colFlex">
                    <div class="trainerScrambleHelp">{"Sizes are specific to this device."}</div>
                    if !props.home_page {
                        <ToggleSetting
                            label="Compact case group layout"
                            checked={settings
                                .get("compactCaseGroupLayout")
                                .and_then(serde_json::Value::as_bool)
                                .unwrap_or(false)}
                            on_change={{
                                let next = settings.clone();
                                let on_update = on_update.clone();
                                Callback::from(move |value: bool| {
                                    let mut next = next.clone();
                                    next["compactCaseGroupLayout"] = value.into();
                                    on_update.emit(next);
                                })
                            }}
                        />
                    }
                    {for SIZE_SETTINGS.into_iter().map(|(key, label)| {
                        let next_inc = settings.clone();
                        let next_dec = settings.clone();
                        let on_inc = on_update.clone();
                        let on_dec = on_update.clone();
                        html! {
                            <StepperSetting
                                {label}
                                on_increment={Callback::from(move |_| {
                                    on_inc.emit(adjust_size_setting(&next_inc, key, 0.1));
                                })}
                                on_decrement={Callback::from(move |_| {
                                    on_dec.emit(adjust_size_setting(&next_dec, key, -0.1));
                                })}
                            />
                        }
                    })}
                    <ThemeSettings
                        settings={settings.clone()}
                        on_change={on_update.clone()}
                    />
                </div>
            </SettingsSection>

            <SettingsSection title="Cube colors">
                if props.settings_ready {
                    <CubeSettings
                        settings={settings.clone()}
                        on_change={on_update.clone()}
                        show_trainer_overrides={!props.home_page}
                    />
                } else {
                    <div>{"Loading settings..."}</div>
                }
            </SettingsSection>

            if !props.home_page {
            <SettingsSection title="Blind trainer behavior">
                <div class="colFlex">
                    {for BLD_SCHEMES.into_iter().map(|(key, label)| {
                        let value = settings
                            .get(key)
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("abcdefghijklmnopqrstuvwx")
                            .to_owned();
                        let next = settings.clone();
                        let on_update = on_update.clone();
                        html! {
                            <div class="settingsEntry">
                                <div>{label}</div>
                                <input
                                    type="text"
                                    value={value}
                                    onchange={Callback::from(move |event: Event| {
                                        let mut next = next.clone();
                                        next[key] = event.target_unchecked_into::<HtmlInputElement>().value().into();
                                        on_update.emit(next);
                                    })}
                                />
                            </div>
                        }
                    })}
                    {for BLD_TOGGLES.into_iter().map(|(key, label)| {
                        let checked = settings
                            .get(key)
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false);
                        let next = settings.clone();
                        let on_update = on_update.clone();
                        html! {
                            <ToggleSetting
                                {label}
                                {checked}
                                on_change={Callback::from(move |value: bool| {
                                    let mut next = next.clone();
                                    next[key] = value.into();
                                    on_update.emit(next);
                                })}
                            />
                        }
                    })}
                    <div class="settingsEntry">
                        <div>{"Letter-pair words"}</div>
                        <label
                            for="letterPairUpload"
                            class="abutton compactButton"
                            title="Import letter-pair JSON"
                        >
                            <MaterialIcon name="upload" />
                        </label>
                        <input
                            id="letterPairUpload"
                            type="file"
                            accept="application/json,.json"
                            style="display:none;"
                            onchange={on_import_letter_pairs}
                        />
                    </div>
                </div>
            </SettingsSection>
            }

            <SettingsSection title="Import / Export">
                <div class="colFlex">
                    <div class="settingsEntry">
                        <div>{"Backup settings and trainer data"}</div>
                        <div class="plusMinus">
                            <label
                                for="trainerBackupUpload"
                                class="abutton compactButton"
                                title="Import backup"
                            >
                                <MaterialIcon name="upload" />
                            </label>
                            <input
                                id="trainerBackupUpload"
                                type="file"
                                accept="application/json,.json"
                                style="display:none;"
                                onchange={on_import_backup}
                            />
                            <button
                                class="abutton compactButton"
                                title="Export backup"
                                onclick={on_export_backup}
                            >
                                <MaterialIcon name="download" />
                            </button>
                        </div>
                    </div>
                </div>
            </SettingsSection>
            <div class="settingsSidebar"> </div>
        </ModalDialog>
    }
}
