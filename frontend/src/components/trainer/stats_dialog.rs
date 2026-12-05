use crate::components::material_icon::MaterialIcon;
use crate::components::modal::ModalDialog;
use crate::logic::results::compute_case_stats;
use crate::models::{StoredResult, TrainerCase};
use js_sys::{Date, Object, Reflect};
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen::JsValue;
use web_sys::HtmlInputElement;
use yew::prelude::*;

const RESULTS_PER_PAGE: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum ResultSort {
    Datetime,
    Time,
}

fn date_part(datetime: &str) -> &str {
    datetime.split('T').next().unwrap_or(datetime)
}

fn filtered_and_sorted_results<'a>(
    results: impl IntoIterator<Item = &'a StoredResult>,
    query: &str,
    date_from: &str,
    date_to: &str,
    sort: ResultSort,
    ascending: bool,
) -> Vec<&'a StoredResult> {
    let query = query.trim().to_lowercase();
    let mut filtered = results
        .into_iter()
        .filter(|result| {
            let date = date_part(&result.datetime);
            (date_from.is_empty() || date >= date_from)
                && (date_to.is_empty() || date <= date_to)
                && (query.is_empty()
                    || result.datetime.to_lowercase().contains(&query)
                    || format_result_seconds(result.ms).contains(&query))
        })
        .collect::<Vec<_>>();
    filtered.sort_by(|left, right| {
        let order = match sort {
            ResultSort::Datetime => left
                .datetime
                .cmp(&right.datetime)
                .then_with(|| left.id.cmp(&right.id)),
            ResultSort::Time => left.ms.cmp(&right.ms).then_with(|| {
                left.datetime
                    .cmp(&right.datetime)
                    .then_with(|| left.id.cmp(&right.id))
            }),
        };
        if ascending {
            order
        } else {
            order.reverse()
        }
    });
    filtered
}

fn format_result_seconds(ms: i64) -> String {
    format!("{:.2}", (ms / 10) as f64 / 100.0)
}

fn browser_locale() -> String {
    web_sys::window()
        .and_then(|window| window.navigator().language())
        .filter(|locale| !locale.is_empty())
        .unwrap_or_else(|| "en-US".to_owned())
}

pub(super) fn locale_datetime(datetime: &str, date_only: bool) -> String {
    let date = Date::new(&JsValue::from_str(datetime));
    if !date.get_time().is_finite() {
        return if date_only {
            date_part(datetime).to_owned()
        } else {
            datetime.to_owned()
        };
    }
    let options = Object::new();
    let _ = Reflect::set(
        options.as_ref(),
        &JsValue::from_str("dateStyle"),
        &JsValue::from_str("medium"),
    );
    if !date_only {
        let _ = Reflect::set(
            options.as_ref(),
            &JsValue::from_str("timeStyle"),
            &JsValue::from_str("short"),
        );
    }
    date.to_locale_string(&browser_locale(), options.as_ref())
        .as_string()
        .unwrap_or_else(|| datetime.to_owned())
}

fn sort_indicator(active: bool, ascending: bool) -> Option<&'static str> {
    if !active {
        None
    } else if ascending {
        Some("arrow_upward")
    } else {
        Some("arrow_downward")
    }
}

#[derive(Properties, PartialEq)]
pub struct StatsDialogProps {
    pub case_id: String,
    pub results: Vec<StoredResult>,
    pub cases_by_id: Rc<BTreeMap<String, TrainerCase>>,
    pub on_close: Callback<()>,
    pub on_delete_result: Callback<String>,
    pub on_open_hint: Callback<()>,
}

#[function_component(StatsDialog)]
pub fn stats_dialog(props: &StatsDialogProps) -> Html {
    let query = use_state(String::new);
    let date_from = use_state(String::new);
    let date_to = use_state(String::new);
    let sort = use_state(|| ResultSort::Datetime);
    let ascending = use_state(|| false);
    let page = use_state(|| 0_usize);

    let case_stats = if props.case_id.is_empty() {
        props.results.iter().collect::<Vec<_>>()
    } else {
        props
            .results
            .iter()
            .filter(|result| result.case == props.case_id)
            .collect::<Vec<_>>()
    };
    let table_results = filtered_and_sorted_results(
        case_stats.iter().copied(),
        &query,
        &date_from,
        &date_to,
        *sort,
        *ascending,
    );
    let page_count = table_results.len().div_ceil(RESULTS_PER_PAGE).max(1);
    let current_page = (*page).min(page_count - 1);
    let page_start = current_page * RESULTS_PER_PAGE;
    let page_results = table_results.iter().skip(page_start).take(RESULTS_PER_PAGE);
    let title = if props.case_id.is_empty() {
        "All cases".to_owned()
    } else {
        props
            .cases_by_id
            .get(&props.case_id)
            .map(|case| case.name.clone())
            .unwrap_or_else(|| props.case_id.clone())
    };
    let summary = compute_case_stats(&case_stats);
    let hint_opened_count = case_stats
        .iter()
        .filter(|result| result.hint_opened || result.hint_opened_after)
        .count();
    let invalidated_count = case_stats
        .iter()
        .filter(|result| result.invalidated)
        .count();
    let histogram_bin_count = summary.histogram_counts.len();
    let histogram_bin_width = 240.0 / histogram_bin_count.max(1) as f64;
    let histogram_range = summary.max - summary.min;
    let histogram_scale = summary.max_histogram_count as f64;

    let set_query = {
        let query = query.clone();
        let page = page.clone();
        Callback::from(move |event: InputEvent| {
            query.set(event.target_unchecked_into::<HtmlInputElement>().value());
            page.set(0);
        })
    };
    let set_date_from = {
        let date_from = date_from.clone();
        let page = page.clone();
        Callback::from(move |event: InputEvent| {
            date_from.set(event.target_unchecked_into::<HtmlInputElement>().value());
            page.set(0);
        })
    };
    let set_date_to = {
        let date_to = date_to.clone();
        let page = page.clone();
        Callback::from(move |event: InputEvent| {
            date_to.set(event.target_unchecked_into::<HtmlInputElement>().value());
            page.set(0);
        })
    };
    let sort_by_datetime = {
        let sort = sort.clone();
        let ascending = ascending.clone();
        let page = page.clone();
        Callback::from(move |_| {
            if *sort == ResultSort::Datetime {
                ascending.set(!*ascending);
            } else {
                sort.set(ResultSort::Datetime);
                ascending.set(false);
            }
            page.set(0);
        })
    };
    let sort_by_time = {
        let sort = sort.clone();
        let ascending = ascending.clone();
        let page = page.clone();
        Callback::from(move |_| {
            if *sort == ResultSort::Time {
                ascending.set(!*ascending);
            } else {
                sort.set(ResultSort::Time);
                ascending.set(true);
            }
            page.set(0);
        })
    };
    let previous_page = {
        let page = page.clone();
        Callback::from(move |_| page.set(current_page.saturating_sub(1)))
    };
    let next_page = {
        let page = page.clone();
        Callback::from(move |_| page.set((current_page + 1).min(page_count - 1)))
    };
    let open_hint = {
        let callback = props.on_open_hint.clone();
        Callback::from(move |_| callback.emit(()))
    };

    html! {
        <ModalDialog id="caseTimeDetails" class="colFlex" on_close={props.on_close.clone()}>
            <div class="statsDialogContent borderedContainer pad">
                <div class="statsDialogHeader">
                    <div class="statsDialogTitle">
                        if props.case_id.is_empty() {
                            <h2 id="caseTimeDetailsCaseHeader">{title}</h2>
                        } else {
                            <h2 id="caseTimeDetailsCaseHeader">
                                <button type="button" class="statsCaseLink" onclick={open_hint}>
                                    {title}
                                </button>
                            </h2>
                        }
                    </div>
                    <div class="statsSummary">
                        <span class="statsSummaryPill" title="Number of results">
                            <MaterialIcon name="format_list_numbered" />
                            <b>{summary.count}</b>
                        </span>
                        <span class="statsSummaryPill" title="Results with a hint opened before, during, or after the solve">
                            <MaterialIcon name="format_list_numbered" />
                            <span class="statsSummarySymbol" aria-hidden="true">{"?"}</span>
                            <b>{hint_opened_count}</b>
                        </span>
                        <span class="statsSummaryPill" title="Invalidated results">
                            <MaterialIcon name="format_list_numbered" />
                            <MaterialIcon name="block" />
                            <b>{invalidated_count}</b>
                        </span>
                        <span class="statsSummaryPill" title="Mean result">
                            <MaterialIcon name="functions" />
                            <b>{format!("{:.2}s", summary.mean)}</b>
                        </span>
                        <span class="statsSummaryPill" title="Standard deviation">
                            <MaterialIcon name="scatter_plot" />
                            <b>{format!("{:.2}s", summary.standard_deviation)}</b>
                        </span>
                        <span class="statsSummaryPill" title="Result range">
                            <MaterialIcon name="unfold_more" />
                            <b>{format!("{:.2}-{:.2}s", summary.min, summary.max)}</b>
                        </span>
                    </div>
                </div>
                <details class="statsDetails" name="stats-view" open=true>
                    <summary>{"Statistics"}</summary>
                    <div class="statsVisualizations">
                    <svg id="timeHistogram" viewBox="0 0 280 130">
                        { for (0..6).map(|index| {
                            let y = 10.0 + index as f64 * 20.0;
                            html! {
                                <line x1="30" y1={y.to_string()} x2="270" y2={y.to_string()} stroke="var(--text)" stroke-opacity="0.18" stroke-width="1" />
                            }
                        }) }
                        { for (1..=5).map(|index| {
                            let x = 30.0 + index as f64 * 48.0;
                            html! {
                                <line x1={x.to_string()} y1="10" x2={x.to_string()} y2="110" stroke="var(--text)" stroke-opacity="0.12" stroke-width="1" />
                            }
                        }) }
                        { for (0..=5).map(|index| {
                            let y = 110.0 - index as f64 * 20.0;
                            let value = histogram_scale * index as f64 / 5.0;
                            html! {
                                <>
                                    <line x1="26" y1={y.to_string()} x2="30" y2={y.to_string()} stroke="var(--text)" stroke-width="1" />
                                    <text x="24" y={(y + 3.0).to_string()} fill="var(--text)" font-size="7" text-anchor="end">{format!("{value:.0}")}</text>
                                </>
                            }
                        }) }
                        { for summary.histogram_counts.iter().enumerate().map(|(index, count)| {
                            let x = 30.0 + index as f64 * histogram_bin_width + 2.0;
                            let height = *count as f64 * 100.0 / histogram_scale;
                            html! {
                                <>
                                    <rect x={x.to_string()} y={(110.0 - height).to_string()} width={(histogram_bin_width - 4.0).to_string()} height={height.to_string()} fill="var(--primaryBG)" title={count.to_string()} />
                                    <line x1={(x + (histogram_bin_width - 4.0) / 2.0).to_string()} y1="110" x2={(x + (histogram_bin_width - 4.0) / 2.0).to_string()} y2="114" stroke="var(--text)" stroke-width="1" />
                                </>
                            }
                        }) }
                        { for (0..=2).map(|index| {
                            let bin = if index == 2 { histogram_bin_count.saturating_sub(1) } else if index == 1 { histogram_bin_count / 2 } else { 0 };
                            let x = 30.0 + (bin as f64 + 0.5) * histogram_bin_width;
                            let value = if histogram_bin_count > 0 {
                                summary.min + histogram_range * bin as f64 / histogram_bin_count as f64
                            } else {
                                summary.min
                            };
                            html! {
                                <text x={x.to_string()} y="127" fill="var(--text)" font-size="7" text-anchor="middle">{format!("{value:.1}s")}</text>
                            }
                        }) }
                    </svg>
                    <svg id="timePlot" viewBox="0 0 280 130">
                        { for (0..6).map(|index| {
                            let y = 20.0 + index as f64 * 20.0;
                            html! {
                                <line x1="30" y1={y.to_string()} x2="270" y2={y.to_string()} stroke="var(--text)" stroke-opacity="0.18" stroke-width="1" />
                            }
                        }) }
                        { for (0..6).map(|index| {
                            let x = 30.0 + index as f64 * 48.0;
                            html! {
                                <line x1={x.to_string()} y1="20" x2={x.to_string()} y2="120" stroke="var(--text)" stroke-opacity="0.12" stroke-width="1" />
                            }
                        }) }
                        { for (0..=5).map(|index| {
                            let y = 120.0 - index as f64 * 20.0;
                            let value = summary.max * index as f64 / 5.0;
                            html! {
                                <>
                                    <line x1="26" y1={y.to_string()} x2="30" y2={y.to_string()} stroke="var(--text)" stroke-width="1" />
                                    <text x="24" y={(y + 3.0).to_string()} fill="var(--text)" font-size="7" text-anchor="end">{format!("{value:.1}")}</text>
                                </>
                            }
                        }) }
                        { for (0..=5).map(|index| {
                            let x = 30.0 + index as f64 * 48.0;
                            html! {
                                <>
                                    <line x1={x.to_string()} y1="120" x2={x.to_string()} y2="124" stroke="var(--text)" stroke-width="1" />
                                    <text x={x.to_string()} y="129" fill="var(--text)" font-size="7" text-anchor="middle">{index}</text>
                                </>
                            }
                        }) }
                        <polyline points={summary.trend_points} fill="none" stroke="var(--secondary)" stroke-width="2" />
                        <polyline points={summary.plot_points} fill="none" stroke="var(--primary)" stroke-width="3" />
                    </svg>
                    </div>
                </details>
                <details class="statsDetails statsTimesDetails" name="stats-view">
                    <summary>{"Times"}</summary>
                    <section id="caseTimeDetailsTimes" class="statsTimes" aria-label="Recorded times">
                    <div class="statsTableFilters">
                        <label class="statsSearch">
                            <span>{"Search"}</span>
                            <input
                                type="search"
                                value={(*query).clone()}
                                placeholder="Datetime or result"
                                oninput={set_query}
                            />
                        </label>
                        <label>
                            <span>{"From"}</span>
                            <input type="date" value={(*date_from).clone()} oninput={set_date_from} />
                        </label>
                        <label>
                            <span>{"To"}</span>
                            <input type="date" value={(*date_to).clone()} oninput={set_date_to} />
                        </label>
                    </div>
                    <div class="statsTableScroller">
                        <table class="statsTable">
                            <thead>
                                <tr>
                                    <th>
                                        <button type="button" onclick={sort_by_datetime}>
                                            {"Datetime"}
                                            if let Some(icon) = sort_indicator(*sort == ResultSort::Datetime, *ascending) {
                                                <MaterialIcon name={icon} />
                                            }
                                        </button>
                                    </th>
                                    <th>
                                        <button type="button" onclick={sort_by_time}>
                                            {"Result (s)"}
                                            if let Some(icon) = sort_indicator(*sort == ResultSort::Time, *ascending) {
                                                <MaterialIcon name={icon} />
                                            }
                                        </button>
                                    </th>
                                    <th class="statsFlagHeading" title="Hint opened before or during the solve">{"Hint opened"}</th>
                                    <th class="statsFlagHeading" title="Result marked invalid">{"Invalidated"}</th>
                                    <th class="statsFlagHeading" title="Hint opened directly after the solve">{"Hint after"}</th>
                                    <th class="statsDeleteHeading"><span class="srOnly">{"Delete"}</span></th>
                                </tr>
                            </thead>
                            <tbody>
                                { for page_results.map(|result| {
                                    let result_id = result.id.clone();
                                    let result_time = format_result_seconds(result.ms);
                                    let on_delete_result = props.on_delete_result.clone();
                                    let delete_result = Callback::from(move |_| {
                                        let message = format!("Delete this time ({result_time})?");
                                        if web_sys::window()
                                            .is_some_and(|window| window.confirm_with_message(&message).unwrap_or(false))
                                        {
                                            on_delete_result.emit(result_id.clone());
                                        }
                                    });
                                    let datetime = locale_datetime(&result.datetime, false);
                                    let date = locale_datetime(&result.datetime, true);
                                    html! {
                                        <tr>
                                            <td>
                                                <span class="statsDatetimeFull">{datetime}</span>
                                                <span class="statsDatetimeShort">{date}</span>
                                            </td>
                                            <td class="statsResultTime">{format_result_seconds(result.ms)}</td>
                                            <td class="statsFlagCell">{if result.hint_opened { "Yes" } else { "No" }}</td>
                                            <td class="statsFlagCell">{if result.invalidated { "Yes" } else { "No" }}</td>
                                            <td class="statsFlagCell">{if result.hint_opened_after { "Yes" } else { "No" }}</td>
                                            <td class="statsDeleteCell">
                                                <button
                                                    type="button"
                                                    class="inlineButton statsDeleteButton"
                                                    title="Delete this result"
                                                    aria-label={format!("Delete result from {}", result.datetime)}
                                                    onclick={delete_result}
                                                >
                                                    <MaterialIcon name="delete" />
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                }) }
                            </tbody>
                        </table>
                        if table_results.is_empty() {
                            <p class="statsEmpty">{"No results match these filters."}</p>
                        }
                    </div>
                    <nav class="statsPagination" aria-label="Results pages">
                        <button
                            type="button"
                            class="abutton iconButton"
                            disabled={current_page == 0}
                            onclick={previous_page}
                            title="Previous page"
                            aria-label="Previous page"
                        >
                            <MaterialIcon name="arrow_back" />
                        </button>
                        <span>
                            {if table_results.is_empty() {
                                "0 of 0".to_owned()
                            } else {
                                format!(
                                    "{}-{} of {}",
                                    page_start + 1,
                                    (page_start + RESULTS_PER_PAGE).min(table_results.len()),
                                    table_results.len()
                                )
                            }}
                        </span>
                        <button
                            type="button"
                            class="abutton iconButton"
                            disabled={current_page + 1 >= page_count}
                            onclick={next_page}
                            title="Next page"
                            aria-label="Next page"
                        >
                            <MaterialIcon name="arrow_forward" />
                        </button>
                    </nav>
                    </section>
                </details>
            </div>
        </ModalDialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(id: &str, datetime: &str, ms: i64) -> StoredResult {
        StoredResult {
            id: id.to_owned(),
            datetime: datetime.to_owned(),
            ms,
            case: "case".to_owned(),
            time: format_result_seconds(ms),
            ..Default::default()
        }
    }

    #[test]
    fn result_table_filters_dates_and_searches_both_columns() {
        let results = vec![
            result("a", "2026-01-01T10:00:00Z", 1_250),
            result("b", "2026-01-02T10:00:00Z", 9_500),
            result("c", "2026-01-03T10:00:00Z", 2_500),
        ];

        let date_filtered = filtered_and_sorted_results(
            &results,
            "",
            "2026-01-02",
            "2026-01-03",
            ResultSort::Datetime,
            true,
        );
        assert_eq!(
            date_filtered
                .iter()
                .map(|result| result.id.as_str())
                .collect::<Vec<_>>(),
            vec!["b", "c"]
        );

        let searched =
            filtered_and_sorted_results(&results, "9.50", "", "", ResultSort::Datetime, true);
        assert_eq!(searched, vec![&results[1]]);
    }

    #[test]
    fn result_table_sorts_datetime_and_seconds_in_both_directions() {
        let results = vec![
            result("b", "2026-01-02T10:00:00Z", 9_500),
            result("a", "2026-01-01T10:00:00Z", 1_250),
            result("c", "2026-01-03T10:00:00Z", 2_500),
        ];

        assert_eq!(
            filtered_and_sorted_results(&results, "", "", "", ResultSort::Datetime, false)
                .iter()
                .map(|result| result.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c", "b", "a"]
        );
        assert_eq!(
            filtered_and_sorted_results(&results, "", "", "", ResultSort::Time, true)
                .iter()
                .map(|result| result.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "c", "b"]
        );
    }
}
