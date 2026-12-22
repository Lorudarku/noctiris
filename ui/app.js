'use strict';
const byId = id => document.getElementById(id);
const invoke = window.__TAURI__?.core?.invoke;
const demo = !invoke;
const example = [
  {name:'Brisa Audio', revision:'1'}, {name:'Faro Sync', revision:'2'},
  {name:'Lume Notes', revision:'3'}, {name:'Atlas Drive', revision:'4'}
];
const nextExample = [
  example[0], {...example[1], revision:'5'}, example[3], {name:'Nube Chat', revision:'6'}
];
const labels = { added:'Nueva', changed:'Modificada', removed:'Retirada', same:'Sin cambios' };
let reference = null;
let rows = [];
let compared = false;

function element(tag, value, className) {
  const node = document.createElement(tag);
  node.className = className;
  node.textContent = value;
  return node;
}

function render() {
  const list = byId('list');
  list.replaceChildren();
  byId('current').textContent = rows.filter(r => r.state !== 'removed').length;
  for (const key of ['added','changed','removed']) {
    byId(key).textContent = rows.filter(row => row.state === key).length;
  }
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
    const capture = demo
      ? { source:'demo', entries:first ? example : nextExample, skipped:0 }
      : await invoke('snapshot');
    const {source, entries, skipped} = capture;
    if (!Array.isArray(entries) || !Number.isSafeInteger(skipped) || skipped < 0 ||
        (!first && reference.source !== source) || (demo !== (source === 'demo'))) {
      throw new Error('Captura inválida');
    }
    const nextRows = compareEntries(first ? entries : reference.entries, entries, source);
    if (first) reference = capture;
    if (!demo) {
      const linux = source === 'linux-xdg';
      byId('mode').textContent = linux ? 'Linux · XDG' : 'Windows · Run';
      byId('scope').textContent = linux
        ? 'Se comparan archivos .desktop de autoinicio del usuario, incluidos los desactivados. También cuentan los cambios de comentarios.'
        : 'Se comparan valores de la clave Run del usuario actual.';
    }
    byId('coverage').hidden = !(reference.skipped || skipped);
    byId('coverage').textContent = 'Archivos omitidos en la referencia y en esta lectura, respectivamente: ' +
      reference.skipped+' y '+skipped+'. Una retirada puede indicar que un archivo dejó de cumplir los requisitos de lectura.';
    rows = nextRows;
    compared = !first;
    if (first) byId('filter').checked = false;
    render();
    const count = rows.filter(row => row.state !== 'same').length;
    message.className = '';
    message.textContent = first
      ? (demo ? 'Datos ficticios. Pulsa «Simular cambios» para ver una segunda lectura.' :
        'Referencia tomada. Vuelve a leer cuando quieras comparar con este momento.')
      : (count === 1 ? 'Hay 1 cambio respecto a la referencia.' : 'Hay '+count+' cambios respecto a la referencia.');
    byId('reset').hidden = !compared;
    byId('reset').textContent = demo ? 'Reiniciar demo' : 'Tomar nueva referencia';
    byId('scan').textContent = demo ? 'Simular cambios' : 'Volver a leer';
    if (demo && compared) byId('scan').hidden = true;
    else byId('scan').hidden = false;
  } catch {
    message.className = 'error';
    message.textContent = reference === null ? 'No se pudo tomar la referencia. Reintenta la lectura.' :
      'Lectura incompleta. Se conserva el último resultado válido.';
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
