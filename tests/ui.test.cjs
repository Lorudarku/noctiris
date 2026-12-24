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
// Reloj simulado. Las horas son locales, así que no dependen de la zona horaria.
function fakeClock(...local) {
  const clock = {now:new Date(...local).getTime(), minute:() => {}};
  clock.set = (...next) => { clock.now = new Date(...next).getTime(); };
  clock.Date = class extends Date {
    constructor(...args) { super(...(args.length ? args : [clock.now])); }
  };
  clock.setInterval = task => { clock.minute = task; };
  return clock;
}
async function load(invoke, clock = fakeClock(2026,11,23,10,0)) {
  const elements = {};
  for (const [, id] of read('index.html').matchAll(/id="([^"]+)"/g)) elements[id] = new Element();
  const context = {
    document: { getElementById: id => elements[id], createElement: () => new Element() },
    window: invoke ? { __TAURI__: {core:{invoke}} } : {},
    Date: clock.Date, setInterval: clock.setInterval
  };
  await vm.runInNewContext(read('compare.js') + '\n' + read('app.js'), context);
  return elements;
}
const counters = ui => Object.fromEntries(
  ['current','added','changed','removed','unsure'].map(id => [id, ui[id].textContent]));
const tags = ui => ui.list.children.map(row => row.children[1].textContent);
// En la referencia no hay nada que comparar, así que las filas no llevan etiqueta.
const untagged = ui => ui.list.childElementCount > 0 && ui.list.children.every(row => row.childElementCount === 1);
test('demo, filtro de cambios y reinicio', async () => {
  const ui = await load();
  assert.equal(ui.current.textContent,4);
  assert.ok(untagged(ui));
  await ui.scan.onclick();
  for (const id of ['added','changed','removed']) assert.equal(ui[id].textContent,1);
  ui.filter.checked = true;
  ui.filter.onchange();
  assert.equal(ui.list.childElementCount,3);
  assert.equal(ui.unsure.textContent,0);
  assert.equal(ui.coverage.hidden,true);
  assert.equal(ui.scan.hidden,false);
  // El segundo paso omite un archivo. La retirada anterior pasa a estar en duda.
  await ui.scan.onclick();
  assert.equal(ui.scan.hidden,true);
  assert.deepEqual(counters(ui),{current:3,added:1,changed:1,removed:0,unsure:2});
  assert.deepEqual(tags(ui),['Nueva','Modificada','Quizá retirada','Quizá retirada']);
  assert.match(ui.coverage.textContent,/^Los datos se leyeron con 1 archivo sin leer\. .* podría ser ese archivo, .* quedan en duda\.$/);
  await ui.reset.onclick();
  assert.equal(ui.scan.hidden,false);
  assert.equal(ui.coverage.hidden,true);
  assert.equal(ui.list.childElementCount,4);
  assert.ok(untagged(ui));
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

  // Lectura completa: la retirada es clara.
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:1,added:0,changed:0,removed:1,unsure:0});
  assert.deepEqual(tags(ui),['Retirada']);
  assert.equal(ui.message.textContent,'Hay 1 cambio respecto a la referencia.');

  // La lectura omite un archivo: la misma ausencia queda en duda.
  const doubtful = {current:1,added:0,changed:0,removed:0,unsure:1};
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),doubtful);
  assert.deepEqual(tags(ui),['Quizá retirada']);
  assert.match(ui.message.textContent,/^No hay cambios claros .* Hay 1 entrada en duda\.$/);
  assert.match(ui.coverage.textContent,/^Los datos se leyeron con 1 archivo sin leer\./);

  // Un fallo no se confunde con una omisión: el aviso sigue hablando de los datos en pantalla.
  await ui.scan.onclick();
  assert.equal(ui.message.className,'error');
  assert.match(ui.message.textContent,/^No se pudo leer/);
  assert.deepEqual(counters(ui),doubtful);
  assert.match(ui.coverage.textContent,/^Los datos se leyeron con 1 archivo sin leer\./);
  assert.deepEqual(tags(ui),['Quizá retirada']);

  // Una lectura completa resuelve la duda.
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:2,added:0,changed:0,removed:0,unsure:0});
  assert.equal(ui.coverage.hidden,true);

  // Con una referencia incompleta, la duda está en las altas.
  await ui.reset.onclick();
  assert.equal(ui.coverage.hidden,false);
  assert.match(ui.coverage.textContent,/^La referencia se tomó con 1 archivo sin leer\./);
  ui.filter.checked = true;
  await ui.scan.onclick();
  assert.deepEqual(counters(ui),{current:2,added:0,changed:0,removed:0,unsure:1});
  assert.deepEqual(tags(ui),['Quizá nueva']);
  assert.match(ui.coverage.textContent,/Tomar una referencia nueva solo ayuda si ya no quedan archivos sin leer/);
});
test('el mensaje separa los cambios claros de las entradas en duda', async () => {
  const entry = (name, revision) => ({name:name+'.desktop',revision});
  const queue = [
    {source:'linux-xdg', entries:[entry('Atlas','1'),entry('Brisa','1'),entry('Faro','1')], skipped:0},
    {source:'linux-xdg', entries:[entry('Atlas','2')], skipped:3},
    {source:'linux-xdg', entries:[entry('Atlas','2')], skipped:2}
  ];
  const ui = await load(async () => queue.shift());
  await ui.scan.onclick();
  assert.equal(ui.message.textContent,'Hay 1 cambio respecto a la referencia y 2 entradas en duda.');
  assert.match(ui.coverage.textContent,/^Los datos se leyeron con 3 archivos sin leer\. .* podría ser uno de ellos,/);
  await ui.reset.onclick();
  assert.match(ui.coverage.textContent,/^La referencia se tomó con 2 archivos sin leer\./);
});
test('muestra la hora de la referencia y la de la última lectura válida', async () => {
  const clock = fakeClock(2026,11,23,10,32);
  const queue = [[], [], null, null, []];
  const ui = await load(async () => ({source:'linux-xdg', entries:queue.shift(), skipped:0}), clock);
  const times = () => [ui['reference-time'].textContent, ui['read-time'].textContent];
  assert.equal(ui.context.hidden,false);
  assert.deepEqual(times(),['10:32','10:32']);
  assert.match(ui['reference-note'].textContent,/Se pierde al cerrar la ventana/);
  assert.doesNotMatch(ui['reference-note'].textContent,/sustituye/);
  clock.set(2026,11,23,10,40);
  await ui.scan.onclick();
  assert.deepEqual(times(),['10:32','10:40']);
  assert.match(ui['reference-note'].textContent,/sustituye/);
  // Ni una lectura fallida ni una referencia nueva fallida cambian las horas.
  clock.set(2026,11,23,10,55);
  for (const button of [ui.scan, ui.reset]) {
    await button.onclick();
    assert.equal(ui.message.className,'error');
    assert.match(ui.message.textContent,/lectura anterior \(10:40\)/);
    assert.deepEqual(times(),['10:32','10:40']);
  }
  await ui.reset.onclick();
  assert.equal(ui.message.className,'');
  assert.deepEqual(times(),['10:55','10:55']);
});
test('al cambiar de día añade la fecha sin volver a leer', async () => {
  const clock = fakeClock(2026,11,23,23,50);
  let n = 0;
  const ui = await load(async () => {
    if (++n === 2) throw Error();
    return {source:'windows-run', entries:[], skipped:0};
  }, clock);
  clock.set(2026,11,23,23,58);
  await ui.scan.onclick();
  clock.minute();
  assert.equal(ui['read-time'].textContent,'23:50');
  clock.set(2026,11,24,0,1);
  clock.minute();
  assert.equal(n,2);
  assert.equal(ui['reference-time'].textContent,'23 de diciembre, 23:50');
  assert.match(ui.message.textContent,/\(23 de diciembre, 23:50\)/);
  await ui.scan.onclick();
  assert.equal(ui['reference-time'].textContent,'23 de diciembre, 23:50');
  assert.equal(ui['read-time'].textContent,'00:01');
  assert.doesNotMatch(ui.message.textContent,/anterior/);
});
test('explica el origen y no lo anticipa si falla la primera lectura', async () => {
  let fail = true;
  const ui = await load(async () => {
    if (fail) throw Error();
    return {source:'windows-run', entries:[], skipped:0};
  });
  assert.notEqual(ui.context.hidden,false);
  assert.equal(ui['read-time'].textContent,undefined);
  fail = false;
  await ui.scan.onclick();
  assert.equal(ui.context.hidden,false);
  assert.match(ui.origin.textContent,/Windows puede abrir cuando inicias sesión/);
  assert.match(ui.scope.textContent,/no comprueba si Windows los tiene desactivados/);
  // El lector de Windows no omite entradas, así que no hay dudas que explicar.
  assert.equal(ui['doubt-note'].hidden,true);
  const linux = await load(async () => ({source:'linux-xdg', entries:[], skipped:0}));
  assert.match(linux.origin.textContent,/archivos de autoinicio de tu usuario/);
  assert.equal(linux['doubt-note'].hidden,false);
});
test('la demo avisa de que es ficticia y dice qué leería la aplicación', async () => {
  const ui = await load();
  assert.match(ui.origin.textContent,/^En tu equipo, la aplicación leería .* carpeta Inicio .* Esta demo no lee nada de tu equipo: sus datos son ficticios\.$/);
  assert.match(ui['reference-note'].textContent,/Se pierde al cerrar la ventana/);
  assert.equal(ui['reference-time'].textContent,'10:00');
});
