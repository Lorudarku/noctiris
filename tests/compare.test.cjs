const test = require('node:test');
const assert = require('node:assert/strict');
const compare = require('../ui/compare.js');
const a = {name:'Brisa', revision:'1'};
const b = {name:'Notas', revision:'2'};
const c = {name:'Faro', revision:'3'};

test('una clave vacía es válida', () => assert.deepEqual(compare([],[]),[]));
test('el orden no importa', () => assert.ok(compare([a,b],[b,a]).every(r => r.state === 'same')));
test('ignora diferencias de mayúsculas ASCII', () => {
  assert.equal(compare([a],[{...a,name:'BRISA'}])[0].state,'same');
});
test('alta, cambio y baja sin devolver las revisiones', () => {
  assert.deepEqual(compare([a,b],[{...a,revision:'4'},c]),[
    {name:'Faro',state:'added'}, {name:'Brisa',state:'changed'}, {name:'Notas',state:'removed'}
  ]);
});
test('un nombre nuevo con el mismo contenido se trata como alta y baja', () => {
  assert.deepEqual(compare([a],[{...a,name:'Otro'}]).map(r=>r.state),['added','removed']);
});
test('no trata datos incompletos como una captura vacía', () => {
  assert.throws(()=>compare([a],[{}]));
  assert.throws(()=>compare([a],null));
});
test('rechaza claves ambiguas', () => assert.throws(()=>compare([],[a,a])));
test('los nombres se tratan como datos', () => {
  const name = '__proto__';
  assert.deepEqual(compare([],[{...a,name}]),[{name,state:'added'}]);
});
test('Linux preserva nombres que solo difieren en mayúsculas', () => {
  const linux = [{name:'Faro.desktop',revision:'1'}, {name:'faro.desktop',revision:'2'}];
  assert.equal(compare([], linux, 'linux-xdg').length,2);
  assert.equal(compare(linux, [linux[0]], 'linux-xdg')[0].name, 'faro.desktop');
});
test('un origen desconocido falla de forma explícita', () => {
  assert.throws(() => compare([], [], 'unknown'));
});
test('las omisiones de cada lectura deciden qué cambios quedan por confirmar', () => {
  const before = [a,b], after = [{...a,revision:'4'},c];
  // [omisiones de la referencia, omisiones de la lectura actual, alta, ausencia]
  for (const [reference, current, appears, missing] of [
    [0, 0, 'added', 'removed'],
    [0, 2, 'added', 'unsure-removed'],
    [1, 0, 'unsure-added', 'removed'],
    [1, 2, 'unsure-added', 'unsure-removed']
  ]) {
    const rows = compare(before, after, 'linux-xdg', {reference, current});
    const state = name => rows.find(row => row.name === name).state;
    assert.equal(state('Faro'),appears);
    assert.equal(state('Notas'),missing);
    // Lo que se ha leído las dos veces siempre está confirmado.
    assert.equal(state('Brisa'),'changed');
    assert.ok(compare(before, before, 'linux-xdg', {reference, current}).every(row => row.state === 'same'));
  }
});
test('lo que está por confirmar va después de los cambios confirmados', () => {
  const rows = compare([a,b],[{...a,revision:'4'},c],'demo',{reference:1,current:1});
  assert.deepEqual(rows.map(row => row.state),['changed','unsure-added','unsure-removed']);
});
