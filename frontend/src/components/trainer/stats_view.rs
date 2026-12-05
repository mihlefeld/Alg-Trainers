use crate::components::material_icon::MaterialIcon;
use crate::components::trainer::presets_panel::PresetsPanel;
use crate::components::trainer::stats_dialog::locale_datetime;
use crate::logic::case_stats::{
    build_rows, compare_rows, row_matches, CaseStatsRow, RowFilter, StatColumn,
};
use crate::logic::selection;
use crate::models::{SelectionPreset, StoredResult, TrainerBundle};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum StatsTab {
    Table,
    Graphs,
}

fn format_cell(row: &CaseStatsRow, column: StatColumn) -> String {
    let dash = || "–".to_owned();
    match column {
        StatColumn::Algset => row.algset.clone(),
        StatColumn::Group => row.group.clone(),
        StatColumn::Name => row.name.clone(),
        StatColumn::Count => row.count.to_string(),
        StatColumn::Datetime => {
            if row.last_datetime.is_empty() {
                dash()
            } else {
                locale_datetime(&row.last_datetime, false)
            }
        }
        StatColumn::Invalidated | StatColumn::HintOpened => row
            .number(column)
            .map(|value| format!("{value:.1}%"))
            .unwrap_or_else(dash),
        _ => row
            .number(column)
            .map(|value| format!("{value:.2}"))
            .unwrap_or_else(dash),
    }
}

fn parse_bound(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok()
}

#[derive(Properties, PartialEq)]
pub struct StatsViewProps {
    pub bundle: Rc<TrainerBundle>,
    pub results: Vec<StoredResult>,
    pub presets: BTreeMap<String, SelectionPreset>,
    pub on_open_case_stats: Callback<String>,
    pub on_save_preset: Callback<(String, SelectionPreset)>,
    pub on_delete_preset: Callback<String>,
    pub on_open_settings: Callback<()>,
}

#[function_component(StatsView)]
pub fn stats_view(props: &StatsViewProps) -> Html {
    let bundle = &props.bundle;
    let tab = use_state(|| StatsTab::Table);
    let columns = use_state(StatColumn::defaults);
    let only_with_solves = use_state(|| true);
    let query = use_state(String::new);
    let range_text = use_state(BTreeMap::<StatColumn, (String, String)>::new);
    let sort = use_state(|| None::<(StatColumn, bool)>);
    let case_filter = {
        let bundle = bundle.clone();
        use_state(move || {
            bundle
                .cases
                .iter()
                .map(|case| case.case_id.clone())
                .collect::<BTreeSet<_>>()
        })
    };

    let rows = build_rows(bundle, &props.results);
    let filter = RowFilter {
        only_with_solves: *only_with_solves,
        query: (*query).clone(),
        ranges: range_text
            .iter()
            .map(|(column, (min, max))| (*column, (parse_bound(min), parse_bound(max))))
            .collect(),
    };
    let mut visible = rows
        .iter()
        .filter(|row| case_filter.contains(&row.case_id) && row_matches(row, &filter, &columns))
        .collect::<Vec<_>>();
    if let Some((column, ascending)) = *sort {
        visible.sort_by(|left, right| {
            let order = compare_rows(left, right, column);
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
    }
    let visible_ids = rows
        .iter()
        .filter(|row| visible.iter().any(|shown| shown.case_id == row.case_id))
        .map(|row| row.case_id.clone())
        .collect::<Vec<_>>();
    let shown_columns = StatColumn::ALL
        .into_iter()
        .filter(|column| columns.contains(column))
        .collect::<Vec<_>>();

    let known_ids = rows
        .iter()
        .map(|row| row.case_id.clone())
        .collect::<BTreeSet<_>>();
    let on_use_preset = {
        let case_filter = case_filter.clone();
        let known_ids = known_ids.clone();
        Callback::from(move |preset: SelectionPreset| {
            case_filter.set(
                preset
                    .sel_cases
                    .into_iter()
                    .filter(|id| known_ids.contains(id))
                    .collect(),
            );
        })
    };
    let on_add_preset = {
        let case_filter = case_filter.clone();
        let known_ids = known_ids.clone();
        Callback::from(move |preset: SelectionPreset| {
            let mut next = (*case_filter).clone();
            next.extend(
                preset
                    .sel_cases
                    .into_iter()
                    .filter(|id| known_ids.contains(id)),
            );
            case_filter.set(next);
        })
    };
    let on_remove_preset = {
        let case_filter = case_filter.clone();
        Callback::from(move |preset: SelectionPreset| {
            let mut next = (*case_filter).clone();
            for id in &preset.sel_cases {
                next.remove(id);
            }
            case_filter.set(next);
        })
    };
    let save_current_filter = {
        let on_save = props.on_save_preset.clone();
        let algsets = selection::default_selected_algsets(bundle);
        Callback::from(move |name: String| {
            on_save.emit((
                name,
                SelectionPreset {
                    sel_cases: visible_ids.clone(),
                    selected_alg_sets: algsets.clone(),
                    deleted: false,
                },
            ));
        })
    };

    let tab_button = |value: StatsTab, label: &'static str, summary: String| {
        let tab_state = tab.clone();
        html! {
            <button
                type="button"
                role="tab"
                aria-selected={(*tab == value).to_string()}
                class={classes!(
                    "borderedContainer",
                    "pad",
                    "statsTab",
                    if *tab == value { "itemSel" } else { "itemUnsel" }
                )}
                onclick={Callback::from(move |_| tab_state.set(value))}
            >
                <b>{label}</b>
                <span class="statsTabSummary">{summary}</span>
            </button>
        }
    };

    let solved_cases = rows.iter().filter(|row| row.count > 0).count();
    let total_solves = rows.iter().map(|row| row.count).sum::<usize>();

    html! {
        <div
            id="statsLayout"
            class="colFlex scroller"
            style="margin: 0.5em; width: fit-content; display:flex; min-width: 50vw; max-width: 100%;"
        >
            <div class="rowFlex center" style="justify-content: center;">
                <h1 id="trainerTitle">{format!("{} stats", bundle.title)}</h1>
                <div id="settingsButton">
                    <button
                        onclick={{
                            let cb = props.on_open_settings.clone();
                            Callback::from(move |_| cb.emit(()))
                        }}
                        title="Settings"
                        aria-label="Settings"
                        class="abutton iconButton settingsButton"
                    >
                        <MaterialIcon name="settings" />
                    </button>
                </div>
            </div>
            <button
                class="abutton iconButton overviewBackButton"
                title="Back to selection"
                aria-label="Back to selection"
                onclick={Callback::from(|_| {
                    if let Some(history) = web_sys::window().and_then(|window| window.history().ok()) {
                        let _ = history.back();
                    }
                })}
            >
                <MaterialIcon name="arrow_back" />
            </button>

            <div class="rowFlex statsTabs" role="tablist">
                {tab_button(
                    StatsTab::Table,
                    "Cases",
                    format!("{solved_cases}/{} practiced · {total_solves} solves", rows.len()),
                )}
                {tab_button(StatsTab::Graphs, "Graphs", "Coming soon".to_owned())}
            </div>

            if *tab == StatsTab::Table {
                <PresetsPanel
                    trainer_id={bundle.trainer_id.clone()}
                    presets={props.presets.clone()}
                    default_selected={selection::default_selected_cases(bundle)}
                    default_selected_algsets={selection::default_selected_algsets(bundle)}
                    on_use_preset={on_use_preset}
                    on_add_to_selection={on_add_preset}
                    on_remove_from_selection={on_remove_preset}
                    on_create_preset={save_current_filter.clone()}
                    on_update_preset={save_current_filter}
                    on_delete_preset={props.on_delete_preset.clone()}
                    on_open_dialog={Callback::noop()}
                    show_links={false}
                />

                <div class="borderedContainer pad colFlex statsFilterPanel">
                    <div class="rowFlex statsFilterRow">
                        <input
                            type="search"
                            class="statsSearch"
                            placeholder="Search algset, group or name"
                            value={(*query).clone()}
                            oninput={{
                                let query = query.clone();
                                Callback::from(move |event: InputEvent| {
                                    query.set(event.target_unchecked_into::<HtmlInputElement>().value());
                                })
                            }}
                        />
                        <label class="statsCheck">
                            <input
                                type="checkbox"
                                checked={*only_with_solves}
                                onchange={{
                                    let only_with_solves = only_with_solves.clone();
                                    Callback::from(move |event: Event| {
                                        only_with_solves.set(event.target_unchecked_into::<HtmlInputElement>().checked());
                                    })
                                }}
                            />
                            <span>{"Only cases with solves"}</span>
                        </label>
                        <span class="statsFilterCount">
                            {format!("{}/{} cases in preset filter", case_filter.len(), known_ids.len())}
                        </span>
                        <button
                            type="button"
                            class="abutton"
                            disabled={case_filter.len() == known_ids.len()}
                            onclick={{
                                let case_filter = case_filter.clone();
                                let known_ids = known_ids.clone();
                                Callback::from(move |_| case_filter.set(known_ids.clone()))
                            }}
                        >
                            {"All cases"}
                        </button>
                    </div>
                    <div class="statsColumnPicker rowFlex" style="flex-wrap:wrap;">
                        <b>{"Columns"}</b>
                        { for StatColumn::ALL.into_iter().map(|column| {
                            let columns = columns.clone();
                            let checked = columns.contains(&column);
                            html! {
                                <label class="statsCheck">
                                    <input
                                        type="checkbox"
                                        {checked}
                                        onchange={Callback::from(move |event: Event| {
                                            let mut next = (*columns).clone();
                                            if event.target_unchecked_into::<HtmlInputElement>().checked() {
                                                next.insert(column);
                                            } else {
                                                next.remove(&column);
                                            }
                                            columns.set(next);
                                        })}
                                    />
                                    <span>{column.label()}</span>
                                </label>
                            }
                        }) }
                    </div>
                    <div class="statsRanges rowFlex" style="flex-wrap:wrap;">
                        { for shown_columns.iter().copied().filter(|column| column.is_numeric()).map(|column| {
                            let (min, max) = range_text.get(&column).cloned().unwrap_or_default();
                            let on_bound = |is_min: bool| {
                                let range_text = range_text.clone();
                                Callback::from(move |event: InputEvent| {
                                    let value = event.target_unchecked_into::<HtmlInputElement>().value();
                                    let mut next = (*range_text).clone();
                                    let entry = next.entry(column).or_default();
                                    if is_min {
                                        entry.0 = value;
                                    } else {
                                        entry.1 = value;
                                    }
                                    range_text.set(next);
                                })
                            };
                            html! {
                                <div class="statsRange rowFlex center">
                                    <span>{column.label()}</span>
                                    <input type="number" step="any" placeholder="min" value={min} oninput={on_bound(true)} />
                                    <span>{"–"}</span>
                                    <input type="number" step="any" placeholder="max" value={max} oninput={on_bound(false)} />
                                </div>
                            }
                        }) }
                    </div>
                </div>

                <div class="borderedContainer caseStatsScroller">
                    <table class="caseStatsTable">
                        <thead>
                            <tr>
                                { for shown_columns.iter().copied().map(|column| {
                                    let sort = sort.clone();
                                    let active = (*sort).filter(|(current, _)| *current == column);
                                    let onclick = Callback::from(move |_| {
                                        sort.set(match *sort {
                                            Some((current, ascending)) if current == column => Some((column, !ascending)),
                                            _ => Some((column, !column.is_numeric())),
                                        });
                                    });
                                    html! {
                                        <th class={column.is_numeric().then_some("statsNumeric")}>
                                            <button type="button" {onclick}>
                                                {column.label()}
                                                if let Some((_, ascending)) = active {
                                                    <MaterialIcon name={if ascending { "arrow_upward" } else { "arrow_downward" }} />
                                                }
                                            </button>
                                        </th>
                                    }
                                }) }
                            </tr>
                        </thead>
                        <tbody>
                            { for visible.iter().map(|row| {
                                let on_open = props.on_open_case_stats.clone();
                                let case_id = row.case_id.clone();
                                html! {
                                    <tr
                                        class="statsRow"
                                        tabindex="0"
                                        onclick={Callback::from(move |_| on_open.emit(case_id.clone()))}
                                    >
                                        { for shown_columns.iter().copied().map(|column| html! {
                                            <td class={column.is_numeric().then_some("statsNumeric")}>
                                                {format_cell(row, column)}
                                            </td>
                                        }) }
                                    </tr>
                                }
                            }) }
                        </tbody>
                    </table>
                    if visible.is_empty() {
                        <p class="statsEmpty">{"No cases match these filters."}</p>
                    }
                </div>
                <span class="statsRowCount">{format!("{} cases shown", visible.len())}</span>
            } else {
                <div class="borderedContainer pad statsGraphs"></div>
            }
        </div>
    }
}
