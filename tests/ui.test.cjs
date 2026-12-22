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
test('demo, filtro de cambios y reinicio', async () => {
  const ui = await load();
  assert.equal(ui.current.textContent,4);
  await ui.scan.onclick();
  for (const id of ['added','changed','removed']) assert.equal(ui[id].textContent,1);
  ui.filter.checked = true;
  ui.filter.onchange();
  assert.equal(ui.list.childElementCount,3);
  await ui.reset.onclick();
  assert.equal(ui.list.childElementCount,4);
  assert.equal(ui.added.textContent,0);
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
