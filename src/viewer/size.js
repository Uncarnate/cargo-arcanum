// Keep paper units until the last step. A PDF uses points, whereas a
// PNG needs an integral number of pixels and a physical pixel density.
const paperSize = $('#paper-size'), paperOrientation = $('#orientation');
const pageWidth = $('#page-width'), pageHeight = $('#page-height'), pageUnit = $('#page-unit');
const ppi = $('#ppi');
const sizes = {
  a5: [148, 210], a4: [210, 297], a3: [297, 420], a2: [420, 594], a1: [594, 841], a0: [841, 1189],
  letter: [8.5, 11, 'US Letter'], legal: [8.5, 14, 'US Legal'], tabloid: [11, 17, 'Tabloid'],
  poster18: [18, 24, 'Poster'], poster24: [24, 36, 'Poster'],
};
let landscape, orientationChosen;
// Clicking the suggested orientation pins it even without a change event.
paperOrientation.onclick = ({target}) => {
  if (target.checked) orientationChosen = true;
};
function preset(key) {
  const [w, h, name] = sizes[key];
  return {width: landscape ? h : w, height: landscape ? w : h, unit: name ? 'in' : 'mm'};
}
function orientPaper(wide) {
  // Square or incomplete custom dimensions have no orientation.
  paperOrientation.disabled = wide === null;
  paperOrientation.querySelector('[value=portrait]').checked = wide === false;
  paperOrientation.querySelector('[value=landscape]').checked = wide === true;
  if (wide === null || landscape === wide) return;
  landscape = wide;
  for (const key of Object.keys(sizes)) {
    const {width, height, unit} = preset(key);
    const label = (sizes[key][2] || key.toUpperCase()) + ' · ' + width + ' × ' + height + ' ' + unit;
    const option = paperSize.querySelector('[value=' + key + ']');
    if (option) option.textContent = label;
    else paperSize.add(new Option(label, key), paperSize.lastElementChild);
  }
}
orientPaper(false);

// Keep the original measurements across unit changes. The displayed numbers
// can be rounded and the preview may still belong to a previous edit.
function readDimensions() {
  return {width: pageWidth.valueAsNumber, height: pageHeight.valueAsNumber, unit: pageUnit.value};
}
let dimensions = readDimensions();
function displayDimensions(unit) {
  const perInch = {in: 1, mm: 25.4, px: +ppi.value};
  const scale = perInch[unit] / perInch[dimensions.unit];
  const convert = n => Number.isFinite(n) ? +(n * scale).toFixed(unit === 'px' ? 0 : 4) : '';
  pageUnit.value = unit;
  pageWidth.value = convert(dimensions.width);
  pageHeight.value = convert(dimensions.height);
}
pageWidth.oninput = pageHeight.oninput = event => {
  dimensions = readDimensions();
  orientationChosen = true;
  refreshProof(event);
};

function chooseOrientation(wide) {
  orientationChosen = true;
  if (paperSize.value === 'custom' && wide !== landscape) {
    [dimensions.width, dimensions.height] = [dimensions.height, dimensions.width];
    [pageWidth.value, pageHeight.value] = [pageHeight.value, pageWidth.value];
  }
  orientPaper(wide);
}

function sizeControls(format, ratio) {
  const pdf = format === 'pdf', png = format === 'png';
  $('#dimensions').hidden = !pdf && !png;
  if (!pdf && !png) return;
  paperSize.options[0].hidden = pageUnit.options[2].hidden = pdf;
  if (pdf && paperSize.value === 'drawing') paperSize.value = 'a4';
  const custom = paperSize.value === 'custom';
  if (custom && pdf && pageUnit.value === 'px') displayDimensions('in');
  $('#custom-size').hidden = !custom;
  paperOrientation.hidden = paperSize.value === 'drawing';
  $('#resolution').hidden = !png || paperOrientation.hidden || (custom && pageUnit.value === 'px');
  pageWidth.step = pageHeight.step = pageUnit.value === 'px' ? '1' : 'any';
  pageWidth.min = pageHeight.min = pageUnit.value === 'px' ? '1' : '.01';
  if (custom) {
    const {width, height} = readDimensions();
    orientPaper(pageWidth.validity.valid && pageHeight.validity.valid && width !== height ? width > height : null);
  } else {
    orientPaper(!orientationChosen && ratio ? ratio > 1 : landscape);
    if (sizes[paperSize.value]) dimensions = preset(paperSize.value);
  }
}

function sheetSize(format, svg) {
  const box = svg?.viewBox.baseVal;
  const custom = paperSize.value === 'custom';
  if (custom) {
    if (!pageWidth.validity.valid || !pageHeight.validity.valid) {
      throw new RangeError('Enter a positive width and height' + (pageUnit.value === 'px' ? ' in whole pixels.' : '.'));
    }
  } else {
    if (!orientationChosen && box) orientPaper(box.width > box.height);
    dimensions = sizes[paperSize.value] ? preset(paperSize.value) :
      {width: svg.width.baseVal.value, height: svg.height.baseVal.value, unit: 'px'};
  }
  const {width, height, unit} = custom ? readDimensions() : dimensions;
  const scale = unit === 'mm' ? 1 / 25.4 : 1;
  const label = width + ' × ' + height + ' ' + unit;
  if (format === 'pdf') {
    const w = width * scale * 72, h = height * scale * 72;
    if (Math.max(w, h) > 14400) throw new RangeError('Choose a PDF up to 200 inches (5080 mm) per side.');
    return {width: w, height: h, unit, label: label + ' · Vector PDF'};
  }
  const density = unit === 'px' ? 0 : +ppi.value;
  const w = Math.round(width * scale * (density || 1)), h = Math.round(height * scale * (density || 1));
  if (Math.min(w, h) < 1) throw new RangeError('Choose at least one pixel per side.');
  if (Math.max(w, h) > 32767 || w * h > 150000000) {
    throw new RangeError('Choose a lower resolution or a smaller image (up to 150 MP and 32,767 px per side).');
  }
  return {width: w, height: h, density, label: w + ' × ' + h + ' px' + (density ? ' · ' + label : '')};
}
