var baseUrl;
var blobUrls = {};
let combined = {};

function renderCubeDiagram(caseId, palette = currentSettings.cubecolors) {
    let svg = combined[caseId];
    if (!svg) {
        return '';
    }
    for (const [key, value] of Object.entries(defaultCubeColors.default)) {
        svg = svg.replaceAll(value, `cc-${key}`);
    }
    for (const [key, value] of Object.entries({ ...defaultCubeColors.default, ...palette })) {
        svg = svg.replaceAll(`cc-${key}`, value);
    }
    return svg;
}

function getCubeDiagramUrl(caseId) {
    if (!combined[caseId]) {
        return '';
    }
    if (!blobUrls[caseId]) {
        const svg = renderCubeDiagram(caseId);
        blobUrls[caseId] = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
    }
    return blobUrls[caseId];
}

function refreshCubeDiagrams() {
    const previousUrls = blobUrls;
    blobUrls = {};
    for (const image of document.querySelectorAll('img[data-cube-case]')) {
        image.src = getCubeDiagramUrl(image.dataset.cubeCase);
    }
    for (const url of Object.values(previousUrls)) {
        URL.revokeObjectURL(url);
    }
}

function previewCubeColors(picker) {
    const preview = document.getElementById('cubeColorPreview');
    const caseId = combined[window.currentCase] ? window.currentCase : Object.keys(combined)[0];
    const palette = picker
        ? { ...currentSettings.cubecolors, [picker.id.slice(3)]: picker.value }
        : currentSettings.cubecolors;
    const svg = renderCubeDiagram(caseId, palette);
    preview.hidden = !svg;
    if (svg) {
        preview.querySelector('img').src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
    }
}

function resize(event) {
    if (window.history.state != 'select') {
        return;
    }
    var vpWidth = document.documentElement.clientWidth;
    var fontSize = parseFloat(getComputedStyle(document.body).fontSize);
    var itemWidth = document.getElementById("itemTd1").getBoundingClientRect().width;
    var gap = 0.2*fontSize;
    var margin = fontSize;
    var numItemsFitInVP = Math.floor((vpWidth - margin - itemWidth) / (itemWidth + gap)) + 1;
    var algsPerRow = Math.min(numItemsFitInVP, maxAlgsPerRow);
    maxWidth = algsPerRow * (itemWidth + gap) - gap + 0.04;
    document.getElementById('selectionLayout').style.width = maxWidth + "px";

    var right = (vpWidth - maxWidth) / 2;
    var marginTop = parseFloat(getComputedStyle(document.getElementById('selectionLayout')).marginTop);
    var modeButtonsWidth = document.getElementById('modeButtons').offsetWidth;

    if (right > modeButtonsWidth * 1.5) {
        document.getElementById('settingsButton').style.transform = "translateX(calc(100% + " + marginTop + "px))";
        document.getElementById("modeButtons").style.transform = "translateX(calc(100% + " + marginTop + "px))";
    } else {
        document.getElementById('settingsButton').style.transform = "unset";
        document.getElementById("modeButtons").style.transform = "unset";
    }
    document.getElementById('modeButtons').style.right = right + 'px';
}

function main() {
    loadSettings();
    applySettings();
    timer = document.getElementById('timer');
    timer.innerHTML = "ready";
    document.getElementById("trainerTitle").innerHTML = trainerTitle + ' | <a href="../index.html">Back</a>';
    document.getElementById("algsheetLink").setAttribute("href", `../algsheet.html?algset=${window.location.pathname.split("/")[2]}`);
    if (trainerTitle == "FTO LBT Trainer") {
        const trainerNotes = document.getElementById("trainerNotes")
        trainerNotes.innerText = "Hint: use F BL' R D' R' D R' B R B' BL F' to hide extra triangles."
        trainerNotes.style.display = "flex";
    }
    if (trainerTitle == "FTO FTLT Trainer" || trainerTitle == "FTO LT Trainer") {
        const trainerNotes = document.getElementById("trainerNotes")
        trainerNotes.innerText = "Hint: use U' r R' U' R BR r2' F' r R' F r R BR' r' U' to hide extra triangles."
        trainerNotes.style.display = "flex";
    }
    var splitUrl = window.location.href.split('?');
    baseUrl = splitUrl[0];
    var startState = splitUrl.length > 1 ? splitUrl[1] : 'select';

    window.addEventListener('popstate', (event) => {
        showMode(history.state);
    })

    const confirmationDialog = document.getElementById('confirmationDialog');
    /// handles keypup and keydown events. Starts timer etc.
    document.getElementById("bodyid").addEventListener("keydown", async function (event) {
        if (confirmationDialog.open) {
            return;
        }
        if (dialogOpen) {
            if ( this !== event.target &&
                ( /textarea|select/i.test( event.target.nodeName ) ||
                event.target.type === "text" || event.target.type === "number") ) {
                return;
            }
          if (event.code == "Escape") {
                closeDialog(dialogOpenId);
            }
            if (event.code == "ArrowLeft") {
                previousCase();
            } else if (event.code == 'ArrowRight') {
                nextCase();
            }
            return;
        }
        // delete hotkey - remove last
        if (event.code == "Delete" && !running && window.history.state != "select") {
            if (!!event.shiftKey)
                confirmClear();
            else
                confirmRemLast();
            return;
        }

        if (event.code == "KeyR" && !running && window.history.state != "select") {
            confirmUnsel(lastCase);
        }

        if (event.code == "KeyB" && !running && window.history.state != "select") {
            var bookmarkButton = document.getElementById('bookmarkButton');
            bookmarkButton.click();
            bookmarkButton.blur();
        }

        if (event.code == "KeyX" && !running & window.history.state != "select") {
            if (window.history.state == "recap") {
                if (await askConfirmation("Switch to training? Your current recap progress will be lost.", "Switch to training")) {
                    changeMode("train");
                }
            } else {
                changeMode("recap");
            }
            return;
        }


        if (event.target.tagName == "INPUT") {
            return;
        }

        if (event.code == "KeyH" && !running && window.history.state != "select") {
            if (event.target.id != "hintWindow" && dialogOpenId != "hintWindow" && !dialogOpen) {
                if (event.shiftKey) {
                    document.getElementById("showHintcurrentCaseButton").click();
                } else {
                    showHint(null, window.currentCase);
                }
            }
        }

        if (!allowed || !window.allowStartingTimer)
            return; // preventing auto-repeat and empty scrambles
        if (event.code != "ShiftLeft") // shift
            allowed = false;

        if (running) {
            if (event.code == "Escape") {
                timerAbort();
            }
            else {
                // stop timer on any button other than escape
                timerStop();
            }
            return;
        }
        else if (event.code == "Space" && holdReadyAt === null) {
            timerSetReady();
            return;
        }
    });

    /// keyup event for starting the timer
    document.getElementById("bodyid").addEventListener("keyup", function (event) {
        allowed = true;
        if (confirmationDialog.open || !window.allowStartingTimer) {
            if (event.code === 'Space' && holdReadyAt !== null) {
                cancelTimerHold();
            }
            return; // preventing auto-repeat
        }
        if (!running && !waiting && (event.code == "Space")) {
            timerStart();
        }
        else if (holdReadyAt === null) {
            timerAfterStop();
        }
    });

    timerDiv = document.getElementById("timerDiv")
    timerDiv.addEventListener("pointerdown", handleTouchStart, false);
    timerDiv.addEventListener("pointerup", handleTouchEnd, false);
    timerDiv.addEventListener("pointermove", (event) => {event.preventDefault();}, false);
    timerDiv.addEventListener("pointercancel", (event) => {
        event.preventDefault();
        if (holdReadyAt !== null) {
            cancelTimerHold();
        }
    }, false);
    window.addEventListener('keydown', function (e) {
        if (e.code == 'Space' && (e.target == document.body || e.target.tagName == "DIALOG")) {
            e.preventDefault();
        }
    });

    window.addEventListener('resize', resize);

    loadSelection();
    loadAlgs();
    displayStats();
    window.history.replaceState('select', '', "?select")
    document.getElementById('bodyid').style.display = "flex";
    if (startState != "select" && startState != "") {
        changeMode(startState);
    } else {
        showMode('select');
    }
    if (sessionStorage.getItem('trainerDataImported')) {
        sessionStorage.removeItem('trainerDataImported');
        showToast('Trainer data imported.');
    }
    // document.body.style.display = "unset !important";
}

function fetchAll(...resources) {
    var destination = []
    resources.forEach(it => {
        destination.push(fetch(it).then((response) => response.json()))
    })
    return Promise.all(destination)
}

fetchAll("selected_algsets.json", "groups_info.json", "algsets_info.json", "algs_info.json", "scrambles.json", "combined.json")
    .then(
        (dicts) => {
            window.selectedAlgSets = dicts[0];
            window.algsGroups = dicts[1];
            window.algsets = dicts[2];
            window.algsInfo = dicts[3];
            window.scramblesMap = dicts[4];
            combined = dicts[5];

            Object.assign(selectionPresets['Default']['selCases'], selCases);
            Object.assign(selectionPresets['Default']['selectedAlgSets'], window.selectedAlgSets);
            loadSettings();
        }
    ).then((_) => {
        fetch("../template.html")
        .then((response) => response.text())
        .then((bodyHTML) => {
            applySettings();
            document.body.outerHTML = bodyHTML;
            window.requestAnimationFrame(() => {window.requestAnimationFrame(main)});
            document.getElementById("versionLabel").textContent = `v${APP_VERSION}`;
        });
    }
)
