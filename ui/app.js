'use strict';
const byId = id => document.getElementById(id);
const invoke = window.__TAURI__?.core?.invoke;
const demo = !invoke;
const brisa = {name:'Brisa Audio', revision:'1'}, faro = {name:'Faro Sync', revision:'2'},
  lume = {name:'Lume Notes', revision:'3'}, atlas = {name:'Atlas Drive', revision:'4'},
  nube = {name:'Nube Chat', revision:'6'}, newFaro = {...faro, revision:'5'};
// La referencia de la demo y las dos lecturas siguientes. La última omite un archivo.
const examples = [
  {source:'demo', entries:[brisa, faro, lume, atlas], skipped:0},
  {source:'demo', entries:[brisa, newFaro, atlas, nube], skipped:0},
  {source:'demo', entries:[brisa, newFaro, nube], skipped:1}
];
const labels = {
  added:'Nueva', changed:'Modificada', removed:'Retirada', same:'Sin cambios',
  'unsure-added':'Alta por confirmar', 'unsure-removed':'Ausencia por confirmar'
};
const unsure = row => row.state.startsWith('unsure-');
let reference = null;
let rows = [];
let compared = false;
let step = 0;

function element(tag, value, className) {
  const node = document.createElement(tag);
  node.className = className;
  node.textContent = value;
  return node;
}

const files = count => count === 1 ? '1 archivo' : count+' archivos';

function summary() {
  const doubts = rows.filter(unsure).length;
  const changes = rows.filter(row => row.state !== 'same').length - doubts;
  if (!doubts) return changes === 1 ? 'Hay 1 cambio respecto a la referencia.' : 'Hay '+changes+' cambios respecto a la referencia.';
  if (!changes) return 'No hay cambios confirmados respecto a la referencia. Hay '+doubts+' por confirmar.';
  return 'Hay '+(changes === 1 ? '1 cambio confirmado' : changes+' cambios confirmados')+
    ' respecto a la referencia y '+doubts+' por confirmar.';
}

// Qué implican las omisiones de la referencia y las de la última lectura.
function coverage(skipped) {
  const texts = [];
  if (compared && skipped) {
    texts.push('La última lectura válida omitió '+files(skipped)+'. Si falta una entrada, puede que se haya retirado o que no se haya podido leer.');
  }
  if (reference.skipped) {
    texts.push('La referencia omitió '+files(reference.skipped)+'. Si aparece una entrada, puede que ya estuviera. ' +
      'Volver a leer no lo aclara. Tomar una referencia nueva solo ayuda si ya no omite archivos.');
  }
  return texts.join(' ');
}

function render() {
  const list = byId('list');
  list.replaceChildren();
  byId('current').textContent = rows.filter(row => !['removed','unsure-removed'].includes(row.state)).length;
  for (const key of ['added','changed','removed']) {
    byId(key).textContent = rows.filter(row => row.state === key).length;
  }
  byId('unsure').textContent = rows.filter(unsure).length;
  for (const {name,state} of rows) {
    if (byId('filter').checked && state === 'same') continue;
    const row = element('div','','row');
    const identity = element('div','','identity');
    const mark = element('span',Array.from(name)[0].toUpperCase(),'symbol');
    mark.setAttribute('aria-hidden','true');
    identity.append(mark, element('bdi',name,'name'));
    row.append(identity,element('span',compared ? labels[state] : 'Referencia','tag '+state));
    list.append(row);
  }
  if (!list.childElementCount) {
    list.append(element('div',rows.length ? 'Sin cambios que mostrar.' : 'No hay entradas en este origen.','row'));
  }
}

async function scan(reset = false) {
  const first = reset || reference === null;
  const message = byId('message');
  byId('scan').disabled = byId('reset').disabled = true;
  try {
    const nextStep = first ? 0 : step+1;
    const capture = demo ? examples[nextStep] : await invoke('snapshot');
    const {source, entries, skipped} = capture;
    if (!Array.isArray(entries) || !Number.isSafeInteger(skipped) || skipped < 0 ||
        (!first && reference.source !== source) || (demo !== (source === 'demo'))) {
      throw new Error('Captura inválida');
    }
    const nextRows = compareEntries(first ? entries : reference.entries, entries, source,
      {reference:first ? skipped : reference.skipped, current:skipped});
    if (first) reference = capture;
    if (!demo) {
      const linux = source === 'linux-xdg';
      byId('mode').textContent = linux ? 'Linux · XDG' : 'Windows · Run';
      byId('scope').textContent = linux
        ? 'Se comparan archivos .desktop de autoinicio del usuario, incluidos los desactivados. También cuentan los cambios de comentarios.'
        : 'Se comparan valores de la clave Run del usuario actual.';
    }
    rows = nextRows;
    compared = !first;
    step = nextStep;
    byId('coverage').textContent = coverage(skipped);
    byId('coverage').hidden = !(reference.skipped || skipped);
    if (first) byId('filter').checked = false;
    render();
    message.className = '';
    message.textContent = first
      ? (demo ? 'Datos ficticios. Pulsa «Simular cambios» para ver una segunda lectura.' :
        'Referencia tomada. Vuelve a leer cuando quieras comparar con este momento.')
      : summary();
    if (demo && step === 1) message.textContent += ' Pulsa «Simular archivo omitido» para ver qué pasa si no se puede leer todo.';
    byId('reset').hidden = !compared;
    byId('reset').textContent = demo ? 'Reiniciar demo' : 'Tomar nueva referencia';
    byId('scan').textContent = !demo ? 'Volver a leer' : first ? 'Simular cambios' : 'Simular archivo omitido';
    byId('scan').hidden = demo && step === examples.length-1;
  } catch {
    message.className = 'error';
    message.textContent = reference === null ? 'No se pudo tomar la referencia. Reintenta la lectura.' :
      'No se pudo leer. Se conserva el último resultado válido.';
    if (reference === null) byId('scan').textContent = 'Reintentar';
  } finally {
    byId('scan').disabled = byId('reset').disabled = false;
  }
}

byId('mode').textContent = demo ? 'Demo · Datos ficticios' : 'Lectura local';
byId('subtitle').textContent = demo ? 'Explora el panel sin acceder a tu equipo.' :
  'Compara las entradas de la sesión actual.';
byId('scan').onclick = () => scan();
byId('reset').onclick = () => scan(true);
byId('filter').onchange = render;
scan();
