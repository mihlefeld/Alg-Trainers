use crate::components::case_image::CaseImage;
use crate::components::material_icon::MaterialIcon;
use crate::components::trainer::{HintDialog, SearchPanel, SettingsDialog};
use crate::logic::{algs, cube_schemes, search, theme};
use crate::models::{DisplayAlg, SavedSearchQuery, TrainerBundle, TrainerCase, UserAlgState};
use crate::navigation;
use crate::services::api::fetch_trainer_bundle;
use crate::services::settings::use_settings;
use crate::services::storage::{load_custom_algs, randomAlgId, save_custom_algs};
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::MouseEvent;
use yew::prelude::*;
use yew_router::prelude::use_navigator;

#[function_component(AlgSheetPage)]
pub fn alg_sheet_page() -> Html {
    let navigator = use_navigator();
    let bundle = use_state(|| None::<TrainerBundle>);
    let active_algset = use_state(String::new);
    let query = use_state(String::new);
    let search_cells = use_state(BTreeMap::<usize, String>::new);
    let search_color = use_state(|| search::search_color_names()[0].to_owned());
    let search_all_angles = use_state(|| true);
    let active_search_query = use_state(String::new);
    let editing_search_query = use_state(|| false);
    let custom_algs = use_state(BTreeMap::<String, Vec<UserAlgState>>::new);
    let hint_open = use_state(|| false);
    let hint_case = use_state(|| None::<TrainerCase>);
    let settings_open = use_state(|| false);
    let settings_ctx = use_settings();
    let settings_ref = use_mut_ref(|| settings_ctx.settings.clone());
    *settings_ref.borrow_mut() = settings_ctx.settings.clone();

    {
        use_effect_with((), move |_| {
            theme::set_body_background("var(--backgroundDarker)");
            || ()
        });
    }

    {
        let bundle = bundle.clone();
        use_effect_with((), move |_| {
            let id = web_sys::window()
                .and_then(|window| window.location().search().ok())
                .unwrap_or_default()
                .strip_prefix("?algset=")
                .unwrap_or("")
                .to_owned();
            navigation::ensure_alg_sheet_history(&id);
            spawn_local(async move {
                if let Ok(value) = fetch_trainer_bundle(&id).await {
                    bundle.set(Some(value));
                }
            });
            || ()
        });
    }

    {
        let custom_algs = custom_algs.clone();
        let loaded = bundle.clone();
        let dependency = bundle
            .as_ref()
            .map(|value| value.selection_key.clone())
            .unwrap_or_default();
        use_effect_with(dependency, move |_| {
            if let Some(bundle) = loaded.as_ref() {
                let selection_key = bundle.selection_key.clone();
                let cases = bundle.cases.clone();
                spawn_local(async move {
                    let loaded_algs = load_custom_algs(&selection_key, &cases).await;
                    if !loaded_algs.is_empty() {
                        custom_algs.set(loaded_algs);
                    }
                });
            }
            || ()
        });
    }

    {
        let query = query.clone();
        let search_cells = search_cells.clone();
        let search_all_angles = search_all_angles.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        let settings = settings_ctx.settings.clone();
        let trainer_id = bundle
            .as_ref()
            .map(|value| value.trainer_id.clone())
            .unwrap_or_default();
        use_effect_with(trainer_id.clone(), move |_| {
            if !trainer_id.is_empty() {
                let saved = search::saved_queries(&settings, &trainer_id);
                if let Some((name, initial)) = saved.default_query.as_ref().and_then(|name| {
                    saved
                        .queries
                        .get(name)
                        .map(|initial| (name.clone(), initial.clone()))
                }) {
                    query.set(initial.query);
                    search_cells.set(initial.cells);
                    search_all_angles.set(initial.all_angles);
                    active_search_query.set(name);
                } else {
                    query.set(String::new());
                    search_cells.set(BTreeMap::new());
                    search_all_angles.set(true);
                    active_search_query.set(String::new());
                }
                editing_search_query.set(false);
            }
            || ()
        });
    }

    let Some(bundle) = bundle.as_ref() else {
        return html! { <main class="colFlex pad"><h1>{"Loading algorithm sheet..."}</h1></main> };
    };

    let needle = query.trim().to_lowercase();
    let saved_searches = search::saved_queries(&settings_ctx.settings, &bundle.trainer_id);
    let compact_group_layout = settings_ctx
        .settings
        .get("compactCaseGroupLayout")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let cube_colors = Rc::new(cube_schemes::active_colors(
        &settings_ctx.settings,
        &bundle.trainer_id,
        &bundle.puzzle,
    ));
    let cases = bundle
        .cases
        .iter()
        .map(|case| (case.case_id.clone(), case))
        .collect::<BTreeMap<_, _>>();
    let selected_algset = bundle
        .algsets
        .iter()
        .find(|algset| algset.name == *active_algset)
        .or_else(|| bundle.algsets.first());

    let on_close_hint = {
        let hint_open = hint_open.clone();
        Callback::from(move |_| hint_open.set(false))
    };
    let on_step_hint = {
        let hint_case = hint_case.clone();
        let hint_cases = bundle.cases.clone();
        Callback::from(move |step: isize| {
            if hint_cases.is_empty() {
                return;
            }
            let current = hint_case.as_ref().and_then(|case| {
                hint_cases
                    .iter()
                    .position(|candidate| candidate.case_id == case.case_id)
            });
            if let Some(current) = current {
                let next =
                    ((current as isize + step).rem_euclid(hint_cases.len() as isize)) as usize;
                hint_case.set(Some(hint_cases[next].clone()));
            }
        })
    };
    let on_save_alg = {
        let custom_algs = custom_algs.clone();
        let hint_case = hint_case.clone();
        let selection_key = bundle.selection_key.clone();
        Callback::from(move |(alg_id, value): (Option<String>, String)| {
            let Some(case) = hint_case.as_ref() else {
                return;
            };
            if let Some(next) =
                algs::upsert_user_alg(&custom_algs, case, alg_id.as_deref(), randomAlgId, &value)
            {
                custom_algs.set(next.clone());
                save_custom_algs(&selection_key, &next);
            }
        })
    };
    let on_hide_alg = {
        let custom_algs = custom_algs.clone();
        let hint_case = hint_case.clone();
        let selection_key = bundle.selection_key.clone();
        Callback::from(move |item: DisplayAlg| {
            let Some(case) = hint_case.as_ref() else {
                return;
            };
            let next = algs::hide_alg(&custom_algs, &case.case_id, item);
            custom_algs.set(next.clone());
            save_custom_algs(&selection_key, &next);
        })
    };
    let on_delete_alg = {
        let custom_algs = custom_algs.clone();
        let hint_case = hint_case.clone();
        let selection_key = bundle.selection_key.clone();
        Callback::from(move |alg_id: String| {
            let Some(case) = hint_case.as_ref() else {
                return;
            };
            let next = algs::delete_alg(&custom_algs, &case.case_id, &alg_id);
            custom_algs.set(next.clone());
            save_custom_algs(&selection_key, &next);
        })
    };
    let on_reorder_alg = {
        let custom_algs = custom_algs.clone();
        let hint_case = hint_case.clone();
        let selection_key = bundle.selection_key.clone();
        Callback::from(move |(from, to): (String, String)| {
            let Some(case) = hint_case.as_ref() else {
                return;
            };
            if let Some(next) = algs::reorder_alg(&custom_algs, case, &from, &to) {
                custom_algs.set(next.clone());
                save_custom_algs(&selection_key, &next);
            }
        })
    };
    let on_close_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_| settings_open.set(false))
    };
    let on_search_query_change = {
        let query = query.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        Callback::from(move |value: String| {
            query.set(value);
            active_search_query.set(String::new());
            editing_search_query.set(true);
        })
    };
    let on_search_cells_change = {
        let search_cells = search_cells.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        Callback::from(move |value: BTreeMap<usize, String>| {
            search_cells.set(value);
            active_search_query.set(String::new());
            editing_search_query.set(true);
        })
    };
    let on_search_color_change = {
        let search_color = search_color.clone();
        Callback::from(move |value: String| search_color.set(value))
    };
    let on_search_all_angles_change = {
        let search_all_angles = search_all_angles.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        Callback::from(move |value: bool| {
            search_all_angles.set(value);
            active_search_query.set(String::new());
            editing_search_query.set(true);
        })
    };
    let on_save_search_query = {
        let settings_ref = settings_ref.clone();
        let on_update_settings = settings_ctx.update.clone();
        let trainer_id = bundle.trainer_id.clone();
        let query = query.clone();
        let search_cells = search_cells.clone();
        let search_all_angles = search_all_angles.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        Callback::from(move |(name, make_default): (String, bool)| {
            let mut next_settings = settings_ref.borrow().as_ref().clone();
            let mut saved = search::saved_queries(&next_settings, &trainer_id);
            saved.queries.insert(
                name.clone(),
                SavedSearchQuery {
                    query: (*query).clone(),
                    cells: (*search_cells).clone(),
                    all_angles: *search_all_angles,
                },
            );
            if make_default {
                saved.default_query = Some(name.clone());
            }
            search::store_saved_queries(&mut next_settings, &trainer_id, saved);
            on_update_settings.emit(next_settings);
            active_search_query.set(name);
            editing_search_query.set(false);
        })
    };
    let on_use_search_query = {
        let settings_ref = settings_ref.clone();
        let trainer_id = bundle.trainer_id.clone();
        let query = query.clone();
        let search_cells = search_cells.clone();
        let search_all_angles = search_all_angles.clone();
        let active_search_query = active_search_query.clone();
        let editing_search_query = editing_search_query.clone();
        Callback::from(move |name: String| {
            if name.is_empty() {
                query.set(String::new());
                search_cells.set(BTreeMap::new());
                search_all_angles.set(true);
                active_search_query.set(String::new());
                editing_search_query.set(false);
                return;
            }
            let saved = search::saved_queries(&settings_ref.borrow(), &trainer_id);
            if let Some(saved_query) = saved.queries.get(&name) {
                query.set(saved_query.query.clone());
                search_cells.set(saved_query.cells.clone());
                search_all_angles.set(saved_query.all_angles);
                active_search_query.set(name);
                editing_search_query.set(false);
            } else {
                active_search_query.set(String::new());
                editing_search_query.set(true);
            }
        })
    };
    let on_set_default_search_query = {
        let settings_ref = settings_ref.clone();
        let on_update_settings = settings_ctx.update.clone();
        let trainer_id = bundle.trainer_id.clone();
        Callback::from(move |(name, is_default): (String, bool)| {
            let mut next_settings = settings_ref.borrow().as_ref().clone();
            let mut saved = search::saved_queries(&next_settings, &trainer_id);
            if !name.is_empty() && !saved.queries.contains_key(&name) {
                return;
            }
            saved.default_query = if is_default && !name.is_empty() {
                Some(name)
            } else {
                None
            };
            search::store_saved_queries(&mut next_settings, &trainer_id, saved);
            on_update_settings.emit(next_settings);
        })
    };
    let on_delete_search_query = {
        let settings_ref = settings_ref.clone();
        let on_update_settings = settings_ctx.update.clone();
        let on_use_search_query = on_use_search_query.clone();
        let trainer_id = bundle.trainer_id.clone();
        Callback::from(move |name: String| {
            let mut next_settings = settings_ref.borrow().as_ref().clone();
            let mut saved = search::saved_queries(&next_settings, &trainer_id);
            saved.queries.remove(&name);
            if saved.default_query.as_deref() == Some(name.as_str()) {
                saved.default_query = None;
            }
            search::store_saved_queries(&mut next_settings, &trainer_id, saved);
            on_update_settings.emit(next_settings);
            on_use_search_query.emit(String::new());
        })
    };

    html! {
        <main id="algSheetLayout" class="colFlex" style="align-items:center;width:100%;">
            <div class="rowFlex center algSheetHeader">
                <h1>{format!("{} algorithms", bundle.title)}</h1>
            </div>
            <button
                class="abutton iconButton overviewBackButton"
                title="Back"
                aria-label="Back"
                onclick={{
                    let navigator = navigator.clone();
                    Callback::from(move |_| {
                        if let Some(navigator) = navigator.as_ref() {
                            navigator.back();
                        }
                    })
                }}
            >
                <MaterialIcon name="arrow_back" />
            </button>
            <button
                class="abutton iconButton settingsButton"
                title="Settings"
                aria-label="Settings"
                onclick={{
                    let settings_open = settings_open.clone();
                    Callback::from(move |_| settings_open.set(true))
                }}
            >
                <MaterialIcon name="settings" />
            </button>
            <div class="algSheetSearch">
                <SearchPanel
                    bundle={Rc::new(bundle.clone())}
                    cube_colors={cube_colors.clone()}
                    query={(*query).clone()}
                    cells={(*search_cells).clone()}
                    active_color={(*search_color).clone()}
                    all_angles={*search_all_angles}
                    saved_queries={saved_searches.queries}
                    active_query={(*active_search_query).clone()}
                    editing_query={*editing_search_query}
                    default_query={saved_searches.default_query}
                    on_query_change={on_search_query_change}
                    on_cells_change={on_search_cells_change}
                    on_color_change={on_search_color_change}
                    on_all_angles_change={on_search_all_angles_change}
                    on_save_query={on_save_search_query}
                    on_use_query={on_use_search_query}
                    on_set_default_query={on_set_default_search_query}
                    on_delete_query={on_delete_search_query}
                />
            </div>
            if bundle.algsets.len() > 1 {
                <div class="rowFlex algsetSelectors algsheetAlgsetSelectors">
                    {for bundle.algsets.iter().map(|algset| {
                        let active = selected_algset
                            .is_some_and(|selected| selected.name == algset.name);
                        let case_ids = algset.groups.iter()
                            .filter_map(|group_name| bundle.groups.iter().find(|group| &group.name == group_name))
                            .flat_map(|group| group.cases.iter())
                            .filter_map(|id| cases.get(id))
                            .collect::<Vec<_>>();
                        let visible_count = case_ids.iter()
                            .filter(|case| search::case_matches_search(
                                case,
                                bundle,
                                &needle,
                                &search_cells,
                                *search_all_angles,
                            ))
                            .count();
                        let algset_name = algset.name.clone();
                        let active_algset = active_algset.clone();
                        html! {
                            <button
                                type="button"
                                class={classes!(
                                    "borderedContainer",
                                    "pad",
                                    if active { "itemSel" } else { "itemUnsel" }
                                )}
                                aria-pressed={active.to_string()}
                                onclick={Callback::from(move |_| active_algset.set(algset_name.clone()))}
                            >
                                {format!("{} ({}/{})", algset.name, visible_count, case_ids.len())}
                            </button>
                        }
                    })}
                </div>
            }
            <div class="algsheetGrid">
                {if let Some(algset) = selected_algset {
                    let needle = needle.clone();
                    let search_cells = (*search_cells).clone();
                    let search_all_angles = *search_all_angles;
                    let cases = cases.clone();
                    let custom_algs = custom_algs.clone();
                    let cube_colors = cube_colors.clone();
                    html! {
                        <section class="algsheetAlgset fullSpan">
                            <div class="borderedContainer itemUnsel pad groupNameDiv fullSpan"><b>{&algset.name}</b></div>
                            <div class={classes!(
                                "algsheetAlgsetGroups",
                                compact_group_layout.then_some("algsheetAlgsetGroupsCompact")
                            )}>
                                {for algset.groups.iter().filter_map(|group_name| bundle.groups.iter().find(|group| &group.name == group_name)).map(|group| {
                                    let visible_cases = group.cases.iter()
                                        .filter_map(|id| cases.get(id).copied())
                                        .filter(|case| search::case_matches_search(
                                        case,
                                        bundle,
                                        &needle,
                                        &search_cells,
                                        search_all_angles,
                                        ))
                                        .collect::<Vec<_>>();
                                    if visible_cases.is_empty() {
                                        return Html::default();
                                    }
                                    let columns = visible_cases
                                        .len()
                                        .max(1)
                                        .min(bundle.max_algs_per_row.max(1) as usize);
                                    let group_width = columns as f32 * 18.0 + (columns - 1) as f32 * 0.2;
                                    html! {
                                        <section
                                            class="algsheetGroup"
                                            style={format!("--algsheet-group-width:{group_width}em;")}
                                        >
                                        <div class="borderedContainer itemUnsel pad groupNameDiv fullSpan">{&group.name}</div>
                                        <div class="algsheetGroupCases">
                                            {for visible_cases.into_iter().map(|case| html! {
                                                <section class="algsheetCase colFlex">
                                                    <div
                                                        class="itemUnsel borderedContainer algsheetCaseImage"
                                                        oncontextmenu={{
                                                            let hint_open = hint_open.clone();
                                                            let hint_case = hint_case.clone();
                                                            let case = case.clone();
                                                            Callback::from(move |event: MouseEvent| {
                                                                event.prevent_default();
                                                                hint_case.set(Some(case.clone()));
                                                                hint_open.set(true);
                                                            })
                                                        }}
                                                        >
                                                        <b class="caseName">{&case.name}</b>
                                                        <span class="caseSetup">{case.setup.as_deref().unwrap_or("")}</span>
                                                        if let Some(svg) = case.image_svg.as_ref() {
                                                            <CaseImage svg={svg.clone()} colors={cube_colors.clone()} class="caseImage" />
                                                        }
                                                    </div>
                                                    <div class="colFlex algsheetAlgs">
                                                        {for algs::display_algs(case, &custom_algs).into_iter().map(|alg| html! {
                                                            <button
                                                                type="button"
                                                                class="borderedContainer pad algsheetAlg"
                                                                title="Copy algorithm"
                                                                onclick={{
                                                                    let value = alg.alg.clone();
                                                                    Callback::from(move |_| {
                                                                        if let Some(window) = web_sys::window() {
                                                                            let clipboard = window.navigator().clipboard();
                                                                            let _ = clipboard.write_text(&value);
                                                                        }
                                                                    })
                                                                }}
                                                            >
                                                                {alg.alg}
                                                            </button>
                                                        })}
                                                    </div>
                                                </section>
                                            })}
                                        </div>
                                        </section>
                                    }
                                    })}
                            </div>
                        </section>
                    }
                } else {
                    Html::default()
                }}
            </div>
            if *hint_open {
                <HintDialog
                    case={(*hint_case).clone()}
                    custom_algs={(*custom_algs).clone()}
                    cube_colors={cube_colors.clone()}
                    on_close={on_close_hint.clone()}
                    on_prev={{
                        let cb = on_step_hint.clone();
                        Callback::from(move |_| cb.emit(-1))
                    }}
                    on_next={{
                        let cb = on_step_hint.clone();
                        Callback::from(move |_| cb.emit(1))
                    }}
                    on_save_alg={on_save_alg}
                    on_hide_alg={on_hide_alg}
                    on_delete_alg={on_delete_alg}
                    on_reorder_alg={on_reorder_alg}
                    on_open_stats={Callback::from(|_| {})}
                />
            }
            if *settings_open {
                <SettingsDialog
                    settings={(*settings_ctx.settings).clone()}
                    settings_ready={settings_ctx.ready}
                    selection_key={bundle.selection_key.clone()}
                    include_name={bundle.include_name}
                    include_image={bundle.include_image}
                    on_update_settings={settings_ctx.update.clone()}
                    on_close={on_close_settings}
                />
            }
        </main>
    }
}
