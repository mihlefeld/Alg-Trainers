use crate::logic::results::{compute_case_stats, exponential_moving_average};
use crate::models::{StoredResult, TrainerBundle};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StatColumn {
    Algset,
    Group,
    Name,
    Average,
    Ema,
    Std,
    Min,
    Max,
    Invalidated,
    HintOpened,
    Count,
    Datetime,
}

impl StatColumn {
    pub const ALL: [StatColumn; 12] = [
        StatColumn::Algset,
        StatColumn::Group,
        StatColumn::Name,
        StatColumn::Average,
        StatColumn::Ema,
        StatColumn::Std,
        StatColumn::Min,
        StatColumn::Max,
        StatColumn::Invalidated,
        StatColumn::HintOpened,
        StatColumn::Count,
        StatColumn::Datetime,
    ];

    pub fn defaults() -> BTreeSet<StatColumn> {
        BTreeSet::from([
            StatColumn::Algset,
            StatColumn::Group,
            StatColumn::Name,
            StatColumn::Average,
            StatColumn::Ema,
            StatColumn::Invalidated,
            StatColumn::HintOpened,
            StatColumn::Count,
        ])
    }

    pub fn label(self) -> &'static str {
        match self {
            StatColumn::Algset => "Algset",
            StatColumn::Group => "Group",
            StatColumn::Name => "Name",
            StatColumn::Average => "Average",
            StatColumn::Ema => "EMA",
            StatColumn::Std => "Std",
            StatColumn::Min => "Best",
            StatColumn::Max => "Worst",
            StatColumn::Invalidated => "Invalidated %",
            StatColumn::HintOpened => "Hint opened %",
            StatColumn::Count => "Count",
            StatColumn::Datetime => "Last solve",
        }
    }

    pub fn is_numeric(self) -> bool {
        !matches!(
            self,
            StatColumn::Algset | StatColumn::Group | StatColumn::Name | StatColumn::Datetime
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CaseStatsRow {
    pub case_id: String,
    pub order: usize,
    pub algset: String,
    pub group: String,
    pub name: String,
    pub count: usize,
    pub average: Option<f64>,
    pub ema: Option<f64>,
    pub std: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub invalidated_percent: Option<f64>,
    pub hint_percent: Option<f64>,
    pub last_datetime: String,
}

impl CaseStatsRow {
    pub fn number(&self, column: StatColumn) -> Option<f64> {
        match column {
            StatColumn::Average => self.average,
            StatColumn::Ema => self.ema,
            StatColumn::Std => self.std,
            StatColumn::Min => self.min,
            StatColumn::Max => self.max,
            StatColumn::Invalidated => self.invalidated_percent,
            StatColumn::HintOpened => self.hint_percent,
            StatColumn::Count => Some(self.count as f64),
            _ => None,
        }
    }
}

/// One row per case, labelled with the first algset and group that contain it.
pub fn build_rows(bundle: &TrainerBundle, results: &[StoredResult]) -> Vec<CaseStatsRow> {
    let mut by_case: BTreeMap<&str, Vec<&StoredResult>> = BTreeMap::new();
    for result in results.iter().filter(|result| !result.deleted) {
        by_case
            .entry(result.case.as_str())
            .or_default()
            .push(result);
    }
    let cases = bundle
        .cases
        .iter()
        .map(|case| (case.case_id.as_str(), case))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let mut push = |algset: &str, group: &str, case_id: &str, rows: &mut Vec<CaseStatsRow>| {
        let Some(case) = cases.get(case_id) else {
            return;
        };
        if !seen.insert(case_id.to_owned()) {
            return;
        }
        let mut solves = by_case.get(case_id).cloned().unwrap_or_default();
        solves.sort_by(|left, right| {
            left.datetime
                .cmp(&right.datetime)
                .then_with(|| left.id.cmp(&right.id))
        });
        rows.push(row_for(rows.len(), algset, group, case, &solves));
    };
    for algset in &bundle.algsets {
        for group in bundle
            .groups
            .iter()
            .filter(|group| algset.groups.contains(&group.name))
        {
            for case_id in &group.cases {
                push(&algset.name, &group.name, case_id, &mut rows);
            }
        }
    }
    for case in &bundle.cases {
        push("", "", &case.case_id, &mut rows);
    }
    rows
}

fn row_for(
    order: usize,
    algset: &str,
    group: &str,
    case: &crate::models::TrainerCase,
    solves: &[&StoredResult],
) -> CaseStatsRow {
    let count = solves.len();
    let percent = |predicate: fn(&StoredResult) -> bool| {
        (count > 0).then(|| {
            solves.iter().filter(|result| predicate(result)).count() as f64 * 100.0 / count as f64
        })
    };
    let mut row = CaseStatsRow {
        case_id: case.case_id.clone(),
        order,
        algset: algset.to_owned(),
        group: group.to_owned(),
        name: case.name.clone(),
        count,
        average: None,
        ema: None,
        std: None,
        min: None,
        max: None,
        invalidated_percent: percent(|result| result.invalidated),
        hint_percent: percent(|result| result.hint_opened || result.hint_opened_after),
        last_datetime: solves
            .last()
            .map(|result| result.datetime.clone())
            .unwrap_or_default(),
    };
    if count > 0 {
        let summary = compute_case_stats(solves);
        let times = solves
            .iter()
            .map(|result| result.ms as f64 / 1000.0)
            .collect::<Vec<_>>();
        row.average = Some(summary.mean);
        row.std = Some(summary.standard_deviation);
        row.min = Some(summary.min);
        row.max = Some(summary.max);
        row.ema = exponential_moving_average(&times, 0.2).last().copied();
    }
    row
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowFilter {
    pub only_with_solves: bool,
    pub query: String,
    pub ranges: BTreeMap<StatColumn, (Option<f64>, Option<f64>)>,
}

pub fn row_matches(row: &CaseStatsRow, filter: &RowFilter, columns: &BTreeSet<StatColumn>) -> bool {
    if filter.only_with_solves && row.count == 0 {
        return false;
    }
    let query = filter.query.trim().to_lowercase();
    if !query.is_empty()
        && ![&row.algset, &row.group, &row.name]
            .iter()
            .any(|text| text.to_lowercase().contains(&query))
    {
        return false;
    }
    filter.ranges.iter().all(|(column, (min, max))| {
        if !columns.contains(column) || (min.is_none() && max.is_none()) {
            return true;
        }
        match row.number(*column) {
            Some(value) => min.is_none_or(|min| value >= min) && max.is_none_or(|max| value <= max),
            None => false,
        }
    })
}

pub fn compare_rows(left: &CaseStatsRow, right: &CaseStatsRow, column: StatColumn) -> Ordering {
    let order = match column {
        StatColumn::Algset => left.algset.cmp(&right.algset),
        StatColumn::Group => left.group.cmp(&right.group),
        StatColumn::Name => left.name.cmp(&right.name),
        StatColumn::Datetime => left.last_datetime.cmp(&right.last_datetime),
        _ => left
            .number(column)
            .partial_cmp(&right.number(column))
            .unwrap_or(Ordering::Equal),
    };
    order.then_with(|| left.order.cmp(&right.order))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(order: usize, count: usize, std: Option<f64>) -> CaseStatsRow {
        CaseStatsRow {
            case_id: order.to_string(),
            order,
            algset: "A".into(),
            group: "G".into(),
            name: format!("Case {order}"),
            count,
            average: None,
            ema: None,
            std,
            min: None,
            max: None,
            invalidated_percent: None,
            hint_percent: None,
            last_datetime: String::new(),
        }
    }

    #[test]
    fn filters_unsolved_cases_and_visible_column_ranges() {
        let columns = BTreeSet::from([StatColumn::Std]);
        let mut filter = RowFilter {
            only_with_solves: true,
            ..Default::default()
        };
        filter.ranges.insert(StatColumn::Std, (Some(6.0), None));

        assert!(!row_matches(&row(0, 0, None), &filter, &columns));
        assert!(!row_matches(&row(1, 3, Some(2.0)), &filter, &columns));
        assert!(row_matches(&row(2, 3, Some(7.0)), &filter, &columns));
        assert!(row_matches(
            &row(3, 3, Some(2.0)),
            &filter,
            &BTreeSet::new()
        ));
    }

    #[test]
    fn missing_values_sort_before_present_values_then_by_catalog_order() {
        let mut rows = [row(0, 1, Some(3.0)), row(1, 0, None), row(2, 1, Some(3.0))];
        rows.sort_by(|a, b| compare_rows(a, b, StatColumn::Std));
        assert_eq!(rows.iter().map(|r| r.order).collect::<Vec<_>>(), [1, 0, 2]);
    }
}
