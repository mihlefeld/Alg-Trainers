use crate::components::material_icon::MaterialIcon;
use crate::components::trainer::SettingsDialog;
use crate::logic::{home_layout, recap, theme};
use crate::models::{MeResponse, RecapProgress, TrainerSummary};
use crate::navigation;
use crate::services::api::{fetch_account_status, fetch_trainers, logout};
use crate::services::pwa::isNavigatorOnline;
use crate::services::settings::use_settings;
use crate::services::storage::{load_recap_progress, save_recap_progress};
use crate::Route;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::DragEvent;
use yew::prelude::*;
use yew_router::prelude::*;

const SETTINGS_BUTTON: &str = "settings";
const EDIT_BUTTON: &str = "edit";

#[derive(Clone, PartialEq)]
struct OngoingRecap {
    trainer_id: String,
    trainer_name: String,
    selection_key: String,
    progress: RecapProgress,
}

#[function_component(Home)]
pub fn home() -> Html {
    let navigator = use_navigator();
    let trainers = use_state(Vec::<TrainerSummary>::new);
    let me = use_state(MeResponse::default);
    let offline = use_state(|| !isNavigatorOnline());
    let error = use_state(|| None::<String>);
    let editing = use_state(|| false);
    let settings_open = use_state(|| false);
    let dragged_item = use_state(|| None::<String>);
    let drop_target = use_state(|| None::<String>);
    let ongoing_recaps = use_state(Vec::<OngoingRecap>::new);
    let recap_chooser_open = use_state(|| false);
    let settings = use_settings();

    {
        let trainers = trainers.clone();
        let me = me.clone();
        let offline = offline.clone();
        let error = error.clone();
        use_effect_with((), move |_| {
            navigation::mark_home();
            theme::set_body_background("var(--backgroundDarker)");
            spawn_local(async move {
                match fetch_trainers().await {
                    Ok(value) => trainers.set(value),
                    Err(message) => error.set(Some(message)),
                }
            });
            spawn_local(async move {
                let (account, is_offline) = fetch_account_status().await;
                me.set(account);
                offline.set(is_offline);
            });
            || ()
        });
    }

    {
        let trainers = (*trainers).clone();
        let enabled = recap::save_enabled(&settings.settings);
        let ongoing_recaps = ongoing_recaps.clone();
        use_effect_with((trainers, enabled), move |(trainers, enabled)| {
            let trainers = trainers.clone();
            let enabled = *enabled;
            let ongoing = ongoing_recaps.clone();
            let initial_trainers = trainers.clone();
            spawn_local(async move {
                ongoing.set(load_ongoing_recaps(&initial_trainers, enabled).await);
            });

            let listener_trainers = trainers.clone();
            let listener_ongoing = ongoing_recaps.clone();
            let listener = Closure::<dyn FnMut()>::new(move || {
                let trainers = listener_trainers.clone();
                let ongoing = listener_ongoing.clone();
                spawn_local(async move {
                    ongoing.set(load_ongoing_recaps(&trainers, enabled).await);
                });
            });
            let window = web_sys::window();
            if let Some(window) = window.as_ref() {
                let _ = window.add_event_listener_with_callback(
                    "alg-trainers-sync",
                    listener.as_ref().unchecked_ref(),
                );
            }
            move || {
                if let Some(window) = window {
                    let _ = window.remove_event_listener_with_callback(
                        "alg-trainers-sync",
                        listener.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    let layout = home_layout::load(&settings.settings);
    let groups = home_layout::groups(&trainers, &layout, *editing);
    let has_new_trainers = home_layout::has_new_trainers(&layout, &trainers);

    let persist_layout = {
        let current_settings = (*settings.settings).clone();
        let on_update = settings.update.clone();
        Callback::from(move |layout: home_layout::HomeLayout| {
            let mut next = current_settings.clone();
            home_layout::store(&mut next, &layout);
            on_update.emit(next);
        })
    };

    let on_toggle_edit = {
        let editing = editing.clone();
        let trainers = (*trainers).clone();
        let layout = layout.clone();
        let persist_layout = persist_layout.clone();
        Callback::from(move |_| {
            if *editing {
                editing.set(false);
            } else {
                let mut next = layout.clone();
                home_layout::capture_catalog(&mut next, &trainers);
                persist_layout.emit(next);
                editing.set(true);
            }
        })
    };

    let on_reset = {
        let layout = layout.clone();
        let trainers = (*trainers).clone();
        let persist_layout = persist_layout.clone();
        Callback::from(move |_| {
            let mut next = layout.clone();
            home_layout::reset_to_defaults(&mut next, &trainers);
            persist_layout.emit(next);
        })
    };

    let on_logout = Callback::from(|_| {
        spawn_local(async move {
            let _ = logout().await;
            if let Some(window) = web_sys::window() {
                let _ = window.location().reload();
            }
        });
    });

    let on_open_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_| settings_open.set(true))
    };
    let on_sign_in = Callback::from(|_| {
        if let Some(window) = web_sys::window() {
            let _ = window.location().set_href("/api/auth/wca");
        }
    });
    let on_close_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_| settings_open.set(false))
    };
    let on_jump_back_in = {
        let ongoing_recaps = (*ongoing_recaps).clone();
        let recap_chooser_open = recap_chooser_open.clone();
        let navigator = navigator.clone();
        Callback::from(move |_| {
            if ongoing_recaps.len() == 1 {
                if let Some(navigator) = navigator.as_ref() {
                    open_recap(navigator, &ongoing_recaps[0].trainer_id);
                }
            } else {
                recap_chooser_open.set(!*recap_chooser_open);
            }
        })
    };
    let on_discard_all = {
        let ongoing_recaps = ongoing_recaps.clone();
        let recap_chooser_open = recap_chooser_open.clone();
        Callback::from(move |_| {
            if !confirm_discard("Discard all saved recap progress?") {
                return;
            }
            for item in ongoing_recaps.iter() {
                save_recap_progress(&item.selection_key, None);
            }
            ongoing_recaps.set(Vec::new());
            recap_chooser_open.set(false);
        })
    };

    html! {
        <main class="colFlex home-page">
            <div class="colFlex pad">
                <h3>{"Welcome to ALLG-Trainer"}</h3>
            </div>
            <div class="home-toolbar rowFlex pad">
                <div class="home-account rowFlex center">
                    if me.authenticated {
                        <span class="borderedContainer pad">
                            {if *offline {
                                format!("Signed in as {} (offline)", me.wca_id.as_deref().unwrap_or("WCA user"))
                            } else {
                                format!("Signed in as {}", me.wca_id.as_deref().unwrap_or("WCA user"))
                            }}
                        </span>
                        if !*offline {
                            <button class="abutton" onclick={on_logout}>{"Sign out"}</button>
                        }
                    } else if *offline {
                        <span class="borderedContainer pad">{"Offline mode"}</span>
                    } else {
                        <button class="abutton" onclick={on_sign_in}>{"Sign in with the WCA"}</button>
                    }
                </div>
                <div class="home-actions rowFlex">
                    <button
                        class="abutton iconButton settingsButton"
                        title="Settings"
                        aria-label="Settings"
                        onclick={on_open_settings}
                    >
                        <MaterialIcon name={SETTINGS_BUTTON} />
                    </button>
                </div>
            </div>

            if !ongoing_recaps.is_empty() {
                <div class="home-recap-banner colFlex">
                    <div class="home-recap-jump-row rowFlex">
                        <button
                            class="abutton home-recap-jump"
                            onclick={on_jump_back_in}
                        >
                            <b>{"Jump back in"}</b>
                            if ongoing_recaps.len() == 1 {
                                <span>
                                    {format!(
                                        "{} - {}/{}",
                                        ongoing_recaps[0].trainer_id,
                                        recap::completed(&ongoing_recaps[0].progress),
                                        ongoing_recaps[0].progress.selected.len()
                                    )}
                                </span>
                            } else {
                                <span>{format!("{} recaps in progress", ongoing_recaps.len())}</span>
                            }
                        </button>
                        if ongoing_recaps.len() == 1 {
                            <button
                                class="abutton iconButton compactButton"
                                title="Discard saved recap"
                                aria-label="Discard saved recap"
                                onclick={{
                                    let item = ongoing_recaps[0].clone();
                                    let ongoing_recaps = ongoing_recaps.clone();
                                    Callback::from(move |_| {
                                        discard_recap(item.clone(), ongoing_recaps.clone());
                                    })
                                }}
                            >
                                <MaterialIcon name="delete" />
                            </button>
                        }
                        if ongoing_recaps.len() > 1 {
                            <button
                                class="abutton iconButton compactButton"
                                title="Discard all saved recaps"
                                aria-label="Discard all saved recaps"
                                onclick={on_discard_all}
                            >
                                <MaterialIcon name="delete_sweep" />
                            </button>
                        }
                    </div>
                    if *recap_chooser_open && ongoing_recaps.len() > 1 {
                        <div class="home-recap-choices colFlex">
                            { for ongoing_recaps.iter().cloned().map(|item| {
                                let open_item = item.clone();
                                let discard_item = item.clone();
                                let ongoing_recaps = ongoing_recaps.clone();
                                html! {
                                    <div class="home-recap-choice-row rowFlex">
                                        <button
                                            class="abutton home-recap-choice"
                                            onclick={{
                                                let navigator = navigator.clone();
                                                Callback::from(move |_| {
                                                    if let Some(navigator) = navigator.as_ref() {
                                                        open_recap(navigator, &open_item.trainer_id);
                                                    }
                                                })
                                            }}
                                        >
                                            <b>{item.trainer_name.clone()}</b>
                                            <span>
                                                {format!(
                                                    "{}/{} recapped - {} left",
                                                    recap::completed(&item.progress),
                                                    item.progress.selected.len(),
                                                    item.progress.remaining.len() + 1
                                                )}
                                            </span>
                                        </button>
                                        <button
                                            class="abutton iconButton compactButton"
                                            title={format!("Discard {} recap", item.trainer_name)}
                                            aria-label={format!("Discard {} recap", item.trainer_name)}
                                            onclick={Callback::from(move |_| {
                                                discard_recap(discard_item.clone(), ongoing_recaps.clone());
                                            })}
                                        >
                                            <MaterialIcon name="delete" />
                                        </button>
                                    </div>
                                }
                            }) }
                        </div>
                    }
                </div>
            }

            if *editing {
                <div class="home-edit-help borderedContainer pad rowFlex center">
                    <span>{"Drag trainers or puzzle sections to rearrange them. Use the eye buttons to hide or show them."}</span>
                    <button
                        class="abutton compactButton home-reset-button"
                        title="Reset homepage to defaults"
                        aria-label="Reset homepage to defaults"
                        onclick={on_reset}
                    >
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                            <path d="M4 5v5h5M5 10a7 7 0 1 1 2 7" />
                        </svg>
                    </button>
                </div>
            }

            <div id="algtrainer-selections" class={classes!("rowFlex", "pad", editing.then_some("home-editing"))}>
                { for groups.into_iter().map(|(puzzle, entries)| {
                    let hidden = layout.hidden_puzzles.contains(&puzzle);
                    let puzzle_drop_key = format!("puzzle:{puzzle}");
                    let puzzle_is_drop_target =
                        drop_target.as_deref() == Some(puzzle_drop_key.as_str());
                    let icon = entries.first()
                        .or_else(|| trainers.iter().find(|trainer| trainer.puzzle == puzzle))
                        .map(|trainer| format!("/catalog/{}/icon.png", trainer.trainer_id))
                        .unwrap_or_default();
                    let on_drag_start = {
                        let puzzle = puzzle.clone();
                        let dragged_item = dragged_item.clone();
                        Callback::from(move |event: DragEvent| {
                            let value = format!("puzzle:{puzzle}");
                            start_drag(&event, &value);
                            dragged_item.set(Some(value));
                        })
                    };
                    let on_drag_over = {
                        let dragged_item = dragged_item.clone();
                        let drop_target = drop_target.clone();
                        let puzzle_drop_key = puzzle_drop_key.clone();
                        Callback::from(move |event: DragEvent| {
                            if dragged_item.as_deref().is_some_and(|item| item.starts_with("puzzle:")) {
                                event.prevent_default();
                                drop_target.set(Some(puzzle_drop_key.clone()));
                            }
                        })
                    };
                    let on_drag_end = {
                        let dragged_item = dragged_item.clone();
                        let drop_target = drop_target.clone();
                        Callback::from(move |_| {
                            dragged_item.set(None);
                            drop_target.set(None);
                        })
                    };
                    let on_drop = {
                        let puzzle = puzzle.clone();
                        let layout = layout.clone();
                        let persist_layout = persist_layout.clone();
                        let dragged_item = dragged_item.clone();
                        let drop_target = drop_target.clone();
                        Callback::from(move |event: DragEvent| {
                            event.stop_propagation();
                            event.prevent_default();
                            if let Some(dragged) = drag_value(&event) {
                                if let Some(source) = dragged.strip_prefix("puzzle:") {
                                    let mut next = layout.clone();
                                    home_layout::move_puzzle(&mut next, source, &puzzle);
                                    persist_layout.emit(next);
                                }
                            }
                            dragged_item.set(None);
                            drop_target.set(None);
                        })
                    };
                    let toggle_visibility = {
                        let puzzle = puzzle.clone();
                        let layout = layout.clone();
                        let persist_layout = persist_layout.clone();
                        Callback::from(move |_| {
                            let mut next = layout.clone();
                            if !next.hidden_puzzles.remove(&puzzle) {
                                next.hidden_puzzles.insert(puzzle.clone());
                            }
                            persist_layout.emit(next);
                        })
                    };
                    html! {
                        <div
                            class={classes!(
                                "borderedContainer",
                                "pad",
                                "colFlex",
                                "home-puzzle",
                                hidden.then_some("home-hidden"),
                                puzzle_is_drop_target.then_some("home-drop-before")
                            )}
                            draggable={if *editing { "true" } else { "false" }}
                            ondragstart={(*editing).then_some(on_drag_start)}
                            ondragover={(*editing).then_some(on_drag_over)}
                            ondrop={(*editing).then_some(on_drop)}
                            ondragend={(*editing).then_some(on_drag_end)}
                        >
                            <div class="puzzle-header borderedContainer pad">
                                <span class="home-drag-label">
                                    if *editing { <MaterialIcon name="drag_indicator" class="home-drag-handle" /> }
                                    <span>{puzzle.clone()}</span>
                                </span>
                                if *editing {
                                    <button
                                        class="home-visibility-button iconButton"
                                        title={if hidden { "Show puzzle section" } else { "Hide puzzle section" }}
                                        aria-label={if hidden { "Show puzzle section" } else { "Hide puzzle section" }}
                                        onclick={toggle_visibility}
                                    >
                                        <MaterialIcon name={if hidden { "visibility" } else { "visibility_off" }} />
                                    </button>
                                } else if !hidden {
                                    <img src={icon} />
                                }
                            </div>
                            <div class="rowFlex home-trainer-list">
                                { for entries.into_iter().map(|entry| {
                                    let trainer_hidden = layout.hidden_trainers.contains(&entry.trainer_id);
                                    let trainer_drop_key =
                                        format!("trainer:{puzzle}:{}", entry.trainer_id);
                                    let trainer_is_drop_target =
                                        drop_target.as_deref() == Some(trainer_drop_key.as_str());
                                    let on_drag_start = {
                                        let id = entry.trainer_id.clone();
                                        let puzzle = puzzle.clone();
                                        let dragged_item = dragged_item.clone();
                                        Callback::from(move |event: DragEvent| {
                                            let value = format!("trainer:{puzzle}:{id}");
                                            start_drag(&event, &value);
                                            dragged_item.set(Some(value));
                                        })
                                    };
                                    let on_drag_over = {
                                        let dragged_item = dragged_item.clone();
                                        let drop_target = drop_target.clone();
                                        let trainer_puzzle = puzzle.clone();
                                        let trainer_drop_key = trainer_drop_key.clone();
                                        Callback::from(move |event: DragEvent| {
                                            let Some(item) = dragged_item.as_deref() else { return };
                                            if item.strip_prefix(&format!("trainer:{trainer_puzzle}:")).is_some()
                                                || item.starts_with("puzzle:")
                                            {
                                                event.prevent_default();
                                                event.stop_propagation();
                                                drop_target.set(Some(if item.starts_with("puzzle:") {
                                                    format!("puzzle:{trainer_puzzle}")
                                                } else {
                                                    trainer_drop_key.clone()
                                                }));
                                            }
                                        })
                                    };
                                    let on_drag_end = {
                                        let dragged_item = dragged_item.clone();
                                        let drop_target = drop_target.clone();
                                        Callback::from(move |_| {
                                            dragged_item.set(None);
                                            drop_target.set(None);
                                        })
                                    };
                                    let on_drop = {
                                        let id = entry.trainer_id.clone();
                                        let trainer_puzzle = puzzle.clone();
                                        let layout = layout.clone();
                                        let persist_layout = persist_layout.clone();
                                        let dragged_item = dragged_item.clone();
                                        let drop_target = drop_target.clone();
                                        Callback::from(move |event: DragEvent| {
                                            event.stop_propagation();
                                            event.prevent_default();
                                            let Some(value) = drag_value(&event) else { return };
                                            let mut next = layout.clone();
                                            if let Some(source) = value.strip_prefix(&format!("trainer:{trainer_puzzle}:")) {
                                                home_layout::move_trainer(&mut next, &trainer_puzzle, source, &id);
                                                persist_layout.emit(next);
                                            } else if let Some(source) = value.strip_prefix("puzzle:") {
                                                home_layout::move_puzzle(&mut next, source, &trainer_puzzle);
                                                persist_layout.emit(next);
                                            }
                                            dragged_item.set(None);
                                            drop_target.set(None);
                                        })
                                    };
                                    let toggle_visibility = {
                                        let id = entry.trainer_id.clone();
                                        let layout = layout.clone();
                                        let persist_layout = persist_layout.clone();
                                        Callback::from(move |_| {
                                            let mut next = layout.clone();
                                            if !next.hidden_trainers.remove(&id) {
                                                next.hidden_trainers.insert(id.clone());
                                            }
                                            persist_layout.emit(next);
                                        })
                                    };
                                    if *editing {
                                        html! {
                                            <div
                                                class={classes!(
                                                    "abutton",
                                                    "grow",
                                                    "home-trainer",
                                                    trainer_hidden.then_some("home-hidden"),
                                                    trainer_is_drop_target.then_some("home-drop-before")
                                                )}
                                                draggable="true"
                                                ondragstart={on_drag_start}
                                                ondragover={on_drag_over}
                                                ondrop={on_drop}
                                                ondragend={on_drag_end}
                                            >
                                                <MaterialIcon name="drag_indicator" class="home-drag-handle" />
                                                <b>{entry.name}</b>
                                                <button
                                                    class="home-visibility-button iconButton"
                                                    title={if trainer_hidden { "Show trainer" } else { "Hide trainer" }}
                                                    aria-label={if trainer_hidden { "Show trainer" } else { "Hide trainer" }}
                                                    onclick={toggle_visibility}
                                                >
                                                    <MaterialIcon name={if trainer_hidden { "visibility" } else { "visibility_off" }} />
                                                </button>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <button
                                                class="abutton grow"
                                                onclick={{
                                                    let navigator = navigator.clone();
                                                    let trainer_id = entry.trainer_id.clone();
                                                    Callback::from(move |_| {
                                                        if let Some(navigator) = navigator.as_ref() {
                                                            navigator.push(&Route::Trainer {
                                                                id: trainer_id.clone(),
                                                            });
                                                            navigation::mark_selection(&trainer_id);
                                                        }
                                                    })
                                                }}
                                            >
                                                <b>{entry.name}</b>
                                            </button>
                                        }
                                    }
                                }) }
                            </div>
                        </div>
                    }
                }) }
                if let Some(message) = error.as_ref() {
                    <div class="borderedContainer pad">{message}</div>
                }
            </div>

            <div class="home-footer-actions rowFlex">
                <button
                    class="abutton iconButton home-edit-button"
                    title={if *editing { "Finish editing home page" } else { "Edit home page" }}
                    aria-label={if *editing { "Finish editing home page" } else { "Edit home page" }}
                    onclick={on_toggle_edit}
                >
                    <MaterialIcon name={if *editing { "done" } else { EDIT_BUTTON }} />
                    if has_new_trainers && !*editing {
                        <span class="home-unread-dot" aria-label="New trainers available"></span>
                    }
                </button>
            </div>
            <span class="version" style="text-align: center;">{crate::APP_VERSION}</span>

            if *settings_open {
                <SettingsDialog
                    settings={(*settings.settings).clone()}
                    settings_ready={settings.ready}
                    selection_key=""
                    include_name=true
                    include_image=true
                    home_page=true
                    on_update_settings={settings.update.clone()}
                    on_close={on_close_settings}
                />
            }
        </main>
    }
}

fn start_drag(event: &DragEvent, value: &str) {
    event.stop_propagation();
    if let Some(transfer) = event.data_transfer() {
        transfer.set_effect_allowed("move");
        let _ = transfer.set_data("text/plain", value);
    }
}

fn drag_value(event: &DragEvent) -> Option<String> {
    event
        .data_transfer()
        .and_then(|transfer| transfer.get_data("text/plain").ok())
        .filter(|value| !value.is_empty())
}

async fn load_ongoing_recaps(trainers: &[TrainerSummary], enabled: bool) -> Vec<OngoingRecap> {
    if !enabled {
        return Vec::new();
    }
    let mut recaps = Vec::new();
    for trainer in trainers {
        if let Some(progress) = load_recap_progress(&trainer.selection_key).await {
            if recap::is_eligible(&progress)
                && recap::is_valid_for_selection(&progress, &progress.selected)
            {
                recaps.push(OngoingRecap {
                    trainer_id: trainer.trainer_id.clone(),
                    trainer_name: trainer.name.clone(),
                    selection_key: trainer.selection_key.clone(),
                    progress,
                });
            }
        }
    }
    recaps.sort_by(|left, right| {
        left.trainer_name
            .cmp(&right.trainer_name)
            .then_with(|| left.trainer_id.cmp(&right.trainer_id))
    });
    recaps
}

fn open_recap(navigator: &Navigator, trainer_id: &str) {
    navigator.push(&Route::Trainer {
        id: trainer_id.to_owned(),
    });
    navigation::mark_selection(trainer_id);
    if let Some(window) = web_sys::window() {
        if let Ok(history) = window.history() {
            let _ = history.push_state_with_url(&JsValue::from_str("recap"), "", Some("?recap"));
        }
    }
}

fn discard_recap(item: OngoingRecap, ongoing_recaps: UseStateHandle<Vec<OngoingRecap>>) {
    if !confirm_discard(&format!(
        "Discard saved recap progress for \"{}\"?",
        item.trainer_name
    )) {
        return;
    }
    save_recap_progress(&item.selection_key, None);
    ongoing_recaps.set(
        ongoing_recaps
            .iter()
            .filter(|recap| recap.trainer_id != item.trainer_id)
            .cloned()
            .collect(),
    );
}

fn confirm_discard(message: &str) -> bool {
    web_sys::window().is_some_and(|window| window.confirm_with_message(message).unwrap_or(false))
}
