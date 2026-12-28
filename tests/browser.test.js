const test = require('node:test');
const assert = require('node:assert/strict');
const decode = require('../decoder.js');
const fs = require('node:fs');
const path = require('node:path');

test('sample CSV matches expected scaled values', () => {
  const rows = fs.readFileSync(path.join(__dirname,'../examples/registers.csv'),'utf8').trim().split(/\r?\n/).slice(1);
  assert.deepEqual(rows.map(line => decode(...line.split(',')).value),[25.3,6.25,0,-1,25.5,25.5]);
});
test('four float orders', () => {
  for (const [order,a,b] of [['ABCD','0x41cc','0'],['CDAB','0','0x41cc'],['BADC','0xcc41','0'],['DCBA','0','0xcc41']])
    assert.equal(decode('float32',order,a,b,'1','0').raw,25.5);
});
test('bad data does not become a reading', () => {
  for (const value of ['','-1','65536','0x','0x1G','1.5','2e2','=2'])
    assert.throws(() => decode('uint16','AB',value,'','1','0'));
  assert.throws(() => decode('float32','ABCD','0x7fc0','0','1','0'));
  assert.throws(() => decode('uint16','AB','2','','1e308','0'));
  assert.throws(() => decode('uint16','AB','2','','','0'));
});
