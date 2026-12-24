// Simula el DOM mínimo y el puente con Tauri, sin tocar el registro de Windows.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const read = file => fs.readFileSync(path.join(__dirname, '../ui', file), 'utf8');
class Element {
  children = [];
  append(...nodes) { this.children.push(...nodes); }
  replaceChildren() { this.children = []; }
  get childElementCount() { return this.children.length; }
  setAttribute(name, value) { this[name] = value; }
}
async function load(invoke) {
  const elements = {};
  for (const [, id] of read('index.html').matchAll(/id="([^"]+)"/g)) elements[id] = new Element();
  const context = {
    document: { getElementById: id => elements[id], createElement: () => new Element() },
    window: invoke ? { __TAURI__: {core:{invoke}} } : {}
  };
  await vm.runInNewContext(read('compare.js') + '\n' + read('app.js'), context);
  return elements;
}
const counters = ui => Object.fromEntries(
  ['current','added','changed','removed','unsure'].map(id => [id, ui[id].textContent]));
const tags = ui => ui.list.children.map(row => row.children[1].textContent);
test('demo, filtro de cambios y reinicio', async () => {
  const ui = await load();
  assert.equal(ui.current.textContent,4);
  await ui.scan.onclick();
  for (const id of ['added','changed','removed']) assert.equal(ui[id].textContent,1);
  ui.filter.checked = true;
  ui.filter.onchange();
  assert.equal(ui.list.childElementCount,3);
  assert.equal(ui.unsure.textContent,0);
  assert.equal(ui.coverage.hidden,true);
  assert.equal(ui.scan.hidden,false);
  // El segundo paso omite un archivo. La retirada anterior deja de estar confirmada.
  await ui.scan.onclick();
  assert.equal(ui.scan.hidden,true);
  assert.deepEqual(counters(ui),{current:3,added:1,changed:1,removed:0,unsure:2});
  assert.deepEqual(tags(ui),['Nueva','Modificada','Ausencia por confirmar','Ausencia por confirmar']);
  assert.match(ui.coverage.textContent,/última lectura válida omitió 1 archivo\./);
  await ui.reset.onclick();
  assert.equal(ui.scan.hidden,false);
  assert.equal(ui.coverage.hidden,true);
  assert.equal(ui.list.childElementCount,4);
  assert.equal(ui.added.textContent,0);
  await ui.scan.onclick();
  assert.equal(ui.removed.textContent,1);
});
test('un fallo inicial permite reintentar y uno posterior mantiene el resultado',async () => {
  let n = 0;
  const ui = await load(async cmd => {
    assert.equal(cmd,'snapshot');
    n++;
    if (n === 1 || n === 4) throw Error();
    return {source:'windows-run',entries:[{name:'<texto>',revision:String(n)}],skipped:0};
  });
  assert.equal(ui.message.className,'error');
  await ui.scan.onclick();
  assert.equal(ui.list.children[0].children[0].children[1].textContent,'<texto>');
  await ui.scan.onclick();
  assert.equal(ui.changed.textContent,1);
  await ui.scan.onclick();
  assert.equal(ui.message.className,'error');
  assert.equal(ui.changed.textContent,1);
  await ui.reset.onclick();
  assert.equal(ui.changed.textContent,0);
});
test('XDG muestra el alcance y conserva los avisos de la referencia', async () => {
  let n = 0;
  const ui = await load(async () => ({
    source:'linux-xdg', entries:[], skipped: ++n === 1 ? 1 : 0
  }));
  assert.equal(ui.mode.textContent,'Linux · XDG');
  assert.match(ui.scope.textContent,/desktop/);
  await ui.scan.onclick();
  assert.equal(ui.coverage.hidden,false);
  await ui.reset.onclick();
  assert.equal(ui.coverage.hidden,true);
});
test('no mezcla sistemas ni sustituye la referencia tras una respuesta inválida', async () => {
  const queue = [
    {source:'windows-run', entries:[{name:'Faro',revision:'1'}],skipped:0},
    {source:'linux-xdg', entries:[], skipped:0},
    {source:'windows-run', entries:null, skipped:0},
    {source:'windows-run', entries:[], skipped:0}
  ];
  const ui = await load(async () => queue.shift());
  for (let i=0;i<2;i++) {
    await ui.scan.onclick();
    assert.equal(ui.message.className,'error');
    assert.equal(ui.current.textContent,1);
  }
  await ui.scan.onclick();
  assert.equal(ui.removed.textContent,1);
});
test('los cinco casos de F03 en la lista, los contadores, el mensaje y el filtro', async () => {
  const faro = {name:'Faro.desktop',revision:'1'}, brisa = {name:'Brisa.desktop',revision:'2'};
  const read = (entries, skipped) => ({source:'linux-xdg', entries, skipped});
  const queue = [
    read([brisa,faro],0), read([brisa],0), read([brisa],1), null, read([brisa,faro],0),
    read([brisa],1), read([brisa,faro],0)
  ];
  const ui = await load(async () => queue.shift());
  ui.filter.checked = true;

  // Lectura completa: la retirada está confirmada.
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:1,added:0,changed:0,removed:1,unsure:0});
  assert.deepEqual(tags(ui),['Retirada']);
  assert.equal(ui.message.textContent,'Hay 1 cambio respecto a la referencia.');

  // La lectura omite un archivo: la misma ausencia queda por confirmar.
  const doubtful = {current:1,added:0,changed:0,removed:0,unsure:1};
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),doubtful);
  assert.deepEqual(tags(ui),['Ausencia por confirmar']);
  assert.match(ui.message.textContent,/^No hay cambios confirmados .* Hay 1 por confirmar\.$/);
  assert.match(ui.coverage.textContent,/^La última lectura válida omitió 1 archivo\./);

  // Un fallo no se confunde con una omisión y conserva el resultado.
  await ui.scan.onclick();
  assert.equal(ui.message.className,'error');
  assert.match(ui.message.textContent,/^No se pudo leer/);
  assert.deepEqual(counters(ui),doubtful);
  assert.match(ui.coverage.textContent,/^La última lectura válida omitió 1 archivo\./);
  assert.deepEqual(tags(ui),['Ausencia por confirmar']);

  // Una lectura completa resuelve la duda.
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:2,added:0,changed:0,removed:0,unsure:0});
  assert.equal(ui.coverage.hidden,true);

  // Con una referencia incompleta, la duda está en las altas.
  await ui.reset.onclick();
  assert.equal(ui.coverage.hidden,false);
  assert.match(ui.coverage.textContent,/^La referencia omitió 1 archivo\./);
  ui.filter.checked = true;
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:2,added:0,changed:0,removed:0,unsure:1});
  assert.deepEqual(tags(ui),['Alta por confirmar']);
  assert.match(ui.coverage.textContent,/Tomar una referencia nueva solo ayuda si ya no omite archivos/);
});
test('el mensaje separa los cambios confirmados de los dudosos', async () => {
  const entry = (name, revision) => ({name:name+'.desktop',revision});
  const queue = [
    {source:'linux-xdg', entries:[entry('Atlas','1'),entry('Brisa','1'),entry('Faro','1')], skipped:0},
    {source:'linux-xdg', entries:[entry('Atlas','2')], skipped:3}
  ];
  const ui = await load(async () => queue.shift());
  await ui.scan.onclick();
  assert.equal(ui.message.textContent,'Hay 1 cambio confirmado respecto a la referencia y 2 por confirmar.');
  assert.match(ui.coverage.textContent,/omitió 3 archivos\./);
});
