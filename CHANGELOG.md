# Changelog

## Unreleased

### Changed

- Trainer stats and algorithm lookup controls are now real links, allowing
  browser-native opening in another tab or window.

### Fixed

- Docker frontend builds now cache Trunk's downloaded `wasm-bindgen` tooling
  across rebuilds.

## [0.15.0] - 2026-12-05

### Added

- The algorithm sheet now matches the selection view styling more closely,
  includes fixed back and settings controls, opens case hints from context
  menu, provides the full text and diagram search panel with saved queries,
  respects the compact case-group layout setting, provides single-active
  algset summaries, and includes primary-bordered algorithm containers that
  copy an algorithm when clicked.

### Fixed

- Loaded the algorithm sheet stylesheet so its layout and control styles apply.

## [0.14.0] - 2026-12-05

### Added

- A "Trainer stats" button next to "Algs lookup" opens a stats page for the
  current trainer with Cases and Graphs tabs (Graphs is a placeholder).
- The Cases tab lists every case in a sortable, filterable table with
  selectable columns (algset, group, name, average, EMA, std, best, worst,
  invalidated %, hint opened %, count, last solve time). Only cases with solves
  are shown by default, numeric columns support min/max filters, and clicking a
  row opens the case stats dialog.
- The stats page reuses the preset manager: using a preset or +/- changes the
  case filter, while Set and Add save the currently filtered cases as a preset.
- The stats page header includes the settings button, and number inputs now
  match the other text inputs with primary-colored spinner arrows.

## [0.13.1] - 2026-12-04

### Fixed

- Browser Back now consistently closes dialogs, leaves timer or algorithm
  lookup views for selection, and leaves selection for the home page without
  accumulating repeated history entries.

## [0.13.0] - 2026-12-04

### Added

- Practice results record whether a hint was opened before or during the solve,
  whether the result was marked invalid, and whether a hint was opened directly
  after the solve.
- The stats dialog shows these result flags in its time table and summarizes
  hint usage and invalidated results.
- The last-scramble controls include a block action for marking the latest
  result invalid.

## [0.12.0] - 2026-12-04

### Added

- Trainer practice results now follow catalog display order and the stats
  dialog provides searchable, date-filtered, sortable, paginated result
  details with individual deletion.
- Case statistics include result count, mean, standard deviation, and range,
  with icon-led summaries and switchable graph and table views.

### Changed

- Stats and hint dialogs can switch directly between each other for the
  current case.
- Result timestamps use the browser locale, display at minute precision, and
  shorten to the local date on small screens.

### Fixed

- Case summary ordering now matches the selection view instead of case ID
  ordering.

## [0.11.1] - 2026-12-04

### Fixed

- Shown case probabilities now match how the next case is actually picked
  when weighted choice is enabled, including the minimum weight given to
  cases with little or no data.
- The "Weighted choice (Mean time)" setting now appears off by default, matching
  how it is applied when no value is saved.

## [0.11.0] - 2026-11-29

### Changed

- Trainer catalog data no longer stores selected algset defaults. Browser
  selections remain user-specific, with every algset active on a first visit.

## [0.10.0] - 2026-11-29

### Added

- Per-trainer controls for showing or hiding case names and case images, with
  catalog-provided defaults and protection against hiding both at once.
- Editing and removal controls for the virtual "Default" selection preset.
  It remains unsaved until changed, and its removal is remembered across
  devices.

### Changed

- Renamed the trainer's "Scramble options" settings section to "Per-trainer
  options". It now groups case visibility with local scramble overrides.

## [0.9.0] - 2026-11-29

### Added

- Save recap progress across trainer visits and signed-in devices, with a
  homepage "Jump back in" banner and chooser for multiple ongoing recaps.
- Individual and bulk discard controls for saved recaps, with confirmation
  before progress is removed.
- A default-enabled "Save recap progress" setting. Recaps become resumable
  after three completed algorithms when more than ten algorithms are selected.

### Changed

- Recap progress is reset when the trainer's selected algorithms change.

## [0.8.0] - 2026-11-29

### Changed

- Authentication no longer requests or stores email addresses. Signed-in users
  are identified by WCA ID, with the internal user ID shown in Account settings.

## [0.7.1] - 2026-11-29

### Changed

- Bundled interface fonts and Material-style icons with the app instead of
  loading them from Google at runtime.
- Standardized form controls and icon button sizing, including consistent
  settings-button placement and homepage editing controls.

### Fixed

- Homepage navigation now uses underlineless buttons, and edit-layout access is
  placed immediately above the version label.

## [0.7.0] - 2026-11-28

### Added

- Named custom interface themes with controls for adding, renaming, editing, selecting, and deleting them.
- Read-only Dark and Light themes in the Styling theme picker.

### Changed

- Existing color-only theme settings migrate to a selectable custom theme named "Custom".

## [0.6.0] - 2026-11-28

### Added

- Homepage settings access and an editing mode for rearranging or hiding puzzle sections and trainers.
- An unread indicator on the homepage edit button when new trainers are available.
- Saved trainer search queries with synced per-trainer defaults, plus a built-in "No filter" option.

### Changed

- Algset bulk actions now operate on visible results while a trainer search is active.
- Trainer case groups can use a compact row-wrapped layout from the Styling settings.

### Fixed

- Clearing a saved search reliably selects "No filter", while modifying filters displays "New filter..." until saved.
