// Decimal words, or hexadecimal words prefixed with 0x. No network or storage.
function decode(type, order, first, second, scale, offset) {
  function bytes(input) {
    const s = input.trim();
    if (!/^(?:[0-9]+|0x[0-9a-f]+)$/i.test(s) || Number(s) > 65535)
      throw Error('word');
    return [Number(s) >> 8, Number(s) & 255];
  }
  function number(input) {
    const s = input.trim();
    if (!/^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(s) || !Number.isFinite(Number(s)))
      throw Error('number');
    return Number(s);
  }
  const float = type === 'float32';
  if (!float && !['uint16','int16'].includes(type)) throw Error('type');
  const allowed = float ? ['ABCD','BADC','CDAB','DCBA'] : ['AB','BA'];
  if (!allowed.includes(order)) throw Error('order');
  if (!float && second.trim()) throw Error('word');
  const source = [...bytes(first), ...(float ? bytes(second) : [])];
  const data = new DataView(Uint8Array.from(order, ch => source['ABCD'.indexOf(ch)]).buffer);
  const raw = float ? data.getFloat32(0) : type === 'int16' ? data.getInt16(0) : data.getUint16(0);
  const value = raw * number(scale) + number(offset);
  if (!Number.isFinite(value)) throw Error('range');
  return {raw, value};
}
if (typeof module !== 'undefined') module.exports = decode;
