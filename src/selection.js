
var selCases = [1, 2];
var selectionPresets = {
    "Default": {
        "selCases": [],
        "selectedAlgSets": {}
    }
}

function getAlgsetIds(algset) {
    if (algsets[algset]) {
        var algsetIds = []
        for (const group of algsets[algset]) {
            algsetIds = algsetIds.concat(algsGroups[group]);
        }
        return algsetIds;
    }
    return [];
}

function getAllValidGroups(enabledAlgsets = selectedAlgSets) {
    var valid = [];
    for (const [algset, groups] of Object.entries(algsets)) {
        if (enabledAlgsets[algset]) {
            valid = valid.concat(groups);
        }
    }
    return valid;
}

function getAllValid(enabledAlgsets = selectedAlgSets) {
    var valid = [];
    var validGroups = getAllValidGroups(enabledAlgsets);
    for (const group of validGroups) {
        valid = valid.concat(algsGroups[group]);
    }
    return valid;
}

function countAlgsetSelected(algset) {
    var algsetIds = getAlgsetIds(algset);
    var selectedCount = 0;
    for (const idx of algsetIds) {
        selectedCount += selCases.includes(idx);
    }
    return selectedCount;
}

function isAlgsetAllSelected(algset) {
    var algsetIds = getAlgsetIds(algset);
    var selectedCount = 0;
    for (const idx of algsetIds) {
        selectedCount += selCases.includes(idx);
    }
    var allSelected = selectedCount == algsetIds.length;
    return allSelected;
}


function updateTitle() {
    var algs = getAllValid().length;
    var allSelector = document.getElementById('allSelector');
    if (selCases.length == algs) {
        allSelector.className = 'borderedContainer itemSel pad';
    } else {
        allSelector.className = 'borderedContainer itemUnsel pad';
    }
    for (const [algset, isShown] of Object.entries(selectedAlgSets)) {
        if (isShown && Object.keys(selectedAlgSets).length > 1) {
            document.getElementById(`${algset}Selector`).className = `borderedContainer ${isAlgsetAllSelected(algset) ? "itemSel" : "itemUnsel"} pad`
            document.getElementById(`${algset}csi`).innerText = countAlgsetSelected(algset);
        }
    }
    document.getElementById("csi").innerHTML = selCases.length;
}

function setSelectionStatus(i, index, active) {
    if (!active && index < 0) {
        return;
    } 
    if (active && index >= 0) {
        return;
    }
    if (!active) {
        selCases.splice(index, 1);
    } else {
        selCases.push(i);
    }
    var element = document.getElementById("itemTd" + i);
    element.className = (active ? "itemSel" : "itemUnsel") + " borderedContainer";
    var groupElement = element.parentElement.previousElementSibling;
    var groupWasSelected = groupElement.classList[1] == 'itemSel';
    if (groupWasSelected && !active) {
        groupElement.className = 'borderedContainer itemUnsel pad groupNameDiv';
    }
    if (!groupWasSelected && active) {
        var groupElements = element.parentElement.childNodes;
        var selectedCount = 0;
        for (var i = 0; i < groupElements.length; i++) {
            selectedCount += groupElements[i].classList[0] == 'itemSel';
        }
        if (selectedCount == groupElements.length) {
            groupElement.className = 'borderedContainer itemSel pad groupNameDiv';
        }
    }
    return active;
}

function getBldInverseCase(caseId) {
    var algset = algsInfo[caseId]['algset'];
    var alg_name = algsInfo[caseId]['name'];
    var inverse_group = `${algset} ${alg_name[1]}`;
    var group_candidates = algsGroups[inverse_group];
    for (inverseCaseId of group_candidates) {
        if (algsInfo[inverseCaseId]['name'][1] == alg_name[0]) {
            var selCaseIndex = selCases.indexOf(inverseCaseId);
            return [inverseCaseId, selCaseIndex];
        }
    }
    return [null, null];
}

function matchInverseSelectionIfNecessary(caseId, matchGoal) {
    if (trainerTitle.includes("BLD")) {
        var inverse = getBldInverseCase(caseId);
        setSelectionStatus(inverse[0], inverse[1], matchGoal);
    }
}

function itemClicked(i) {
    if (window.scramblesMap[i] == null) {
        console.error("is null");
        return;
    }
    var index = selCases.indexOf(i);
    var wasSelected = (index >= 0); // if it was selected the index will be >= 0
    setSelectionStatus(i, index, !wasSelected); // if it was seleted, we want to deselect, otherwise select
    matchInverseSelectionIfNecessary(i, !wasSelected);

    saveSelection();
    updateTitle();
    return !wasSelected;
}

async function selectAllNone() {
    const validCases = getAllValid();
    const nextCases = selCases.length === validCases.length ? [] : validCases;
    if (wouldLoseActiveSelection(nextCases, selectedAlgSets) &&
        !await askConfirmation('Select all cases? Your current case selection is not saved as a preset.', 'Select all cases')) {
        return;
    }
    selCases = nextCases;
    renderSelection();
    saveSelection();
    resize();
}

/// \returns true if at least one case selected in group groupName
function areAllSelected(groupName) {
    var indeces = algsGroups[groupName];
    for (var i in indeces) {
        if (selCases.indexOf(indeces[i]) == -1)
            return false;
    }
    return true;
}

// select or deselect all cases in the group
function selectCaseGroup(name) {
    var allSelected = areAllSelected(name);
    var indeces = algsGroups[name];
    var firstChild = document.getElementById(`itemTd${indeces[0]}`);
    var groupNameDiv = firstChild.parentElement.previousSibling;
    for (var i = 0; i < indeces.length; i++) {
        var j = selCases.indexOf(indeces[i]);
        setSelectionStatus(indeces[i], j, !allSelected);
        matchInverseSelectionIfNecessary(indeces[i], !allSelected);
    }
    if (allSelected) {
        groupNameDiv.className = 'borderedContainer itemUnsel pad groupNameDiv';
    } else {
        groupNameDiv.className = 'borderedContainer itemSel pad groupNameDiv'
    }
    saveSelection();
    updateTitle();
}

var touchholdtimer;
var touchduration = 1000; //length of time we want the user to touch before we do something

function touchstart(e, func) {
    // e.preventDefault();
    if (!touchholdtimer) {
        touchholdtimer = setTimeout(func, touchduration);
    }
}

function touchend(i) {
    //stops short touches from firing the event
    if (touchholdtimer) {
        clearTimeout(touchholdtimer);
        // itemClicked(i);
        touchholdtimer = null;
    }
}

function makeDivNormal(groupname) {
    const namedTrainers = [
        "3×3 PLL Trainer",
        "OH PLL Trainer",
        "FTO TCP Trainer",
        "FTO L3T Trainer",
        "FTO LL Trainer",
        "FTO L6X Trainer",
        "FTO LL Trainer",
        "FTO FTLT Trainer",
        "Square-1 CPEP Trainer",
        "Square-1 OBL Trainer",
        "Square-1 PBL Trainer",
    ];
    const includeNames = namedTrainers.includes(trainerTitle);
    var s = "";
    var indeces = algsGroups[groupname];
    var displayGroupname = translateAlgGroup(groupname) 

    s += ` onclick='selectCaseGroup("${groupname}")'><b>${displayGroupname}</b></div><div class='rowFlex' style='flex-wrap: wrap'>`
    var allSelected = true;
    for (var j = 0; j < indeces.length; j++) {
        var i = indeces[j]; // case number
        var sel = (selCases.indexOf(i) != -1);
        var dblclick =` oncontextmenu='showHint(this, ${i}); return false;' `;
        if (!isMobile()) {
            dblclick += ` ondblclick='showHint(this, ${i})'`;
        }
        allSelected &= sel;

        var alg_name = getAlgName(i);
        if (trainerTitle == "Square-1 PBL Trainer" || trainerTitle.includes("BLD") ) {
            var content = `<span class='caseSpan'>${alg_name}</span>`;
        } 
        else if (includeNames) {
            var caseSpan = `<span class='caseSpan'>${alg_name}</span>`
            if (trainerTitle.includes('OBL')) {
                var nameParts = alg_name.split("|");
                caseSpan =  `<span class='caseSpan'>${nameParts[0]}</span><span class='caseSpan'>${nameParts[1]}</span>`
            }
            var content = `${caseSpan}<img oncontextmenu='return false;' class='caseImage' id='sel${i}' data-cube-case='${i}' src='${getCubeDiagramUrl(i)}'>`;
        } 
        else {
            var content = `<img oncontextmenu='return false;' class='caseImage' id='sel${i}' data-cube-case='${i}' src='${getCubeDiagramUrl(i)}'>`;
        }
        s += `<div id='itemTd${i}' ${dblclick} onclick='itemClicked(${i})' class='${(sel ? "itemSel" : "itemUnsel")} borderedContainer' title='${alg_name}' name='${alg_name}'>${content}</div>`
    }
    s = "<div class='colFlex' style='width: fit-content'> <div class='borderedContainer " + (allSelected ? "itemSel" : "itemUnsel") + " pad groupNameDiv'" + s;
    s += "</div></div>";
    return s;
}

function ensureSelectionMatchesShown() {
    var algs = getAllValid();
    var newSelected = selCases.filter((value) => { return algs.includes(value); })
    selCases = newSelected;
}



function selectAlgset(algset) {
    var algsetIds = getAlgsetIds(algset);

    var selectedCount = 0;
    for (const idx of algsetIds) {
        selectedCount += selCases.includes(idx);
    }
    var allSelected = selectedCount == algsetIds.length;
    for (const i of algsetIds) {
        var j = selCases.indexOf(i);
        if (allSelected && j != -1) { // need to delete
            selCases.splice(j, 1);
        }
        if (!allSelected && j == -1) { // need to add
            selCases.push(i);
        }
    }
    selectedAlgSets[algset] = selectedCount != 0 | !selectedAlgSets[algset];
    renderSelection();
    saveSelection();
    resize();
}

function makeAlgsetTitle(algset, enabled) {
    // var width = Math.max((95 / Object.keys(algsets).length), 20) + "%";
    return `<div id='${algset}Selector' class='borderedContainer\
     ${(enabled ? "itemSel" : "itemUnsel")} pad' 
     style='width: 7em; opacity: ${enabled ? 1.0 : 0.5}' 
     onclick='selectAlgset("${algset}")'><b>${algset} 
     (<span id='${algset}csi'>${enabled ? "0" : "-"}</span>/${getAlgsetIds(algset).length})</b></div>`;
}

function addPreset(name_) {
    var name = name_;
    if (name_ === null) {
        name = document.getElementById('newPresetInput').value;
    }
    if (name === '') {
        showToast('Your preset must have a name.');
        return;
    }
    if (selectionPresets[name] != null) {
        addPreset(name + '1');
        return;
    }
    selectionPresets[name] = {
        'selCases': [],
        'selectedAlgSets': {}
    };
    Object.assign(selectionPresets[name]['selCases'], selCases);
    Object.assign(selectionPresets[name]['selectedAlgSets'], selectedAlgSets);
    localStorage.setItem(selectionArrayKey + 'Presets', JSON.stringify(selectionPresets));
    renderPresets();
}

async function updatePreset(name) {
    if (await askConfirmation(`Replace the preset “${name}” with the current selection?`, 'Replace preset')) {
        selectionPresets[name] = {
            'selCases': [],
            'selectedAlgSets': {}
        };
        Object.assign(selectionPresets[name]['selCases'], selCases);
        Object.assign(selectionPresets[name]['selectedAlgSets'], selectedAlgSets);
        localStorage.setItem(selectionArrayKey + 'Presets', JSON.stringify(selectionPresets));
    }
}

async function deletePreset(name) {
    if (await askConfirmation(`Delete the preset “${name}”?`, 'Delete preset')) {
        delete selectionPresets[name];
        localStorage.setItem(selectionArrayKey + 'Presets', JSON.stringify(selectionPresets));
        renderPresets();
    }
}

function includeBlindInverses(cases) {
    if (!trainerTitle.includes("BLD")) {
        return cases;
    }
    const withInverse = new Set();
    for (const caseId of cases) {
        withInverse.add(caseId);
        withInverse.add(getBldInverseCase(caseId)[0]);
    }
    return [...withInverse];
}

function ensureAlgsetsAreSelected() {
    for (const i of selCases) {
        selectAlgsets[algsInfo[i].algset] = true;
    }
}

function presetsPost(name, cases = includeBlindInverses(selCases)) {
    selCases = cases;
    Object.assign(selectedAlgSets, selectionPresets[name]['selectedAlgSets']);
    renderSelection();
    saveSelection();
}

function getPresetSelection(preset, baseAlgsets) {
    const enabledAlgsets = { ...baseAlgsets, ...preset.selectedAlgSets };
    const available = new Set(getAllValid(enabledAlgsets));
    const knownCases = preset.selCases.filter((id) => algsInfo[id]);
    const cases = includeBlindInverses(knownCases).filter((id) => available.has(id));
    return { cases, enabledAlgsets };
}

function wouldLoseActiveSelection(nextCases, nextAlgsets) {
    const currentCases = includeBlindInverses(selCases);
    const matchesActiveSelection = (cases, enabledAlgsets) => {
        const ids = new Set(cases);
        return ids.size === currentCases.length && currentCases.every((id) => ids.has(id)) &&
            Object.keys(algsets).every((key) => Boolean(selectedAlgSets[key]) === Boolean(enabledAlgsets[key]));
    };
    if (matchesActiveSelection(nextCases, nextAlgsets) ||
        matchesActiveSelection([], nextAlgsets) ||
        matchesActiveSelection(getAllValid(nextAlgsets), nextAlgsets)) {
        return false;
    }
    return !Object.values(selectionPresets).some((preset) => {
        const { cases, enabledAlgsets } = getPresetSelection(preset, nextAlgsets);
        return matchesActiveSelection(cases, enabledAlgsets);
    });
}

async function usePreset(name) {
    const preset = selectionPresets[name];
    const { cases, enabledAlgsets } = getPresetSelection(preset, selectedAlgSets);
    if (wouldLoseActiveSelection(cases, enabledAlgsets) &&
        !await askConfirmation(`Use preset “${name}”? Your current case selection is not saved as a preset.`, 'Use preset')) {
        return;
    }
    presetsPost(name, cases);
}

function addPresetToSelection(name) {
    selCases.push(...selectionPresets[name]['selCases']);
    selCases = [...new Set(selCases)];
    presetsPost(name);
}

function removePresetFromSelection(name) {
    var selCaseSet = new Set(selCases);
    var presetSet = new Set(selectionPresets[name]['selCases'])
    selCases = [...selCaseSet.difference(presetSet)];
    presetsPost(name);
}


function createPresetActionButton(label, title, handler, name, limit_width) {
    var button = document.createElement('span');
    button.className = 'abutton';
    button.textContent = label;
    button.title = title;
    if (limit_width) {
        button.style.width = '1em';
    }
    button.addEventListener('click', function () {
        handler(name);
    });
    return button;
}

function renderPresets() {
    var previousText = '';
    var presetInput = null;
    try {
        presetInput = document.getElementById('newPresetInput');
        previousText = presetInput.value;
    } catch (e) {}

    var presetsContainer = document.getElementById('presetsSettings');
    if (!presetsContainer) {
        return;
    }

    presetsContainer.replaceChildren();

    for (const [name] of Object.entries(selectionPresets)) {
        var row = document.createElement('div');
        row.className = 'settingsEntry';

        var label = document.createElement('span');
        label.textContent = name;
        row.appendChild(label);

        var buttonGroup = document.createElement('div');
        buttonGroup.className = 'plusMinus';
        buttonGroup.appendChild(createPresetActionButton('+', 'Add preset cases to the selection', addPresetToSelection, name, true));
        buttonGroup.appendChild(createPresetActionButton('-', 'Remove preset cases from the selection', removePresetFromSelection, name, true));
        buttonGroup.appendChild(createPresetActionButton('Del', 'Delete preset', deletePreset, name));
        buttonGroup.appendChild(createPresetActionButton('Set', 'Save current selection to this preset', updatePreset, name));
        buttonGroup.appendChild(createPresetActionButton('Use', 'Replace current selection with this preset', usePreset, name));
        row.appendChild(buttonGroup);

        presetsContainer.appendChild(row);
    }

    var inputRow = document.createElement('div');
    inputRow.className = 'settingsEntry';

    var input = document.createElement('input');
    input.type = 'text';
    input.id = 'newPresetInput';
    input.value = previousText;
    input.style.width = '100%';
    input.placeholder = 'New Preset';
    inputRow.appendChild(input);

    var addButton = document.createElement('span');
    addButton.className = 'abutton';
    addButton.textContent = 'Add';
    addButton.addEventListener('click', function () {
        addPreset(null);
    });
    inputRow.appendChild(addButton);

    presetsContainer.appendChild(inputRow);
}


/// iterates the scramblesMap and highlights HTML elements according to the selection
function renderSelection() {
    var groups = getAllValidGroups();
    var algs = getAllValid().length;
    var s = "";
    s += `<div id='allSelector' class='borderedContainer  ${(selCases.length == algs ? "itemSel" : "itemUnsel")} pad' onclick='selectAllNone()'><b>All Cases (<span id='csi'></span>/${algs})</b></div>`;
    if (Object.keys(selectedAlgSets).length > 1) {
        s += "<div class='rowFlex' style='flex-wrap: wrap;'>"
        for (const [algset, isShown] of Object.entries(selectedAlgSets)) {
            s += makeAlgsetTitle(algset, isShown);
        }
        s += "</div>"
    }

    for (const [algset, isShown] of Object.entries(selectedAlgSets)) {
        if (isShown) {
            if (Object.keys(selectedAlgSets).length > 1) {
                s += `<div class="borderedContainer pad themePanel algsetHeading"><b>${algset}</b></div>`
            }
            for (const key of algsets[algset]) {
                s += makeDivNormal(key)
            }
        }
    }

    document.getElementById("cases_selection").innerHTML = s;
    ensureSelectionMatchesShown();
    updateTitle();
    renderPresets();
}


function saveSelection() {
    localStorage.setItem(selectionArrayKey, JSON.stringify(selCases));
    localStorage.setItem(selectionArrayKey + "AlgSets", JSON.stringify(selectedAlgSets));
}

function loadSelection() {
    var cases = loadLocal(selectionArrayKey);
    if (cases != null)
        selCases = JSON.parse(cases);
    var loadedAlgSets = loadLocal(selectionArrayKey + "AlgSets");
    if (loadedAlgSets != null)  {
        tempAlgset = JSON.parse(loadedAlgSets);
        for (const [algset, isShown] of Object.entries(selectedAlgSets)) {
            if (tempAlgset[algset]) {
                selectedAlgSets[algset] = tempAlgset[algset];
            }
        }
    }
    var preset = localStorage.getItem(selectionArrayKey + 'Presets')
    if (preset != null) {
        selectionPresets = JSON.parse(preset);
    }
}
