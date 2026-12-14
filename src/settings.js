var defaultColors = {
    'light': {
        '--text': "oklch(25% 0 0)",
        '--background': "oklch(96% 0.01 97)",
        '--panel': "oklch(86% 0.01 97)",
        '--secondary': "oklch(75% 0.09 99)",
        '--primary': "oklch(45% 0.08 136)",
        '--accent': "oklch(85% 0.16 98)"
    },
    "dark": {
        '--text': "oklch(99% 0 91)",
        '--background': "oklch(33% 0.0 0)",
        '--panel': "oklch(23% 0 0)",
        '--secondary': "oklch(69% 0.09 98)",
        '--primary': "oklch(82% 0.07 135)", 
        '--accent': "oklch(91% 0.16 98)"
    }  
}
var defaultSettings = {
    'baseSize':  isMobile() ? 1.0 : 1.0,
    'timerSize': 5.0,
    'scrambleSize': 2,
    'weightedChoice': true,
    'weightedChoiceTime' : false,
    'holdDelaySeconds': 0.2,
    'colors': {},
    'cubecolors': {
        "white": "#fafafa",
        "ignore": "#777",
        "black": "#222",
        "lightblue": "#A0CBE8",
        "blue": "#4E79A7",
        "red": "#E15759",
        "pink": "#FF9D9A",
        "beige": "#f4f3aa",
        "yellow": "#F1CE63",
        "green": "#59A14F",
        "lightgreen": "#8CD17D",
        "purple": "#B07AA1",
        "orange": "#F28E2B"
    },
    'selectedAlgSets': {},
    'trainerScrambleOverrides': {},
    'scrambleFromEif': false,
    'letterSchemeCorners': "abcdefghijklmnopqrstuvwx",
    'letterSchemeEdges': "abcdefghijklmnopqrstuvwx",
    'letterpairs': {},
    'useEdgesLetterPairs': false,
    'useCornersLetterPairs': false,
};

var defaultCubeColors = {
    'default': {...defaultSettings['cubecolors']},
    'redgreen': {
        "white": "#fafafa",
        "ignore": "#777",
        "black": "#222",
        "lightblue": "#A0CBE8",
        "blue": "#4E79A7",
        "red": "#E157BD",
        "pink": "#FF9AD5",
        "beige": "#F4F3AA",
        "yellow": "#F1CE63",
        "green": "#59A14F",
        "lightgreen": "#8CD17D",
        "purple": "#900067",
        "orange": "#9E6405"
    },
    'blueyellow': {
        "white": "#fafafa",
        "ignore": "#777",
        "black": "#222",
        "lightblue": "#A0E8E5",
        "blue": "#4E75A7",
        "red": "#E15759",
        "pink": "#FF9D9A",
        "beige": "#f4f3aa",
        "yellow": "#F1CE63",
        "green": "#59A14F",
        "lightgreen": "#8CD17D",
        "purple": "#B07AA1",
        "orange": "#F28E2B"
    }
}

var currentSettings = {};
Object.assign(currentSettings, defaultSettings);
Object.assign(currentSettings['colors'], defaultColors[getColorScheme()]);
Object.assign(currentSettings['selectedAlgSets'], window.selectedAlgSets);

var defaultTrainerScrambleOptions = {
    preRotations: [...preRotations],
    postRotations: [...postRotations],
    preMoves: [...preMoves],
    postMoves: [...postMoves]
};
var trainerScrambleOptionNames = ['preRotations', 'postRotations', 'preMoves', 'postMoves'];


function loadSettings() {
    var loaded = localStorage.getItem('ALLGSettings');
    if (loaded != null) {    
        currentSettings = JSON.parse(localStorage.getItem('ALLGSettings'));
        if (!Number.isFinite(currentSettings.holdDelaySeconds) || currentSettings.holdDelaySeconds < 0) {
            currentSettings.holdDelaySeconds = currentSettings.enableHoldDelay === false ? 0 : defaultSettings.holdDelaySeconds;
        }
        delete currentSettings.enableHoldDelay;
        for (const [key, value] of Object.entries(defaultSettings)) {
            if (!(key in currentSettings)) {
                currentSettings[key] = value;
            }
        }
        currentSettings.colors['--panel'] ??= getDarkerBackground(toSrgb(new Color(currentSettings.colors['--background'])));
    };
}

function saveSettings() {
    localStorage.setItem('ALLGSettings', JSON.stringify(currentSettings));
}


function clip(x, l, h) {
    return Math.min(Math.max(x, l), h);
}

function toSrgb(color) {
    return color.toGamut({'space': 'sRGB'});
}

function toHexColor(color) {
    return color.to('srgb').toString({ format: 'hex', collapse: false });
}

function toOklchStr(color) {
    var s = 'oklch(';
    s += Math.round(100 * color.oklch.l) + '% ';
    s += Math.round(100 * color.oklch.c) / 100 + ' ';
    var h = Number.isNaN(color.oklch.h) ? 0 : color.oklch.h;
    s += Math.round(h) + ')'
    return s;
}

function getDarkerBackground(color) {
    color.oklch.l -= 0.1;
    return toOklchStr(color);
}

function computeColors(previewPicker) {
    var body = document.body;
    var contrastAlg = 'WCAG21';
    var minContrast = 3;
    const minPanelContrast = 4.5;
    const colors = {};
    for (const [key, savedColor] of Object.entries(currentSettings.colors)) {
        const value = previewPicker?.id === key ? previewPicker.value : savedColor;
        const color = toSrgb(new Color(value));
        colors[key] = color;
        body.style.setProperty(key, value);
        if (!previewPicker) {
            const picker = document.getElementById(key);
            if (picker) {
                picker.value = toHexColor(color);
            }
        }
    }
    const {
        '--text': textColor,
        '--background': backgroundColor,
        '--panel': panelColor,
        '--secondary': secondaryColor,
        '--primary': primaryColor,
        '--accent': accentColor
    } = colors;

    var contrastBackText = backgroundColor.contrast(textColor, contrastAlg);
    var contrastBacksecondary = backgroundColor.contrast(secondaryColor, contrastAlg);
    var contrastBackprimary = backgroundColor.contrast(primaryColor, contrastAlg);
    var contrastBackAccent = backgroundColor.contrast(accentColor, contrastAlg);
    var contrastTextsecondary = textColor.contrast(secondaryColor, contrastAlg);
    var contrastTextprimary = textColor.contrast(primaryColor, contrastAlg);
    var contrastTextAccent = textColor.contrast(accentColor, contrastAlg);
    var buttonText = contrastBacksecondary > contrastTextsecondary ? 'var(--background)' : "var(--text)";
    var primaryText = contrastBackprimary > contrastTextprimary ? "var(--background)" : "var(--text)";
    var accentText = contrastBackAccent > contrastTextAccent ? "var(--background)" : "var(--text)";
    body.style.setProperty('--secondaryText', buttonText);
    body.style.setProperty('--primaryText', primaryText);
    body.style.setProperty('--accentText', accentText);

    let panelText = 'var(--text)';
    if (panelColor.contrast(textColor, contrastAlg) < minPanelContrast) {
        panelText = panelColor.contrast(new Color('#ffffff'), contrastAlg) > panelColor.contrast(new Color('#000000'), contrastAlg)
            ? '#ffffff' : '#000000';
    }
    body.style.setProperty('--panelText', panelText);

    if (contrastBackprimary < minContrast) {
        var sign = primaryColor.oklch.l > backgroundColor.oklch.l ? 1 : -1;
        primaryColor.oklch.l += sign * 0.3;
    }
    body.style.setProperty('--primaryBG', toOklchStr(primaryColor));
    body.style.setProperty('--panelLink', panelColor.contrast(primaryColor, contrastAlg) >= minPanelContrast
        ? 'var(--primaryBG)' : 'var(--panelText)');
    primaryColor.oklch.l += backgroundColor.oklch.l > primaryColor.oklch.l ? 0.1 : -0.1;
    body.style.setProperty('--primaryBGHover', toOklchStr(primaryColor));
    secondaryColor.oklch.l += backgroundColor.oklch.l > secondaryColor.oklch.l ? 0.1 : -0.1;
    body.style.setProperty('--secondaryHover', toOklchStr(secondaryColor));
    accentColor.oklch.l += backgroundColor.oklch.l > accentColor.oklch.l ? 0.1 : -0.1;
    body.style.setProperty('--accentHover', toOklchStr(accentColor));
    body.style.setProperty('--backgroundDarker', getDarkerBackground(backgroundColor));
    try {
        document.getElementById('timer').style.color = 'var(--text)';
    } catch(e) {}
}

function loadCubeColorPickers() {
    for (const [key, value] of Object.entries(defaultCubeColors.default)) {
        const picker = document.getElementById(`cc-${key}`);
        picker.value = toHexColor(toSrgb(new Color(currentSettings.cubecolors[key] ?? value)));
    }
    previewCubeColors();
}

function applySettings() {
    try {    
        document.getElementById('timer').style.fontSize = currentSettings['timerSize'] + "em";
        document.getElementById('scramble').style.fontSize = currentSettings['scrambleSize'] + "em";
        document.getElementById('holdDelaySeconds').value = currentSettings.holdDelaySeconds;
        document.getElementById("weighted_choice_on_off").checked = currentSettings['weightedChoice'];
        document.getElementById("weighted_choice_time_on_off").checked = currentSettings['weightedChoiceTime']
        document.getElementById('scrambleFromEif').checked = currentSettings.scrambleFromEif;
        document.getElementById('cornerSchemeInput').value = currentSettings['letterSchemeCorners'];
        document.getElementById('edgeSchemeInput').value = currentSettings['letterSchemeEdges'];
        document.getElementById('edges_letter_pairs_on_off').checked = currentSettings['useEdgesLetterPairs'];
        document.getElementById('corners_letter_pairs_on_off').checked = currentSettings['useCornersLetterPairs'];
    } catch(e) {}
    applyTrainerScrambleOverrides();
    document.body.style.fontSize = currentSettings['baseSize'] + "em";
    computeColors();
}

function applyTrainerScrambleOverrides() {
    var trainerOverrides = currentSettings['trainerScrambleOverrides'][selectionArrayKey] || {};
    for (const key of trainerScrambleOptionNames) {
        var override = trainerOverrides[key];
        window[key] = Array.isArray(override) && override.length > 0
            ? [...override]
            : [...defaultTrainerScrambleOptions[key]];

        var input = document.getElementById(`trainerScramble-${key}`);
        if (input) {
            input.value = Array.isArray(override) ? override.join('\n') : '';
        }
    }
}

function changeTrainerScrambleOverride(event, key) {
    var value = event.target.value;
    var trainerOverrides = currentSettings['trainerScrambleOverrides'][selectionArrayKey];
    if (!trainerOverrides) {
        trainerOverrides = {};
        currentSettings['trainerScrambleOverrides'][selectionArrayKey] = trainerOverrides;
    }

    if (value.trim() === '') {
        delete trainerOverrides[key];
    } else {
        trainerOverrides[key] = value.split(/\r?\n/).map(option => option.trim());
    }
    if (Object.keys(trainerOverrides).length === 0) {
        delete currentSettings['trainerScrambleOverrides'][selectionArrayKey];
    }

    applyTrainerScrambleOverrides();
    saveSettings();
}


function adjustSize(item, inc) {
    if (item == 'timer') {
        currentSettings['timerSize'] += inc;
        document.getElementById('timer').style.fontSize = currentSettings['timerSize'] + "em";
    }

    if (item == 'scramble') {
        currentSettings['scrambleSize'] += inc;
        document.getElementById('scramble').style.fontSize = currentSettings['scrambleSize'] + "em";
    }
    if (item == 'body') {
        currentSettings['baseSize'] += inc
        document.body.style.fontSize = currentSettings['baseSize'] + "em";
        resize();
    }
    saveSettings();
}

function changeColor(event) {
    currentSettings.colors[event.target.id] = event.target.value;
    computeColors();
    saveSettings();
}

function applyCubeColors(palette) {
    currentSettings.cubecolors = palette;
    saveSettings();
    loadCubeColorPickers();
    refreshCubeDiagrams();
}

function changeCubeColor(picker) {
    applyCubeColors({ ...currentSettings.cubecolors, [picker.id.slice(3)]: picker.value });
}

function changeSettingsKey(event, key) {
    currentSettings[key] = event.srcElement.value;
    saveSettings();
}

function matchesPalette(colors, preset) {
    return Object.entries(preset).every(([key, value]) => {
        const current = colors[key];
        return current === value || (current != null &&
            toHexColor(toSrgb(new Color(current))) === toHexColor(toSrgb(new Color(value))));
    });
}

async function canApplyPalette(colors, preset, presets, message, action) {
    if (matchesPalette(colors, preset)) {
        return false;
    }
    return Object.values(presets).some((preset) => matchesPalette(colors, preset)) ||
        askConfirmation(message, action);
}

async function resetCubeColors(presetName) {
    const preset = defaultCubeColors[presetName];
    if (!await canApplyPalette(currentSettings.cubecolors, preset, defaultCubeColors,
        'Apply this cube color preset? Your custom cube colors will be replaced.', 'Apply cube colors')) {
        return;
    }
    applyCubeColors({ ...currentSettings.cubecolors, ...preset });
}

async function resetStyle(theme) {
    const preset = defaultColors[theme];
    if (!await canApplyPalette(currentSettings.colors, preset, defaultColors,
        `Switch to the ${theme} theme? Your custom theme colors will be replaced.`, 'Switch theme')) {
        return;
    }
    Object.assign(currentSettings.colors, preset);
    computeColors();
    saveSettings();
}

function changeHoldDelay(input) {
    const seconds = input.valueAsNumber;
    if (Number.isFinite(seconds) && seconds >= 0) {
        currentSettings.holdDelaySeconds = seconds;
        saveSettings();
    }
    input.value = currentSettings.holdDelaySeconds;
}

function toggleSetting(element, key) {
    currentSettings[key] = !currentSettings[key];
    element.checked = currentSettings[key];
    saveSettings();
}

function uploadLetterPairs() {
    var files = document.getElementById('uploadLP').files;
    if (files.length != 1) {
        return false;
    }

    var fr = new FileReader();
    
    fr.onload = function(e) { 
        try {
            var result = JSON.parse(e.target.result);
            currentSettings['letterpairs'] = result;
            saveSettings();
            showToast("Letter pair words updated.");
        } catch (e) {
            console.error(e);
            showToast("Could not import letter pairs. Choose a JSON file that maps letter pairs to words.");
        }
        
    }
    fr.readAsText(files.item(0));
}
