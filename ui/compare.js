'use strict';
// Para mantener la demo accesible desde file:// se usa un script clásico.
// skipped lleva los archivos omitidos en cada lectura. Con omisiones no se sabe si una
// entrada ausente se ha retirado o no se ha leído, así que el cambio queda por confirmar.
function compareEntries(reference, current, source = 'windows-run', skipped = {reference:0, current:0}) {
  if (!['windows-run','linux-xdg','demo'].includes(source)) throw new Error('Origen desconocido');
  function index(entries) {
    const map = new Map();
    for (const entry of entries) {
      if (!entry || typeof entry.name !== 'string' || !entry.name ||
          typeof entry.revision !== 'string' || !entry.revision) {
        throw new Error('Entrada incompleta');
      }
      const key = source === 'linux-xdg' ? entry.name : entry.name.toLowerCase();
      if (map.has(key)) throw new Error('Nombre ambiguo');
      map.set(key, entry);
    }
    return map;
  }
  const before = index(reference);
  const after = index(current);
  const rows = [];
  for (const [key, entry] of after) {
    const old = before.get(key);
    const state = !old ? (skipped.reference ? 'unsure-added' : 'added') : old.revision === entry.revision ? 'same' : 'changed';
    rows.push({ name: entry.name, state });
  }
  for (const [key, entry] of before) {
    if (!after.has(key)) rows.push({ name: entry.name, state: skipped.current ? 'unsure-removed' : 'removed' });
  }
  const order = ['added', 'changed', 'removed', 'unsure-added', 'unsure-removed', 'same'];
  return rows.sort((a,b) => order.indexOf(a.state) - order.indexOf(b.state) ||
    a.name.localeCompare(b.name, 'es'));
}
if (typeof module !== 'undefined') module.exports = compareEntries;
